import test from "node:test";
import assert from "node:assert/strict";
import * as THREE from "three";
import {sections,berduLeaf,routingCheck,assignSections} from "./supplierSections.js";
import {buildFrameGroup} from "../components/viewer3d/frameGroup.js";
import {sectionCapsAt} from "../components/viewer3d/systemSection.js";
import {aansluitDoorsnede} from "./aansluitDoorsnede.js";
import {sheet,lockOverlay} from "./partSheet.js";

const profiles=[...sections.values()];
function order(id="berdu-rz200-50",side="left"){
  const p=sections.get(id);
  return {interior:id.startsWith("berdu"),frame:{material:{wood:"meranti"},frameWidth:67,frameDepth:p.depth,
    outerWidth:1032,outerHeight:2190,shape:{shapeType:"rectangular"},profile:{id,name:p.name}},
    cells:[{panelType:"door"}],hingeRouting:{side,profileId:id,centres:[245,1060,1925],width:41,depth:3,jig:"5146000"}};
}
function model(k,cellRects=[]){
  const g=buildFrameGroup(THREE,k,{outerRect:{x:0,y:0,width:1032,height:2190},
    frameRects:[{x:67,y:0,width:898,height:67},{x:67,y:2190,width:898,height:0},
      {x:0,y:0,width:67,height:2190},{x:965,y:0,width:67,height:2190}],cellRects},profiles);
  g.updateMatrixWorld();return g;
}

for(const side of ["left","right"])test("RZ 200 actual rebate, hinge radii, cap and workshop projection · "+side,()=>{
  const k=order(undefined,side),group=model(k);
  const stock=group.children.find(c=>c.userData.routing);
  assert.ok(stock);
  const left=side==="left";
  function face(y,v){
    const ray=new THREE.Raycaster(new THREE.Vector3(516,-y,v-51),new THREE.Vector3(left?-1:1,0,0));
    const hit=ray.intersectObject(stock)[0];
    assert.ok(hit,"closed jamb");
    return Math.round((516-hit.distance)*100)/100;
  }
  assert.equal(face(245,80),47);
  assert.equal(face(245,58),50);
  assert.equal(face(245-43,62),50);
  assert.equal(face(245-43,77),47);
  assert.equal(face(245-46,77),50);
  assert.equal(face(1060,90),47);
  assert.equal(face(1925,84),47);
  assert.equal(face(910,84),50);
  assert.equal(face(950,15),67);
  const caps=sectionCapsAt(THREE,group,245,"y",true);
  const capRay=new THREE.Raycaster(new THREE.Vector3(left?49:983,0,29),new THREE.Vector3(0,-1,0));
  assert.equal(capRay.intersectObject(caps).length,0,"empty hinge pocket stays open in section");
  capRay.ray.origin.x=left?46:986;
  assert.ok(capRay.intersectObject(caps).length>0);
  const cut={pieceId:"BI01-S",memberType:"frame_"+side,netLengthMm:2123,mortises:[],material:"Hout",miterLeftDeg:90,miterRightDeg:90};
  const warnings=[];
  assignSections(k,[cut],warnings);
  assert.equal(cut.supplier.route.depth,3);
  assert.equal(cut.supplier.route.offset,3);
  const svg=sheet({mark:"BI01",parts:[],warnings,count:1},cut,"A");
  assert.match(svg,/Urlings 5146000/);assert.match(svg,/200.5 – 289.5/);
  assert.match(svg,/vanaf stijl 178 mm/);assert.match(svg,/Snoergroef/);assert.doesNotMatch(svg,/NaN|undefined/);
  assert.ok(warnings.some(w=>w.includes("Malspeling")));
});

