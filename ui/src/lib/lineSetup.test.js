import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import * as wasm from "../../public/wasm/ofs_wasm.js";
import {lineSetup,lineCsv,windowStock} from "./lineSetup.js";
import {lines,linePlan} from "./linePlan.js";
import {drillPost} from "./drillPost.js";
import {woodTargets} from "./woodPost.js";
import {movingParts} from "./partPlan.js";
import {aggregate,frameAudit} from "./frameAudit.js";
const read=p=>readFileSync(new URL(p,import.meta.url));
wasm.initSync({module:read("../../public/wasm/ofs_wasm_bg.wasm")});
wasm.open_project_json(read("../../../docs/Werkplaats/Werkplaats.ofs").toString());
const jobs=JSON.parse(wasm.get_production_data_project()).map(p=>p.hsInstallation);
const config={x:3500,y:400,z:180,safe:8,feed:100,reach:60,model:"HOMAG",diameter:20,tool:20};
const fixture=i=>({...JSON.parse(read("../../../docs/Werkplaats/P"+i+".json")),parts:movingParts(jobs[i-1])});
test("All 16 PZ groups preserve the two holes in the 4 postprocessor previews",()=>{
  let count=0;
  for(const i of [3,4,5,6])for(const target of woodTargets){
    const p=fixture(i),post=drillPost(p.parts,{...config,target});
    assert.deepEqual(post.errors,[]);
    assert.deepEqual(post.warnings,[]);
    const setup=post.setups[0],pair=setup.groups[0];
    const [u,v]=pair.indices.map(j=>setup.holes[j]);
    assert.equal(u.x-v.x,16);
    assert.equal(u.y,v.y);
    assert.equal(u.diameter+v.diameter,40);
    assert.equal(u.depth,v.depth);
    assert.equal(setup.holes.length,i<5?3:2);
    count++;
  }
  assert.equal(count,16);
});
test("Changes to PZ parameters are not accepted as a known group",()=>{
  const h=structuredClone(jobs[2]);
  h.holes[4][0]-=1;
  const m={...config,target:woodTargets[0]};
  assert.equal(drillPost(movingParts(h),m).warnings.length,1);
  const p=fixture(3);
  p.parts.flatMap(p=>p.ops).find(op=>op.kind==="pz").pitch=17;
  assert.equal(drillPost(p.parts,m).setups.length,0);
});
const settings={orientation:"buiten onder",stop:"begin",clampA:100,clampB:900,pad:60,margin:15,travel:3000};
test("Bos counter profile and allowances only affect selected dimensions",()=>{
  const p=fixture(1).parts[0];
  const m={counter:true,tenonA:7,tenonB:6,extra:10,first:1,last:2,headA:true,headB:true,headExtra:3,cutBead:true,beadExtra:4};
  assert.deepEqual(windowStock(p,m).trialStock,{length:2203,width:68,height:103});
  assert.equal(windowStock(p,{...m,tenonA:-1}),null);
  assert.equal(windowStock(fixture(5).parts[0],m),null);
});
test("Nexus preserves operations by plane and reverses the part only once",()=>{
  const p=fixture(3),m={...settings,line:lines[1],version:"test"};
  const a=linePlan(p,m,jobs[2]),b=linePlan(p,{...m,stop:"einde",orientation:"buiten boven"},jobs[2]);
  const select=batch=>batch.billets.find(x=>x.setup?.steps.some(s=>s.kind==="pz"));
  const member=select(a),op=member.setup.steps.find(s=>s.kind==="pz");
  const back=select(b).setup.steps.find(s=>s.kind==="pz");
  assert.equal(op.face,"W+");assert.equal(back.face,"W−");
  assert.equal(op.coords[0][0]+back.coords[0][0],2180);
  assert.deepEqual(member.nexus.groups.flatMap(g=>g.indices),member.setup.steps.map(s=>s.index));
  assert.equal(lineCsv(a).split("\r\n").filter(l=>l.includes('"pz"')).length,2);
});
test("Clamp envelope catches a pilot and validates clamp positions",()=>{
  const part=fixture(1).parts[2],holds=new Set();
  assert.ok(lineSetup(part,settings,holds).steps.some(s=>s.kind==="pilot"&&s.contact.length));
  lineSetup(part,{...settings,clampB:130},holds);
  assert.match([...holds].join(" "),/geen geldig paar/);
});
test("Glazing, nose screw and setting block are checked on actual pane length",()=>{
  const f={detail:true,side:"buiten",noseFix:"bolkopschroef",noseFast:42,noseT:17,airGap:5,noseDia:4,edge:"onder",blockLength:80,blockA:80,blockB:101};
  const r=frameAudit(true,f,fixture(1),{widthMm:400});
  const get=title=>r.find(t=>t.name.includes(title)).status;
  assert.equal(get("Hechting door"),"binnen grens");
  assert.equal(get("steunblok A"),"binnen grens");
  assert.equal(get("steunblok B"),"afwijking");
});
test("Weighted U and equivalent daylight refuse partial rows",()=>{
  assert.equal(aggregate("3;1;2\n1;3;1",true).value,1.5);
  assert.equal(aggregate("2;0,7;1\n1\t0.5\t0.8").value.toFixed(2),"1.80");
  assert.equal(aggregate("2;0,7;1\n1;0.5;"),null);
  assert.equal(aggregate("2;1.01;1"),null);
  assert.equal(aggregate("0.5;2;1",true),null);
});
test("KVT bearing block lengths follow the area bands, never extrapolate",()=>{
  for(const [areaM2,expected] of [[1.99,"≥ 50"],[2,"≥ 75"],[3.25,"≥ 100"],[5,"—"]]){
    const results=frameAudit(true,{detail:true,blockLength:75,reaction:3500,contact:100},fixture(1),{areaM2});
    assert.equal(results.find(r=>r.name.includes("bloklengte")).limit,expected);
    assert.equal(results.find(r=>r.name.includes("Druk hout")).status,"afwijking");
  }
});
test("Bbl housing, ventilation, noise and guard boundaries",()=>{
  const f={housing:true,vg:25,vr:12,spuiG:150,spuiR:35,noise:true,jointNoise:62,soundG:29,soundR:26,leak:.201,barrier:"raam",guard:850,drop:2000};
  const r=frameAudit(false,f,fixture(1));
  const get=title=>r.find(t=>t.name.includes(title)).status;
  for(const key of ["spui gebied","gezamenlijk gebied","vaste afscheiding"])assert.equal(get(key),"binnen grens");
  for(const key of ["spui ruimte","Gezamenlijk ruimte","luchtvolumestroom"])assert.equal(get(key),"afwijking");
});

