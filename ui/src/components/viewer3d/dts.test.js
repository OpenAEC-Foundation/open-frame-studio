import test from "node:test";
import assert from "node:assert/strict";
import * as T from "three";
import {addDts, inspectDts} from "./dts.js";
import {sillControlDxf} from "../../lib/sillCad.js";

test("PS0100 houdt de kamers open en scheidt bovenwand, onderwand en neut",()=>{
  const outer=[[0,0],[0,114],[38,114],[38,0]];
  const chamber=[[4,4],[4,110],[34,110],[34,4]];
  const plan=[[0,0],[67,0],[67,114],[0,114]];
  const d={article:"PS0100",supplier:"BUVA IsoStone",length:200,section:outer,
    chambers:[chamber],bores:[],timberStart:90,anchors:[],releaseHolds:["Z50 / Z56"],
    runoff:[[35,1],[38,52]],isostone:{accessDiameter:18.5,upperBore:8.5,neutBore:12,
      screwSeats:[34,34],auxiliaryZ:[50,56]},
    cad:{source:"test",sha:"test",rings:[outer,chamber],end:plan.map(p=>[...p,0])},
    blocks:[{x:0,width:67,plan,axes:[[33.5,30],[33.5,92]]}]};
  const group=new T.Group();
  addDts(T,group,d,0);
  group.updateMatrixWorld(true);
  const hit=(role,x,z,h=-10,dy=1)=>new T.Raycaster(new T.Vector3(x,h,z-57),new T.Vector3(0,dy,0))
    .intersectObject(group.children.find(c=>c.userData.role===role))[0]?.point.y;
  for(const z of [30,92]){
    assert.equal(hit("dts-sill",33.5,z),undefined);
    assert.equal(hit("dts-neut",33.5,z),undefined);
    assert.equal(hit("dts-sill",39,z),34);
    assert.equal(hit("dts-sill",44,z),0);
    assert.equal(hit("dts-sill",44,z,20,-1),4);
    assert.equal(hit("dts-neut",41,z),38);
  }
  for(const z of [50,56])assert.equal(hit("dts-neut",33.5,z),38);
  const file=sillControlDxf(d);
  assert.equal(file.match(/\r\nCIRCLE\r\n/g).length,6);
  assert.match(file,/STOP Z50 \/ Z56/);
});

for(const groove of [false,true]) test("DTS BI51 boortrap en montage "+(groove?"met":"zonder")+" loodsponning",()=>{
  const d={
    article:groove?"4644005":"464400",length:1050,depths:[30,84],anchors:[167,467,767,883],
    section:[[0,0],[47,0],[50,36],[67,53],[67,63],[45,63],[45,73],[50,73],[50,114],[0,114]],
    blocks:[{article:464410,x:0,width:67,plan:[[0,0],[67,0],[67,63],[50,63],[50,114],[0,114],[0,99],[10,99],[10,15],[0,15]]}],
    bores:[["Dorpel",25,0,32],["Dorpel",14,32,67],["Neut",20,0,76],["Neut",14,76,96]].map(([part,diameter,bottom,top])=>({part,diameter,bottom,top}))
  };
  if(groove) d.section.push([0,67],[14,67],[14,15],[0,15]);
  const group=new T.Group();
  addDts(T,group,d,2350);
  group.updateMatrixWorld(true);
  const member=role=>group.children.find(c=>c.userData.role==="dts-"+role);
  function face(role,x,z){
    const hits=new T.Raycaster(new T.Vector3(x,-2400,z-57),new T.Vector3(0,1,0)).intersectObject(member(role));
    return hits.length?hits[0].point.y+2350:null;
  }
  for(const z of d.depths){
    assert.equal(face("sill",33.5,z),null);
    assert.equal(face("neut",33.5,z),null);
    assert.equal(face("sill",44,z),32);
    assert.equal(face("neut",42,z),76);
    assert.equal(face("sill",47,z),groove&&z===30?14:0);
  }
  inspectDts(group,true);
  assert.equal(member("axis").visible,true);
  assert.equal(member("sill").position.y,-2590);
  inspectDts(group,false);
  assert.equal(member("axis").visible,false);
  assert.equal(member("sill").position.y,-2350);
});

test("DTS afvoer blijft open door de buitenwand, met materiaal naast het kanaal",()=>{
  const d={
    article:"464400",length:1034,depths:[30,84],anchors:[],
    section:[[0,0],[47,0],[50,36],[67,53],[67,63],[45,63],[45,73],[50,73],[50,114],[0,114]],
    blocks:[{article:"464410",x:0,width:67,axes:[[33.5,30],[33.5,84]],plan:[[0,0],[67,0],[67,63],[50,63],[50,114],[0,114]]}],
    bores:[["Dorpel",25,0,32],["Dorpel",14,32,67],["Neut",20,0,76],["Neut",14,76,96]].map(([part,diameter,bottom,top])=>({part,diameter,bottom,top})),
    drain:{angle:20,diameter:10,positions:[80,370,660,950],inlet:[45,63],outlet:[45-63*Math.tan(Math.PI/9),0]}
  };
  const group=new T.Group();
  addDts(T,group,d,2350);group.updateMatrixWorld(true);
  const sill=group.children.find(c=>c.userData.role==="dts-sill");
  const angle=Math.PI/9;
  const cast=x=>new T.Raycaster(new T.Vector3(x,-2350+d.drain.outlet[0]-2*Math.tan(angle),-59),
    new T.Vector3(0,Math.sin(angle),Math.cos(angle)),0,69).intersectObject(sill);
  for(const x of d.drain.positions){
    assert.equal(cast(x).length,0);
    assert.ok(cast(x+7).length>0);
  }
  const bottom=x=>new T.Raycaster(new T.Vector3(x,-2400,-27),new T.Vector3(0,1,0)).intersectObject(sill);
  assert.equal(bottom(33.5).length,0);
  assert.ok(Math.abs(bottom(44)[0].point.y+2350-32)<0.01);
});
