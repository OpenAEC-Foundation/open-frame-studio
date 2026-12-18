import test from "node:test";
import assert from "node:assert/strict";
import {aansluitDoorsnede,turn} from "./aansluitDoorsnede.js";
import {finishDefault,wallStrips} from "./wallReturn.js";

const wall={outerLeafMm:100,neggeMm:60,cavityMm:150,insulationMm:130,innerLeafMm:120};
const carrier={kind:"spouwlat",height:22,width:70,offsetMm:40};
const gaps={outerLeaf:7,insulation:0,innerLeaf:16};
function fixture(){
  return {frame:{frameWidth:67,frameDepth:114,edges:Array.from({length:4},()=>({carrier})),aansluiting:{wall}},
    studio:{details:Array.from({length:4},()=>({gaps:{...gaps},finishes:[]}))}};
}
test("independent reveals keep zero and notch just the obstructed insulation depth",()=>{
  const k=fixture();
  k.frame.edges[0].overig=[{height:12,width:24,offsetMm:80}];
  const s=aansluitDoorsnede(k,0);
  assert.deepEqual(s.gaps,gaps);
  assert.deepEqual(s.bands.insulation,[
    {start:60,end:80,gap:22},{start:80,end:104,gap:34},
    {start:104,end:110,gap:22},{start:110,end:190,gap:0}
  ]);
  assert.equal(s.bands.outerLeaf[0].gap,7);
  assert.equal(s.bands.innerLeaf[0].gap,16);
  k.studio.details[0].gaps={};
  assert.equal(aansluitDoorsnede(k,0).gaps.outerLeaf,27);
  assert.equal(aansluitDoorsnede(k,1).gaps.outerLeaf,7);
});
test("3D wall responds independently on all four sides and every depth interval",()=>{
  const k=fixture();
  k.studio.details[1].gaps.insulation=28;
  k.studio.details[2].gaps.insulation=40;
  const edges=k.studio.details.map((_,i)=>aansluitDoorsnede(k,i).bands.insulation);
  const parts=wallStrips({x:0,y:0,width:900,height:1400},edges,60,190);
  assert.equal(parts.length,8);
  assert.deepEqual(parts.map(({z,d})=>[z,d]).filter((_,i)=>i%4===0),[[60,50],[110,80]]);
  assert.equal(parts[2].rect.x+parts[2].rect.width,-22);
  assert.equal(parts[6].rect.x+parts[6].rect.width,0);
  assert.equal(parts[3].rect.x,928);
  assert.equal(parts[0].rect.y+parts[0].rect.height,-40);
});
test("sill follows finished wall plus 35 mm and lining can move independently",()=>{
  const k=fixture();
  const sill=finishDefault("sill",wall,114,16);
  assert.equal(sill.start+sill.width,345);
  for(const [side,d] of k.studio.details.entries()){
    d.finishes=[sill,{...finishDefault("lining",wall,114,16),offset:-18}];
    const parts=aansluitDoorsnede(k,side).shapes.filter(p=>p.kind==="finish");
    assert.equal(parts.length,side===3?2:1);
    assert.deepEqual(parts.at(-1).points[0],turn(side,[-18,114]));
  }
});

test("a masonry clash is reported without silently changing the requested gap",()=>{
  const k=fixture();
  k.frame.edges[0].carrier={...carrier,offsetMm:0};
  const s=aansluitDoorsnede(k,0);
  assert.deepEqual(s.collisions,["buitenblad"]);
  assert.equal(s.bands.outerLeaf[0].gap,7);
  assert.deepEqual(aansluitDoorsnede(k,1).collisions,[]);
});