import {frameSection,clampProposal} from "./trialGeometry.js";
import {aviationLimit} from "./housing.js";
const frames=JSON.parse(read("../../../docs/Werkplaats/Werkplaats.ofs")).kozijnen;
function trial(i,j,extra={}){
  const plan=fixture(i);
  plan.section=frameSection(frames[i-1].frame);
  return linePlan(plan,{...settings,line:lines[j],variant:j?"Conturex 125 Vario":"WindowMaster 30 / 3600",
    version:"PROEF",travel:3500,autoClamps:true,through:true,extra:10,first:1,last:2,cxLength:10,cxWidth:0,cxHeight:3,
    toolLength:145,toolDiameter:200,toolMass:6,exchange:true,stop:j?"einde":"begin",...extra},jobs[i-1]);
}
test("All 144 digital trials have two valid bearing zones, neither PVC nor missing machining is released",()=>{
  const counts={kozijn:0,vast:0,schuivend:0};
  let blocked=0;
  for(let i=1;i<=6;i++)for(const j of [0,1]){
    const batch=trial(i,j);
    assert.equal(batch.release,false);
    assert.equal(batch.billets.length,12);
    for(const b of batch.billets){
      counts[b.role]++;
      const s=b.setup;
      assert.equal(s.zones.length,2);
      assert.equal(s.mitre,i>4);
      assert.equal(s.size[0],b.net+(i>4?2*s.size[1]:0));
      assert.equal(b.fit.stock.length,s.size[0]+10);
      assert.deepEqual(b.fit.issues,[]);
      assert.equal(s.steps.length,b.moving?.operations.length??0);
      if(!b.moving)assert.ok(batch.holds.some(h=>h.startsWith(b.id+" · profielbewerkingen")));
      assert.equal(!!b.geometryOnly,i>4);
      if(b.geometryOnly)blocked++;
      for(const [a,z] of s.zones){
        assert.ok(a>=s.bearing[0]&&z<=s.bearing[1]);
        assert.ok(s.steps.every(op=>op.interval[0]>z||op.interval[1]<a));
      }
    }
  }
  assert.equal(blocked,48);
  assert.deepEqual(counts,{kozijn:48,vast:48,schuivend:48});
});
test("Mitred groove footprints conserve projected area across the joint in either hand and stop",()=>{
  function area(points){
    return Math.abs(points.reduce((sum,[u,v],i)=>{
      const [x,y]=points[(i+1)%points.length];
      return sum+u*y-x*v;
    },0))/2;
  }
  for(const i of [5,6])for(const j of [0,1]){
    const steps=trial(i,j).billets.flatMap(b=>b.setup.steps).filter(op=>op.footprint);
    assert.equal(steps.length,3);
    assert.equal(steps.reduce((a,op)=>a+area(op.footprint),0),(417.5+365)*36);
    assert.equal(area(steps.find(op=>op.footprint.length===3).footprint),36*36/2);
  }
  assert.equal(clampProposal(210,80,[],50,10),null);
  assert.equal(clampProposal(500,0,[{interval:[40,460]}],50,10),null);
});
test("Missing or conflicting assembly dimensions do not produce substitute geometries",()=>{
  const p=fixture(5);p.section=frameSection(frames[4].frame);
  p.cuts[0].netLengthMm++;
  p.cuts[4].miterRightDeg=90;
  const b=linePlan(p,{...settings,line:lines[1]},jobs[4]);
  for(const k of [0,4])assert.equal(b.billets[k].setup,undefined);
  assert.equal(frameSection({...frames[0].frame,topProfile:{id:"other"}}),null);
});
test("Bbl 4.103b and aircraft-zone interpolation",()=>{
  assert.deepEqual([35,36,38,40.5,43,45.5,48,50,53].map(aviationLimit),[null,30,31.5,33,34.5,36,38,40,40]);
  const f={housing:true,noise:true,jointNoise:62,specialFacade:"maatregelen",soundG:31,
    openParts:"ja",openLimit:60,openNoise:61,airport:"militair",ke:48,airG:38,airR:35};
  const get=title=>frameAudit(false,f,{}).find(t=>t.name.includes(title)).status;
  assert.equal(get("gezamenlijk gebied"),"afwijking");
  assert.equal(get("hoogste geluid"),"afwijking");
  assert.equal(get("militaire zone gebied"),"binnen grens");
  assert.equal(get("militaire zone ruimte"),"afwijking");
  f.airport="burger";f.airInside=34;
  assert.equal(get("binnenniveau"),"afwijking");
  assert.equal(get("burgerluchtvaart ruimte"),"open");
});