test("supplier data retains all four rebate sizes and the seal slot only for snoer",()=>{
  for(const size of [45,50,59,64]){
    const k=order("berdu-rz200-"+size),profile=sections.get(k.frame.profile.id);
    assert.deepEqual(berduLeaf(k),{standard:true,width:926,height:2115,gap:22,thickness:size>=59?54:40});
    assert.ok(profile.crossSection.some(([x,y])=>x===50&&y===102-size));
    assert.equal(profile.crossSection.some(([x,y])=>x===55.5&&y===96-size),[50,64].includes(size));
    const a=aansluitDoorsnede(k,0),b=aansluitDoorsnede(k,1);
    assert.deepEqual(a.shapes[0].points,profile.crossSection);
    assert.deepEqual(b.shapes[0].points,a.shapes[0].points.map(([x,y])=>[-x,y]));
    assert.equal(aansluitDoorsnede(k,3).shapes.some(s=>s.kind==="frame"),false);
  }
});
test("Provix nominal head and jamb agree on the 57 mm shoulder and differ at water groove",()=>{
  const k=order("provix-bu-4");
  k.frame.topProfile={id:"provix-bu-1"};
  const cuts=["left","top"].map(s=>({memberType:"frame_"+s}));
  assignSections(k,cuts,[]);
  for(const cut of cuts)assert.ok(cut.supplier.profile.crossSection.some(([u,v])=>u===50&&v===57));
  assert.ok(cuts[1].supplier.profile.crossSection.some(([u,v])=>u===61&&v===8.3));
  assert.equal(routingCheck(k).route,undefined);
});
test("invalid or stale orders never reach the mesh or sheet",()=>{
  const k=order("provix-bu-6");
  k.hingeRouting.jig="5141010";
  assert.equal(routingCheck(k).route.offset,5);
  for(const changes of [{width:70},{centres:[245,255]},{centres:[2200]},{profileId:"old"},{depth:0},{jig:"unknown"}]){
    assert.ok(routingCheck(k,{...k.hingeRouting,...changes}).issue);
  }
  k.frame.outerHeight=999;
  assert.ok(routingCheck(k).issue);
  assert.ok(model(k).children.every(c=>!c.userData.routing));
});

import {glassCheck,fallCheck} from "./sectionAudit.js";
test("KVT checks the actual drainage path and head groove for external fixed glazing",()=>{
  const k=order("provix-bu-4");
  k.cells[0].panelType="fixed_glass";
  k.frame.topProfile={id:"provix-bu-1"};
  k.frame.sillProfile={id:"ofs-vast-voet"};
  const checks=glassCheck(k);
  assert.equal(checks.length,6);
  assert.ok(checks.every(c=>c.ok));
  k.frame.sillProfile.id="wood-meranti-67x150";
  assert.ok(glassCheck(k).some(c=>!c.ok&&c.side==="bottom"));
  assert.equal(fallCheck([[0,0],[35,0],[43,55],[60,55],[60,100],[0,100]]).clear,false);
  k.interior=true;
  assert.deepEqual(glassCheck(k),[]);
});
test("KVT distinguishes the 14 and 16 mm lower glass rebate limits",()=>{
  const k=order("provix-bu-4");
  k.cells[0].panelType="fixed_glass";
  k.frame.sillProfile={id:"probe"};
  const p={material:"wood",sponning:{depth:15,type:"binnensponning"}};
  const cat=new Map([["probe",p]]);
  assert.ok(glassCheck(k,cat)[0].ok);
  p.sponning.type="buitensponning";
  assert.equal(glassCheck(k,cat)[0].ok,false);
});

for(const side of ["left","right"])test("Provix 6 has the pocket on the exterior face · "+side,()=>{
  const k=order("provix-bu-6",side);
  const stock=model(k).children.find(c=>c.userData.routing);
  const {v0,v1}=stock.userData.routing;
  assert.deepEqual([v0,v1],[0,41]);
  function face(v,y=245){
    const ray=new THREE.Raycaster(new THREE.Vector3(516,-y,v-57),new THREE.Vector3(side==="left"?-1:1,0,0));
    return Math.round(516-ray.intersectObject(stock)[0].distance);
  }
  assert.deepEqual([face(20),face(60),face(80),face(20,310)],[47,50,67,50]);
});

