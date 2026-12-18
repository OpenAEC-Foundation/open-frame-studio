import test from "node:test";
import assert from "node:assert/strict";
import { analyse, assemblyOwners } from "./ifcScene.js";
import { labelRows } from "./barcode.js";
const c={placement:{x:0,y:0,z:-130,orientation:0},kind:"Deur",operation:"SINGLE_SWING_LEFT"};
const box=(id,x,z,X,Z,extra={})=>({id,xyz:[x/1000,z/1000,0,X/1000,Z/1000,.114],idx:[],...extra});
test("IFC height comes from geometry, preserving floor offset and handedness",()=>{
 const a=analyse(c,[box(1,0,0,987.96,2379.9)]);
 assert.deepEqual([a.width,a.height,a.offset[2]],[988,2380,130]);
 assert.deepEqual(a.panels,["door:left"]);
});
test("IFC curtain needs frames and infill, detects transom and both opening sides",()=>{
 const wall={...c,kind:"Vliesgevel"};
 const members=[box(1,0,0,60,2400,{member:true}),box(2,940,0,1000,2400,{member:true}),box(3,0,2000,1000,2060,{member:true})];
 assert.equal(analyse(wall,members),null);
 const run=op=>analyse(wall,[...members,box(4,60,2060,940,2340,{fill:true,name:"Glas"}),box(5,60,60,940,2000,{fill:true,name:"Deur",op})]);
 const a=run("SINGLE_SWING_LEFT");
 assert.deepEqual(a.rows,[370]);
 assert.deepEqual(a.panels,["fixed:","door:left"]);
 assert.notEqual(a.signature,run("SINGLE_SWING_RIGHT").signature);
});
test("IFC mark labels account for every occurrence",()=>{
 assert.equal(labelRows([{k:{mark:"K",studio:{ifcInstances:[{},{}]}}}],false)[0].copies,2);
});

test("Sectional tracks must not become a 2400 mm deep hinged frame",()=>{
 assert.equal(analyse({...c,name:"DO_sectionaaldeur"},[box(1,0,0,2560,2600)]),null);
});

test("Nested sash and glass share the frame selection, adjacent frames stay separate",()=>{
 const frame={expressId:1,children:[2,3,4]};
 const sash={expressId:2,children:[3]};
 const neighbour={expressId:5,children:[]};
 for(const rows of [[frame,sash,neighbour],[sash,neighbour,frame]]){
  const owners=assemblyOwners(rows);
  for(const id of [1,2,3,4])assert.equal(owners.get(id),frame);
  assert.equal(owners.get(5),neighbour);
 }
});
