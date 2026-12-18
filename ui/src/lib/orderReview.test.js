import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import init from "replicad-opencascadejs";
import {compareJig,review} from "./orderReview.js";
import {drillPost} from "./drillPost.js";
import {fileDigest,movingParts} from "./partPlan.js";
import {sillStep,sectionArea} from "./partStep.js";
import {planar} from "./hsCadReaders.js";
import * as wasm from "../../public/wasm/ofs_wasm.js";
const read=p=>new Uint8Array(readFileSync(new URL(p,import.meta.url)));
wasm.initSync({module:read("../../public/wasm/ofs_wasm_bg.wasm")});
wasm.open_project_json(new TextDecoder().decode(read("../../../docs/Werkplaats/Werkplaats.ofs")));
const [left,right]=JSON.parse(wasm.get_production_data_project()).map(p=>p.hsInstallation);
test("CAD file and current machining are independently compared",async()=>{
  const bytes=read("../../../docs/CAD-montage/Montage.dxf"),hash=await fileDigest(new Blob([bytes]));
  const doc=planar(bytes);
  for(const study of [left,right]){
    const h=structuredClone(study);
    h.input.mount.jig.reference="Montage.dxf #"+hash;
    assert.deepEqual(compareJig(h,doc,hash).issues,["OFS-proefmal. Geen leveranciersbestand."]);
    h.tooling.drills[1][0]+=.01;
    assert.match(compareJig(h,doc,hash).issues.join(" "),/Boring 2\.1/);
    assert.match(compareJig(h,doc,"0".repeat(64)).issues.join(" "),/Bestandskenmerk/);
  }
});
test("KVT checks actual bearing, nonstandard height and hanging gaps",()=>{
  const f={side:"buiten",bearing:16,height:17,width:46,tape:6,back:13,clearance:5,type:"Deurstel buiten",gap0:2,gap1:5,gap2:3,gap3:5};
  assert.ok(review(true,24,f,null).slice(0,9).every(t=>t.status==="binnen grens"));
  assert.equal(review(true,25,f,null)[3].status,"afwijking");
  assert.equal(review(true,24,{...f,height:18},null)[1].status,"open");
  assert.equal(review(true,24,{...f,gap3:4.99},null)[8].status,"afwijking");
});
test("Bbl scope, thermal limits, cooking minimum and missing data",()=>{
  assert.equal(review(false,24,{},1)[0].status,"open");
  const f={housing:true,u:2.2,average:1.65,vg:30,vgDay:3,vgVent:27,vr:10,vrDay:.5,vrVent:7};
  assert.ok(review(false,24,f,2.2).every(t=>t.status==="binnen grens"));
  assert.equal(review(false,24,{...f,cooking:true},1).at(-1).status,"afwijking");
  assert.equal(review(false,24,{...f,vg:undefined},1)[3].status,"open");
});
test("Control cycles mirror without moving the datum and fail closed on reach",()=>{
  const m={target:"LinuxCNC",x:3000,y:350,z:120,safe:8,feed:125,reach:55,diameter:4};
  const a=drillPost(movingParts(left),m),b=drillPost(movingParts(right),{...m,target:"Grbl 1.1"});
  assert.equal(a.setups[0].blocks.filter(s=>s.includes("G81")).length,5);
  assert.match(a.setups[0].blocks.join(" "),/G81 X21 Y34 Z-48/);
  assert.match(b.setups[0].blocks.join(" "),/G0 X1337 Y34 G1 Z-48/);
  assert.ok(!b.setups[0].blocks.join(" ").includes("G81"));
  assert.ok(a.excluded.length>0);
  assert.deepEqual(drillPost(movingParts(left),{...m,reach:47}).setups,[]);
});
test("All catalog sections have valid analytic STEP volumes",async()=>{
  const oc=await init({print:()=>{},printErr:()=>{},wasmBinary:read("../../node_modules/replicad-opencascadejs/dist/replicad_single.wasm")});
  assert.ok(Math.abs(sectionArea([[[1,0,1],[-1,0,1]]])-Math.PI)<1e-10);
  let count=0;
  for(const source of ["cad","series","special"]){
    const data=JSON.parse(new TextDecoder().decode(read("../../../ofs-core/src/sill_"+source+".json")));
    for(const cad of Object.values(data)){
      const step=new TextDecoder().decode(sillStep(oc,cad,2250));
      assert.match(step,/MANIFOLD_SOLID_BREP/);
      assert.match(step,/CYLINDRICAL_SURFACE/);
      count++;
    }
  }
  assert.ok(count>=39);
});