for(const side of ["left","right"])test("Door and jamb share a hinge centre · "+side,()=>{
  const k=order(undefined,side);
  k.hingeRouting.leafPocket={width:32,depth:3};
  const {route}=routingCheck(k);
  assert.deepEqual(route.leafPocket.localCentres,[192,1007,1872]);
  const stock=model(k,[{cellIndex:0,rect:{x:67,y:67,width:898,height:2123}}]).children.find(c=>c.userData.routing?.onLeaf);
  assert.ok(stock);
  const left=side==="left";
  function face(y,v){
    const ray=new THREE.Raycaster(new THREE.Vector3(left?0:1032,-y,v-51),new THREE.Vector3(left?1:-1,0,0));
    return Math.round(ray.intersectObject(stock)[0].distance);
  }
  assert.deepEqual([face(245,80),face(245,65),face(305,80),face(1060,82)],[56,53,53,56]);
  const cut={pieceId:"test",memberType:"frame_"+side,netLengthMm:2123,mortises:[],material:"Hout"};
  assignSections(k,[cut],[]);
  const svg=sheet({mark:"BI01",parts:[],warnings:[],count:1},cut,"A");
  assert.match(svg,/deur 192 mm/);
  assert.match(svg,/Deur 32 × 3 mm · achterhout 8/);
  k.hingeRouting.leafPocket.width=40;
  assert.ok(routingCheck(k).issue);
  k.hingeRouting.leafPocket.width=32;
  k.frame.outerHeight-=1;
  assert.ok(routingCheck(k).issue);
});

for(const side of ["left","right"])test("Exterior door · pilot bore, lock and sheets · "+side,()=>{
  const k=order("provix-bu-6",side);
  Object.assign(k.hingeRouting,{centres:[245],leafPocket:{width:38,depth:3},ivana:{diameter:2.5,depth:30},
    nemef:{model:"4139",plateTop:920,caseTop:960,axis:32}});
  const group=model(k,[{cellIndex:0,rect:{x:67,y:67,width:898,height:2056}}]);
  const leaf=group.children.find(c=>c.userData.lock);
  const jamb=group.children.find(c=>c.userData.routing&&!c.userData.routing.onLeaf);
  assert.deepEqual(leaf.userData.routing.localCentres,[175]);
  const left=side==="left";
  function hit(mesh,y,v,dir){
    const dx=dir*(left?1:-1);
    const ray=new THREE.Raycaster(new THREE.Vector3(dx>0?0:1032,-y,v-57),new THREE.Vector3(dx,0,0));
    return Math.round(ray.intersectObject(mesh)[0].distance);
  }
  assert.equal(hit(leaf,263,28,1),86);
  assert.equal(hit(leaf,245,28,1),56);
  assert.equal(hit(jamb,263,31,-1),1032-17);
  assert.equal(hit(leaf,1100,32,-1),132);
  assert.equal(hit(leaf,1000,32,-1),57);
  assert.equal(hit(leaf,900,32,-1),53);
  const cuts=[side,left?"right":"left"].map(s=>({pieceId:s,memberType:"frame_"+s,netLengthMm:2056,miterLeftDeg:90,miterRightDeg:90,mortises:[],material:"Hout"}));
  assignSections(k,cuts,[]);
  const [a,b]=cuts.map(c=>sheet({mark:"BU02",parts:[],warnings:[],count:1},c,"A"));
  assert.match(a,/deur 175 mm/);
  assert.match(a,/Ivana 46679/);
  assert.match(b,/150 × 19 × 79/);
  k.hingeRouting.ivana.diameter=4.5;
  assert.ok(routingCheck(k).issue);
  k.hingeRouting.ivana=null;
  k.hingeRouting.nemef.axis=60;
  assert.ok(routingCheck(k).issue);
});