import {sampleJoint,pairedJoints} from "./woodTrial.js";
import {rampRun} from "./housing.js";
const recipe={...sampleJoint,profileTrial:true};
test("Paired outside rebates and tenons for 64 wood-line combinations, no assignment to PVC",()=>{
  let wood=0,short=0,pairs=0;
  for(let i=1;i<=6;i++)for(const j of [0,1]){
    const b=trial(i,j,recipe);
    assert.equal(b.pairs.length,i<=4?16:0);
    assert.ok(b.pairs.every(p=>p.valid&&p.gap===.05));
    pairs+=b.pairs.length;
    for(const item of b.billets){
      if(i>4||item.moving){assert.ok(!item.joinery);continue}
      wood++;
      const {steps,zones}=item.setup;
      assert.equal(steps.length,5);
      assert.equal(zones.length,2);
      assert.equal(steps[0].phase,"langs");
      assert.ok(steps.every(s=>!s.contact.length));
      assert.equal(item.shortage,0);
      if(!item.joinery.host)assert.equal(item.blank,item.net+60);
      if(item.shortage)short++;
      if(j)assert.equal(item.nexus.groups[0].phase,"langs");
      assert.equal(item.joinery.release,false);
    }
    assert.equal(b.release,false);
  }
  assert.deepEqual([wood,short,pairs],[64,0,128]);
});
test("Reversed stop and flipped orientation retain pairs, missing hosts and invalid fits fail",()=>{
  for(const orientation of ["buiten boven","buiten onder"])for(const j of [0,1]){
    const b=trial(2,j,{...recipe,orientation});
    assert.ok(b.pairs.every(p=>p.valid));
    const pen=b.billets.find(x=>x.joinery&&!x.joinery.host);
    assert.ok(pen.setup.steps.some(s=>s.coords[0][0]===-25));
    assert.ok(pairedJoints(b.billets.filter(x=>x!==pen)).some(p=>!p.valid));
  }
  for(const patch of [{fitGap:.11},{tenonThick:11},{secondZ:37},{tongue:24},{edge:30,tenonFace:60}]){
    assert.equal(trial(1,0,{...recipe,...patch}).pairs.length,0);
  }
});
test("WindowMaster V-minus pilot fields and minimum gripping length",()=>{
  const p=sideMode=>trial(1,0,{sideMode,bosClamp:true,minGrip:1500,extendGrip:1550,projectionA:60,projectionB:80})
    .billets.find(b=>b.setup.steps.some(s=>s.kind==="pilot"));
  const item=p("wmc"),op=item.setup.steps.find(s=>s.kind==="pilot");
  assert.equal(op.wmc.D,op.depth);assert.equal(op.wmc.Y,0);
  assert.equal(item.fit.grip.available,1228);
  assert.equal(item.fit.grip.proposed,1690);
  const old=p("classic").setup.steps.find(s=>s.kind==="pilot");
  assert.equal(old.wmc.D,undefined);assert.equal(old.wmc.Y,old.depth);
});
test("Thresholds for exterior routes, landings and wheelchair turning areas",()=>{
  assert.deepEqual([0,50,51,100,101,250,251,500,501,1000,1001].map(rampRun),
    [null,300,510,1000,1212,3000,4016,8000,10020,20000,null]);
  const f={housing:true,pathType:"woning",pathWidth:850,pathRise:29,pathRun:174,rampWidth:1100,
    commonRoute:"ja",corridorW:1199,corridorH:2300,turning:"ja",turnW:1500,turnL:1499};
  const get=title=>frameAudit(false,f,{}).find(t=>t.name.includes(title))?.status;
  assert.equal(get("bordesbreedte"),undefined);
  assert.equal(get("horizontale lengte"),"binnen grens");
  assert.equal(get("breedte verhard"),"binnen grens");
  assert.equal(get("keerruimte lengte"),"afwijking");
  assert.equal(get("verkeersruimte breedte"),"afwijking");
  f.pathRise=30;f.pathType="gebouw";
  assert.equal(get("bordesbreedte"),"open");
  assert.equal(get("horizontale lengte"),"afwijking");
  assert.equal(get("breedte verhard"),"afwijking");
});

