import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import init from "replicad-opencascadejs";
import { fileDigest,planStock,movingParts,processErrors,jointChecks,dossier,matchOrder } from "./partPlan.js";
import { curveForms,historicalContour } from "./historicalContours.js";
import {fitTrace} from "./trace.js";
import { sheet } from "./partSheet.js";
import { partStep } from "./partStep.js";
import { stepFaces } from "./hsCadReaders.js";
import * as wasm from "../../public/wasm/ofs_wasm.js";

const read=path=>new Uint8Array(readFileSync(new URL(path,import.meta.url)));
wasm.initSync({module:read("../../public/wasm/ofs_wasm_bg.wasm")});
const spec={stock:3000,kerf:4,price:8,hourly:40,minutes:3,source:"Test R1",digest:""};
function open(file){
  const project=new TextDecoder().decode(read("../../../docs/"+file+".ofs"));
  wasm.open_project_json(project);
  const production=JSON.parse(wasm.get_production_data_project());
  return JSON.parse(project).kozijnen.map((k,i)=>({k,production:production[i],issues:[]}));
}
test("Stock groups preserve profile boundaries, kerf and exclusions",()=>{
  const a={pieceId:"A",grossLengthMm:1498,profileName:"a",quantity:2};
  const b={...a,pieceId:"B",profileName:"b",quantity:1};
  const plan=planStock([a,b,{...a,pieceId:"C",arc:{}}],spec);
  assert.equal(plan.bars.length,2);
  assert.equal(plan.bars[0].left,0);
  assert.equal(plan.total,54);
  assert.deepEqual(plan.excluded,["C"]);
  assert.equal(planStock([a],{...spec,kerf:5}).bars.length,2);
  assert.ok(processErrors({...spec,price:-2}).length);
  assert.equal(planStock([a],spec,1.5),null);
});
test("A different CAD file cannot silently replace the source of a stored jig",async()=>{
  const [{production}]=open("CAD-montage/CAD-montage");
  const hs=production.hsInstallation.input;
  const digest=await fileDigest(new Blob([read("../../../docs/CAD-montage/Montage.dxf")]));
  assert.deepEqual(processErrors({...spec,hs,digest}),[]);
  assert.match(processErrors({...spec,hs,digest:"f".repeat(64)})[0],/bron/);
});
test("A mortise overlap requires a shared depth band",()=>{
  const entry=(id,z)=>({id,vertical:true,tenon:{crossRangeMm:[4,9],shoulderCenter:[6,5],
    bottomAxisMm:18,zFromInsideMm:[z],bottomClearanceMm:2}});
  const a=entry("a",[4,10]);
  assert.equal(jointChecks({mortises:[a,entry("b",[10,20])]}).length,0);
  assert.equal(jointChecks({mortises:[a,entry("b",[8,20])]}).length,1);
});
test("Stored order and thresholds respect dimensions and missing inputs",()=>{
  const [a,b]=open("CAD-montage/CAD-montage");
  const lib={material:JSON.stringify(a.k.frame.material),profile:a.k.frame.profile.id,limit:6000,curved:true,
    process:{...spec,stock:6000,hs:a.production.hsInstallation.input,maxMass:80,glassMass:25,otherMass:44,maxUw:1,minVent:4,minDay:6}};
  assert.equal(matchOrder(b,lib),"");
  const plan=dossier(a,lib,1,{uwValue:1.3,areaGlassM2:5.432});
  assert.equal(plan.release,false);
  for(const key of ["Uw","Ventilatie","Dagmaat","massagrens"])assert(plan.warnings.some(w=>w.includes(key)));
  b.production.hsInstallation.installed.depth++;
  assert.match(matchOrder(b,lib),/vleugelmaten/);
  const svg=sheet(plan,plan.cuts[4],"R<1 & 2");
  assert(svg.includes("R&lt;1 &amp; 2")&&svg.includes("Slotkast"));
});
test("Foto-omtrek past op beide buitenmaten en weigert een kruising",()=>{
  const points=[{x:2,y:9},{x:8,y:9},{x:8,y:4},{x:2,y:4}];
  assert.deepEqual(fitTrace(points,600,500),[[0,500],[600,500],[600,0],[0,0]]);
  assert.throws(()=>fitTrace([points[0],points[2],points[1],points[3]],600,500),/kruist/);
  points[2].smooth=true;
  const trace=fitTrace(points,600,500);
  assert(trace.length<=100&&trace.length>4);
  assert.equal(Math.max(...trace.map(p=>p[0])),600);
});
test("Bézier presets fit the polygon budget and mirror correctly",()=>{
  const frame={outerWidth:1400,outerHeight:2100};
  for(const [kind] of curveForms){
    const c=historicalContour(kind,frame,630);
    assert(c.length<=100&&c.every(([x,y])=>x>=0&&x<=1400&&y>=0&&y<=2100));
    assert.equal(Math.max(...c.slice(2).map(p=>p[1])),630);
  }
  const a=historicalContour("wave",frame),b=historicalContour("waveRight",frame);
  a.slice(2).forEach(([x,y],i)=>{assert(Math.abs(x+b.at(-i-1)[0]-1400)<.11);assert.equal(y,b.at(-i-1)[1])});
});
test("32 STEP parts reopen as single solids with saw-list dimensions and pilot cutters",async()=>{
  const oc=await init({print:()=>{},printErr:()=>{},wasmBinary:read("../../node_modules/replicad-opencascadejs/dist/replicad_single.wasm")});
  for(const {production:p} of [...open("CAD-montage/CAD-montage"),...open("Wagenmallen/Wagenmallen")]){
    const parts=movingParts(p.hsInstallation);
    assert.equal(parts.length,4);
    for(const part of parts){
      const cut=p.cutList.find(c=>c.pieceId===part.id);
      assert.equal(cut.netLengthMm,part.net);
      if(part.outline)assert.equal(Math.max(...part.size),part.net+2*p.hsInstallation.installed.stile);
      const doc=stepFaces(oc,partStep(oc,part));
      assert.equal(doc.bodies.length,1);
      const [lo,hi]=doc.bodies[0];
      assert(part.size.every((v,i)=>Math.abs(v-hi[i]+lo[i])<.001));
      for(const op of part.ops.filter(o=>o.kind==="pilot"))
        assert(doc.rows.some(c=>c.inner&&c.axis===1&&Math.abs(c.p[0]-op.origin[0])<.001&&c.r*2===op.diameter&&Math.abs(c.max[1]-op.depth)<.001));
    }
  }
});