for(const side of ["left","right"])test("Through bores, plate screws, pin and strike · "+side,()=>{
  const k=order("provix-bu-6",side);
  const job=k.hingeRouting;
  Object.assign(job,{width:39,centres:[245],leafPocket:{width:38,depth:3},
    ivana:{diameter:2.5,depth:30,receiverDepth:16},nemef:{model:"4139",plateTop:920,caseTop:960,axis:32,
      spindle:{y:995,tail:18},screws:{upper:12,lower:226,diameter:2.5,depth:30},
      strike:{start:940,lip:3,offset:20,width:18,length:152}}});
  const group=model(k,[{cellIndex:0,rect:{x:67,y:67,width:898,height:2056}}]);
  const leaf=group.children.find(c=>c.userData.lock),strike=group.children.find(c=>c.userData.strike);
  const pin=group.children.find(c=>c.userData.securityPin);
  const left=side==="left";
  assert.ok(pin&&leaf&&strike);
  assert.ok(sectionCapsAt(THREE,group,245,"y",true).children.some(m=>m.material.color.getHex()===0x38738d));
  const cuts=[side,left?"right":"left"].map(s=>({pieceId:s,memberType:"frame_"+s,netLengthMm:2056,miterLeftDeg:90,miterRightDeg:90,mortises:[],material:"Hout"}));
  assignSections(k,cuts,[]);
  const [a,b]=cuts.map(c=>sheet({mark:"BU02",parts:[],warnings:[],count:1},c,"A"));
  assert.match(a,/opname Ø18 × 16/);
  assert.match(b,/5664011.*PC72/);
  assert.match(b,/VS4000-II/);
  assert.match(b,/12 \/ 226 vanaf plaatkop/);
  assert.doesNotMatch(b,/undefined|NaN/);
  function hit(mesh,y,v,dir){
    const dx=dir*(left?1:-1);
    const ray=new THREE.Raycaster(new THREE.Vector3(dx>0?0:1032,-y,v-57),new THREE.Vector3(dx,0,0));
    return Math.round(ray.intersectObject(mesh)[0].distance);
  }
  assert.equal(hit(leaf,1002,32,-1),87);
  assert.equal(hit(strike,1065,32,1),1006);
  assert.equal(hit(strike,1024,32,1),985);
  const hinge=group.children.find(c=>c.userData.routing&&!c.userData.routing.onLeaf);
  assert.equal(hit(hinge,245,25.75,-1),1001);
  function passes(y){
    const ray=new THREE.Raycaster(new THREE.Vector3(left?929:103,-y,-100),new THREE.Vector3(0,0,1));
    return !group.children.filter(c=>c.isMesh&&!c.userData.profileId).some(m=>ray.intersectObject(m).length);
  }
  for(const y of [1065,1137,1147,1155])assert.ok(passes(y),String(y));
  assert.equal(passes(1100),false);
  for(const [obj,key,value] of [[job.ivana,"receiverDepth",10],[job.nemef.spindle,"y",9800],
    [job.nemef.strike,"width",26],[job.nemef.screws,"upper",60]]){
    const orig=obj[key];obj[key]=value;assert.ok(routingCheck(k).issue);obj[key]=orig;
  }
});

for(const side of ["left","right"])test("VS4000-II revision 4 · measured Y/Z depths · "+side,()=>{
  const k=order("provix-bu-6",side);
  const strike={start:940,lip:3,offset:21,length:150,width:22,zEnd:22};
  const lock={model:"4139",plateTop:920,caseTop:960,axis:32,spindle:{y:995,tail:18},strike};
  k.hingeRouting.nemef=lock;
  const g=model(k),stock=g.children.find(c=>c.userData.strike);
  assert.ok(stock);
  const dir=side==="left"?1:-1;
  function depth(y,v=32){
    const ray=new THREE.Raycaster(new THREE.Vector3(516,-1010-y,v-57),new THREE.Vector3(dir,0,0));
    return Math.round(50-516+ray.intersectObject(stock)[0].distance);
  }
  assert.deepEqual([depth(13),depth(32),depth(96),depth(160),depth(179)],[3,10,26,10,3]);
  assert.deepEqual([depth(96,21.5),depth(96,20.5)],[26,3]);
  assert.ok(routingCheck(k).route.nemef.holds.some(t=>t.includes("Ø17")));
  const cut={pieceId:"test",memberType:side==="left"?"frame_right":"frame_left",netLengthMm:2056,miterLeftDeg:90,miterRightDeg:90,mortises:[],material:"Hout"};
  assignSections(k,[cut],[]);
  const svg=sheet({mark:"BU02",parts:[],warnings:[],count:1},cut,"A");
  const overlay=lockOverlay(cut,"<A>");
  assert.ok(overlay.includes("5664011")&&overlay.includes("&lt;A&gt;")&&!overlay.includes("undefined"));
  assert.ok(svg.includes("22 / 106 / 22")&&svg.includes("D000088056/4"));
  for(const [key,val] of [["width",18],["zEnd",64],["zEnd",0],["lip",10],["length",152]]){
    const old=strike[key];strike[key]=val;assert.ok(routingCheck(k).issue);strike[key]=old;
  }
});