import {sampleMill} from "./profilePaths.js";
const milling={...recipe,...sampleMill,simulateMill:true};
test("Independent longitudinal clamp footprints and centre paths stay clear under mirrored setups",()=>{
  let total=0;
  for(let i=1;i<=4;i++)for(const j of [0,1])for(const orientation of ["buiten boven","buiten onder"]){
    for(const item of trial(i,j,{...milling,orientation}).billets.filter(b=>b.joinery)){
      const {mill}=item;
      assert.equal(mill.release,false);
      assert.equal(mill.clamps.length,2);
      assert.equal(mill.paths.length,item.joinery.host?5:11);
      const [a,b]=mill.paths.at(-1).box;
      for(const clamp of mill.clamps){
        assert.ok(clamp.v[0]>=b[1]+5||clamp.v[1]<=a[1]-5);
        assert.ok(clamp.u[0]>=0&&clamp.u[1]<=item.setup.size[0]);
      }
      for(const path of mill.paths){
        const [lo,hi]=path.box,axis="UVW".indexOf(path.face[0]);
        const bottom=path.face[1]==="+"?lo[axis]:hi[axis];
        assert.equal(path.passes.at(-1).points[0][axis],bottom);
        for(const pass of path.passes)for(const point of pass.points)for(let k=0;k<3;k++){
          const r=k===axis?0:4;
          assert.ok(point[k]>=lo[k]+r-1e-6&&point[k]<=hi[k]-r+1e-6);
        }
      }
      if(j)assert.equal(item.nexus.groups.flatMap(g=>g.pathIndices).length,mill.paths.length);
      total++;
    }
  }
  assert.equal(total,128);
});
test("Invalid reach, support or diameter blocks the entire path set",()=>{
  for(const extra of [{millReach:20},{longPad:80},{millD:18},{layer:0},{stepOver:9}]){
    for(const item of trial(1,0,{...milling,...extra}).billets.filter(b=>b.joinery)){
      assert.equal(item.mill.paths.length,0);
      assert.ok(item.mill.issues.length);
    }
  }
});
test("Access transitions distinguish shared lift evidence, ramps and the 30 mm landing threshold",()=>{
  const f={housing:true,access:"hoofd",stepIn:29,stepOut:20,stepInMethod:"ramp",stepInRun:174,stepInW:1100,
    stepInLeft:40,stepInRight:39};
  const get=title=>frameAudit(false,f,{}).find(t=>t.name.includes(title))?.status;
  assert.equal(get("binnen · horizontale"),"binnen grens");
  assert.equal(get("binnen · doorlopende geleiderand rechts"),"afwijking");
  assert.equal(get("binnen · bordesbreedte"),undefined);
  f.stepIn=30;
  assert.equal(get("binnen · bordesbreedte"),"open");
  f.stepInMethod="lift";
  assert.equal(get("binnen zonder"),"afwijking");
  f.access="gedeeld";
  assert.equal(get("binnen · lift"),"open");
  f.stepInLift="document";
  assert.equal(get("binnen · lift"),"bewijs beoordelen");
});

import {cornerFit} from "./woodTrial.js";
import {sweptGap} from "./millMotion.js";
import {expectedFields} from "./lineInterface.js";
test("Corner interference, remaining area and eight-vertex containment",()=>{
  assert.equal(cornerFit(26,12,.05,4,0).fits,false);
  assert.equal(cornerFit(26,12,.05,4,4.1).fits,true);
  assert.equal(cornerFit(26,12,.05,4,6),null);
  const a=trial(1,0,{...milling,cornerBevel:0});
  assert.ok(a.pairs.every(p=>p.valid&&!p.profile.fits));
  assert.ok(a.holds.some(m=>m.includes("na hoekbewerking")));
  const b=trial(1,1,milling);
  const hole=b.billets.find(v=>v.joinery?.host).mill.paths[0];
  assert.equal(hole.finish.corners,4);
  assert.ok(Math.abs(hole.finish.remainingArea-(4-Math.PI)*16)<1e-5);
});
test("Clearance planes, complete segment sweeps, phase breaks and mill codes",()=>{
  assert.ok(sweptGap([0,5,0],[100,5,0],2,1,0,20,4,[[49,4,5],[50,6,6]])<0);
  for(const j of [0,1])for(const orientation of ["buiten boven","buiten onder"]){
    const b=trial(1,j,{...milling,orientation,installation:"I",millCode:"08",holderCode:"H1",profileMacro:"P"});
    assert.ok(b.pairs.every(p=>p.profile.fits));
    for(const v of b.billets.filter(x=>x.mill)){
      const {motion,paths}=v.mill;
      assert.equal(motion.hitCount,0);
      assert.equal(motion.release,false);
      assert.ok(motion.minGap>=motion.clearance);
      assert.equal(expectedFields(v,b).find(([name])=>name==="Houdercode")[1],"H1");
      assert.equal(paths.at(-1).passes[0].moves[0].from,null);
      let count=0;
      for(const path of paths){
        const k="UVW".indexOf(path.face[0]),dir=path.face[1]==="+"?1:-1;
        for(const pass of path.passes){
          assert.equal(pass.moves.length,2+pass.reliefs.length);
          for(const move of pass.moves){
            count++;
            assert.equal(move.entry[k],move.exit[k]);
            assert.ok(dir*(move.entry[k]-pass.points[0][k])>=motion.approach);
            if(move.from)assert.equal(move.from[k],move.entry[k]);
          }
        }
      }
      assert.equal(motion.entries,count);
    }
  }
});
test("Insufficient clearance and holder overlap cannot pass unnoticed",()=>{
  const b=trial(1,0,{...milling,holderD:110,stickout:40,clampRise:22,approach:40});
  assert.ok(b.billets.some(v=>v.mill?.motion?.hits.some(h=>h.label.includes("houder / klem"))));
  for(const bad of [{approach:12},{stickout:30},{holderL:NaN},{cornerBevel:7}]){
    const p=trial(1,0,{...milling,...bad}).billets.find(x=>x.joinery&&!x.joinery.host);
    assert.equal(p.mill.paths.length,0);
  }
  assert.ok(trial(1,0,{...milling,centreCut:false}).holds.some(s=>s.includes("Axiale inloop")));
});
test("Residential smoke routes and fire limits preserve direction and require evidence",()=>{
  const f={housing:true,compartment:"ja",intoProtectedApply:true,intoProtectedClass:"Ra",
    protectedInside:"ja",fireSeal:19,wbdbo:29,outProtectedApply:true,outProtectedClass:"R200"};
  const status=key=>frameAudit(false,f,{}).find(r=>r.name.includes(key)).status;
  assert.equal(status("4.61 lid 3"),"afwijking");
  assert.equal(status("4.62 lid 3"),"open");
  assert.equal(status("4.60 lid 1"),"afwijking");
  assert.equal(status("4.60 lid 2"),"afwijking");
  Object.assign(f,{fireSeal:20,wbdbo:30,intoProtectedClass:"R200",intoProtectedReport:"A",outProtectedReport:"B"});
  assert.equal(status("4.61 lid 3"),"bewijs beoordelen");
  assert.equal(status("4.62 lid 3"),"bewijs beoordelen");
  assert.equal(status("4.60 lid 1"),"binnen grens");
  assert.equal(status("4.60 lid 2"),"binnen grens");
});