for(const side of ["left","right"])test("4139/17 A · zones, cylinder and two bolt envelopes · "+side,()=>{
  const k=order("provix-bu-6",side);
  const bolts=[84,128].map((centre,i)=>({centre,height:22,width:9,throwMm:i?20:12,window:centre-20,
    clearHeight:28,clearWidth:14,clearDepth:21,lateral:0}));
  const l={model:"4139",revision:"9413917531_A",plateTop:920,caseTop:960,axis:32,bolts,
    strike:{start:940,offset:15,length:162,width:22,zEnd:19.5,lip:1.5},
    spindle:{y:995,tail:17},screws:{upper:12,lower:226,diameter:2.5,depth:30}};
  k.hingeRouting.nemef=l;
  const r=routingCheck(k).route.nemef;
  assert.deepEqual([r.width,r.depth,r.spindle.lower],[18,82,18]);
  assert.deepEqual(r.fit.map(b=>b.free),[true,true]);
  assert.equal(r.fit[1].margins.bodem,4);
  l.revision="4139-17-12";
  const alt=routingCheck(k).route.nemef;
  assert.deepEqual([alt.width,alt.depth,alt.spindle.lower],[18,82,12]);
  l.revision="9413917531_A";
  const record={source:"TEST",article:"9413917531",revision:"T",sha256:"a".repeat(64),variant:"4139/9413917531_A"};
  l.cad=[{...record,kind:"case",values:[40,150,17,81]},
    {...record,kind:"outline",values:[4,73,-4.5,95,-4.5,95,4.5,73,4.5,4,117,-4.5,139,-4.5,139,4.5,117,4.5]}];
  l.order={ean:"8713515136998",lot:"<test>",revision:"R1"};
  assert.match(routingCheck(k).issue,/EAN/);
  l.order.ean="8713515123400";
  l.order.revision="";
  assert.match(routingCheck(k).issue,/lot/);
  l.order.revision="R1";
  assert.deepEqual(routingCheck(k).route.nemef.audit.margins,[0,0,0.5,1]);
  l.cad[1].values[1]=72;
  assert.ok(routingCheck(k).issue);
  l.cad[1].values[1]=73;
  assert.equal(r.audit.jig,null);
  assert.equal(r.audit.released,false);
  assert.deepEqual(r.audit.errors,[]);
  bolts[1].throwMm=19;
  assert.match(routingCheck(k).route.nemef.audit.errors[0],/Nachtschoot 19.*20/);
  bolts[1].throwMm=20;
  const group=model(k,[{cellIndex:0,rect:{x:67,y:67,width:898,height:2056}}]);
  assert.equal(group.children.filter(c=>c.userData.boltFit?.free).length,2);
  const day=group.children.find(c=>c.userData.boltFit?.name==="Dag");
  assert.equal(day.geometry.type,"ExtrudeGeometry");
  const bounds=new THREE.Box3().setFromObject(day);
  assert.deepEqual(bounds.getSize(new THREE.Vector3()).toArray(),[12,22,9]);
  const stock=group.children.find(c=>c.userData.strike);
  const dir=side==="left"?1:-1;
  function depth(y){
    const ray=new THREE.Raycaster(new THREE.Vector3(516,-1010-y,32-57),new THREE.Vector3(dir,0,0));
    return Math.round(50-516+ray.intersectObject(stock)[0].distance);
  }
  assert.deepEqual([depth(34.4),depth(34.6),depth(157.4),depth(157.6)],[10,26,26,10]);
  const cut={pieceId:"test",memberType:side==="left"?"frame_right":"frame_left",netLengthMm:2056,miterLeftDeg:90,miterRightDeg:90,mortises:[],material:"Hout"};
  assignSections(k,[cut],[]);
  const svg=lockOverlay(cut);
  assert.ok(svg.includes("8713515123400")&&svg.includes("&lt;test&gt;")&&svg.includes("Productierevisie R1"));
  assert.ok(svg.includes("<polygon")&&svg.includes("achterruimte 1 mm"));
  assert.ok(svg.includes("19.5 / 123 / 19.5")&&svg.includes("24.5 / 167.5")&&svg.includes("Ø18 en Ø18"));
  for(const [key,val] of [["lateral",3],["window",67],["clearDepth",8],["throwMm",3]]){
    const old=bolts[0][key];bolts[0][key]=val;
    assert.equal(routingCheck(k).route.nemef.fit[0].free,false);
    bolts[0][key]=old;
  }
  l.strike.zEnd=22;
  assert.ok(routingCheck(k).issue);
  l.strike.zEnd=19.5;l.model="4119";
  assert.ok(routingCheck(k).issue);
});