import {jointCheck} from "./jointCheck.js";
import {roundTrip as verifyChanges} from "./protocolProfile.js";
test("Corner bench covers both local ends and rejects insufficient reach or mismatched width",()=>{
  for(const orientation of ["buiten boven","buiten onder"])for(const j of [0,1]){
    const b=trial(1,j,{...milling,orientation});
    for(const i of b.billets.filter(i=>i.joinery?.host)){
      const path=i.mill.paths.at(-1),[lo,hi]=path.box;
      assert.equal(path.finish.afterArea,0);
      assert.equal(path.finish.corners,2);
      const {stops,changes}=i.mill.motion;
      assert.deepEqual(stops.map(s=>s.corner[0]),[lo[0],hi[0]]);
      for(const s of stops){
        assert.equal(Math.abs(s.corner[2]-s.bottom),36);
        assert.equal(s.volume,123.610658);
        assert.equal(s.corner[2],path.face==="W+"?hi[2]:lo[2]);
        assert.ok(s.arcCentre.every((v,k)=>v>=lo[k]&&v<=hi[k]));
      }
      assert.equal(changes.at(-1).resume,null);
    }
  }
  for(const extra of [{cornerReach:35},{cornerEdge:5},{squareStops:false}]){
    const i=trial(1,0,{...milling,...extra}).billets.find(i=>i.joinery?.host);
    assert.ok(i.mill.paths.at(-1).finish.afterArea>0);
    assert.equal(i.mill.motion.stops,undefined);
  }
});
test("A mismatched controller change must never be patched into the reference",()=>{
  for(const j of [0,1]){
    const b=trial(1,j,{...milling,installation:"I",millCode:"T",holderCode:"H",profileMacro:"P"});
    const item=b.billets.find(i=>i.mill&&!i.joinery.host);
    const fields=expectedFields(item,b);
    const rows=fields.map(([name,value],i)=>({path:"x"+i,value:String(name.includes("wissel 1 inkomend")?"invalid":value)}));
    assert.throws(()=>verifyChanges(item,b,{rows},rows.map(r=>r.path)),/Wisselvolgorde/);
    assert.deepEqual(item.mill.motion.changes.map(c=>c.kind),["omkeren","omspannen"]);
  }
});
test("Joint load envelope separates missing, duplicate, stale and excessive loads",()=>{
  const b=trial(1,0,milling);
  const j=b.strength.results[0];
  assert.equal(j.area,556.76);
  const run=(strengthRows,extra={})=>jointCheck(b.mark,b.pairs,{...milling,strengthRows,...extra});
  const data=j.id+";G;500;1000;250;500;doc";
  const [a,c,d]=run(data+"\n"+data.replace(";G;500",";G+W;501")).results[0].rows;
  assert.equal(a.ratio,1);assert.equal(c.status,"overschrijding");assert.equal(d.status,"open");
  assert.ok(run(data,{edge:9}).errors.length);
  assert.ok(run(data.replace(";1000;",";0;")).errors.length);
  assert.equal(run(data+"\n"+data).results[0].rows[0].status,"ongeldig");
});
test("Bbl fundamental, accidental and impact demands and evidence stay separate",()=>{
  const f={housing:true,fundEd:20,fundRd:20,collapse:"ja",collapseEd:21,collapseRd:20,impactScope:"ja",impactScopeEd:1,impactScopeRd:0,structGlass:"ja"};
  const status=key=>frameAudit(false,f,{}).find(r=>r.name.includes(key)).status;
  assert.equal(status("fundamenteel · Ed"),"binnen grens");
  assert.equal(status("buitengewoon · Ed"),"afwijking");
  assert.equal(status("stoot · Ed"),"open");
  assert.equal(status("4.14 · glas"),"open");
  f.impactScope="nee";
  assert.equal(status("4.13 lid 2"),"n.v.t.");
});

import {materialCheck,penSection,stressCheck} from "./penMaterial.js";
test("Chamfered pair and project grade, tension, compression and wind duration",()=>{
  const m={...milling,woodGrade:"C24",serviceClass:2,windDuration:3,woodGamma:1.3,woodReport:"TEST",axialCase:true};
  const s=penSection(m);
  assert.equal(s.area,556.76);
  assert.equal(penSection({...m,cornerBevel:0}).I,2*12*26**3/12);
  assert.ok(s.I<2*12*26**3/12);
  const design=materialCheck(m).cases;
  assert.equal(design.G.kmod,.6);
  assert.equal(design["G+W"].kmod,.9);
  assert.equal(materialCheck({...m,serviceClass:3}).cases["G-W"].kmod,.7);
  assert.deepEqual(materialCheck({...m,woodReport:""}).cases,{});
  assert.equal(materialCheck({...m,woodGrade:"hardhout"}),null);
  const load=design.G.ft*s.area;
  assert.ok(Math.abs(stressCheck(s,design.G,load,0).ratio-1)<1e-10);
  assert.ok(stressCheck(s,design.G,-load,0).ratio<1);
  const b=trial(1,0,m),id=b.strength.results[0].id;
  const r=jointCheck(b.mark,b.pairs,{...m,strengthRows:id+";G;4000;10000;0;500;TEST\n"+id+";G+W;-4000;10000;0;500;TEST"});
  assert.equal(r.results[0].rows[0].status,"overschrijding");
  assert.ok(r.results[0].rows[1].timber.axial<0);
});
test("Lie-Nielsen reference fits a cleared rebate only with enough space and reach",()=>{
  const get=extra=>trial(1,0,{...milling,catalogueChisel:true,...extra}).billets.find(b=>b.joinery?.host).mill.motion;
  assert.equal(get({}).stops[0].edge,9.525);
  assert.equal(get({}).benchEvidence,null);
  assert.equal(get({cornerReach:150}).stops,undefined);
  assert.equal(get({rebateH:9}).stops,undefined);
});