import {measuredOrder} from "./boltFit.js";
test("Order jig datums and cylinder revisions remain distinct",()=>{
  const data={length:238,secondFromFoot:12.25,totalDepth:34,opening:35,lower:18};
  assert.deepEqual(measuredOrder(data),{second:225.75,pilot:30,tail:17});
  assert.equal(measuredOrder({...data,lower:12}).tail,20);
  assert.deepEqual(measuredOrder({...data,secondFromFoot:-1,totalDepth:4,opening:10}),{second:null,pilot:null,tail:null});
});

test("Nemef /17 catalogue checks stay separate from the hinge jig",()=>{
  for(const [model,sku,pc] of [["4119","1266545-0",55],["4139","1266550-0",72]]){
    const k=order();
    k.hingeRouting.nemef={model,plateTop:930,caseTop:960,axis:20};
    const {audit:a}=routingCheck(k).route.nemef;
    assert.equal(a.jig.sku,sku);
    assert.equal(a.jig.offset,3);
    assert.equal(a.checks.find(c=>c.name==="PC").expected,pc);
    assert.equal(a.checks.at(-1).status,"open");
    assert.equal(a.released,false);
    k.hingeRouting.nemef.template="HMB 309501 rev 2";
    const h=routingCheck(k).route.nemef.audit;
    if(model==="4119")assert.equal(h.jig.offset,2.5);
    else assert.match(h.errors[0],/4119/);
    k.hingeRouting.nemef.template="HMB 309502";
    assert.match(routingCheck(k).route.nemef.audit.errors[0],/DM60/);
  }
});

test("Nauta TEK uses plate-face datums independently of the general matrix",()=>{
  for(const [model,top,axis,kruk,pitch,height,depth] of [["4119",28.7,50,72.2,154,122,83.3],["4139",44,51,94.5,213,150,82]]){
    const k=order();
    k.hingeRouting.nemef={model,drawing:true,...(model==="4139"?{revision:"9413917531_A"}:{}),
      plateTop:900,caseTop:900+top,axis:20,spindle:{y:900+kruk,tail:17},
      screws:{upper:11,lower:11+pitch,diameter:2.5,depth:30}};
    const l=routingCheck(k).route.nemef;
    assert.deepEqual([l.height,l.depth,l.spindle.dm],[height,depth,axis]);
    assert.deepEqual(l.audit.errors,[]);
    const svg=lockOverlay({supplier:{lock:l},pieceId:"test"});
    assert.ok(svg.includes("cy="+String.fromCharCode(34)+(98+axis))&&svg.includes("h.o.h. "+pitch));
    k.hingeRouting.nemef.screws.lower++;
    assert.match(routingCheck(k).route.nemef.audit.errors[0],/Schroefafstand/);
  }
});