import {glueStudy,glueTrial,detailGeometry} from "./jointDetail.js";
test("Per-tenon stresses use central Q and actual unchamfered bearing and bond faces",()=>{
  const m={...milling,woodGrade:"C24",serviceClass:2,windDuration:3,woodGamma:1.3,woodReport:"TEST"};
  const plain={...m,cornerBevel:0};
  assert.ok(Math.abs(detailGeometry(plain,penSection(plain)).shearFactor-1.5/(26*12))<1e-12);
  const b=trial(1,0,m);
  const {geometry,template}=b.strength.detail;
  assert.equal(geometry.bondMax,890);
  assert.ok(Math.abs(geometry.bearingMax-95)<1e-9);
  assert.equal(template.split("\n").length,48);
  const line=b.strength.results[0].id+";G;1;100;85;350;300;45;800;1;20;75;1.4;2;TEST";
  const run=(detailRows,extra={})=>jointCheck(b.mark,b.pairs,{...m,detailRows,...extra}).results[0].rows[0].details;
  const [a,c]=run(line);
  assert.equal(a.status,"overschrijding");assert.equal(a.ratios.splijting,350/300);
  assert.equal(a.bond,45/800);assert.equal(a.pressure,20/75);assert.equal(a.peakPressure,40/75);assert.equal(a.peakBond,45/800*1.4);
  assert.equal(c.status,"open");
  assert.equal(run(line.replace("350","250"),{woodReport:""})[0].status,"open");
  for(const bad of [line.replace(";1.4;",";0.95;"),line.replace(";75;",";96;"),line.replace("800","891"),line.replace(";85;",";0;"),line+"\n"+line])
    assert.equal(run(bad)[0].status,"ongeldig");
  assert.ok(run(line.replace(";100;",";5000;"))[0].ratios.afschuiving>1);
  assert.ok(run(line.replace(";20;",";300;"))[0].ratios.druk>1);
  assert.ok(run(line.replace(";45;",";1000;"))[0].ratios.lijm>1);
});
test("Frencken study keeps strict dimensions and avoids climate extrapolation",()=>{
  const ref={...milling,glueTemp:20,glueRH:65,glueMinutes:20,glueSeconds:5};
  assert.equal(glueStudy(ref).checks[0][1],false);
  const trial=glueStudy({...ref,...glueTrial});
  assert.ok(trial.checks.slice(0,4).every(([,v])=>v===true));
  assert.equal(glueStudy({...ref,glueTemp:23}).minutes,null);
  assert.equal(glueStudy({...ref,glueTemp:25,glueRH:80}).checks[2][1],false);
  assert.equal(glueStudy({...ref,glueSeconds:6}).checks[3][1],false);
});

test("C20 certificate is separate from historical 0819 and raw values cannot fill reports",()=>{
  const m={...milling,woodGrade:"C24",serviceClass:2,windDuration:3,woodGamma:1.3,woodReport:"TEST",
    c20:true,glueStudy:true,glueTemp:25,glueRH:80,glueMinutes:15,pressBar:20,actualGap:.3,pressSeconds:5,
    exposure:"3.3",woodLot:"LOT",species:"Vuren/Grenen",useReports:true};
  const b=trial(1,0,m);
  const study=b.strength.detail;
  assert.equal(study.glue.minutes,15);
  assert.equal(glueStudy({...m,c20:false}).minutes,12);
  assert.equal(glueStudy({...m,pressBar:21}).checks[3][1],false);
  assert.equal(study.evidence.certificate.status,"buiten klasse");
  const prefix=study.evidence.template.split("\n")[0].split(";").slice(0,8).join(";");
  const evidence=prefix+";300;1;split p2;bond p3;design p1";
  const detailRows=b.strength.results[0].id+";G;1;100;85;350;;45;800;;20;75;1.4;2;TEST";
  const run=(testRows,extra={})=>jointCheck(b.mark,b.pairs,{...m,detailRows,testRows,...extra}).results[0].rows[0].details[0];
  assert.equal(run("").status,"ongeldig");
  assert.equal(run(evidence).ratios.splijting,350/300);
  assert.equal(run(evidence).fg,1);
  assert.equal(run(evidence,{woodLot:"LOT2"}).status,"ongeldig");
  assert.equal(run(evidence,{c20:false}).status,"ongeldig");
  assert.equal(run(evidence,{detailRows:detailRows.replace("350;;","350;900;")}).status,"ongeldig");
  assert.equal(run(evidence+"\n"+evidence).status,"ongeldig");
});
