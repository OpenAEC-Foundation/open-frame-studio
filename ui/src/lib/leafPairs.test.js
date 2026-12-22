import test from "node:test";
import assert from "node:assert/strict";
import {Vector3} from "three";
import {checker,sweepSpec} from "./sweep3d.js";
import {leafPairs,pairContact} from "./leafPairs.js";
import {assumedHandle,leafBoxes} from "./leafHardware.js";

const leaf=(x,w,h=2000,cell=0)=>({role:"Sash",offset:0,depth:60,cell,path:[[x,0],[x+w,0],[x+w,h],[x,h]]});
const item={key:"a",height:2000,placement:{x:0,y:0,z:0,orientation:0}};
const spec=(x,w,right,inward=true,boxes=[])=>sweepSpec(item,leaf(x,w),right,90,inward,false,boxes);

test("two leaves hung back to back turn free, two facing leaves with a small gap touch",()=>{
 // hung on the outer sides, meeting in the middle
 assert.equal(pairContact(spec(0,900,false),spec(910,900,true)),null);
 // hung on one narrow mullion they stand clear, for the axis lies on the face
 assert.equal(pairContact(spec(0,900,true),spec(940,900,false)),null);
 // hung on the shared mullion: both open stand 150 mm apart
 assert.equal(pairContact(spec(0,900,true),spec(1050,900,false)),null);
 // with a handle of 120 mm on each they meet when both are open
 const knob=[{x:[700,850],y:[30,150],z:[1000,1050]}],other=[{x:[700,850],y:[-150,-30],z:[1000,1050]}];
 // the right hung leaf faces its neighbour with local -y
 const hit=pairContact(spec(0,900,true,true,other),spec(1050,900,false,true,knob))??pairContact(spec(0,900,true,true,knob),spec(1050,900,false,true,other));
 assert.ok(hit?.both);
});
test("leaves on different sides of the frame do not meet; a corner does",()=>{
 assert.equal(pairContact(spec(0,900,true,true),spec(950,900,false,false)),null);
 // a frame in the return wall: both leaves turn into the corner
 const turned=sweepSpec({...item,placement:{x:0,y:100,z:0,orientation:90}},leaf(100,900),false,90,false);
 const hit=pairContact(spec(100,900,false),turned);
 assert.ok(hit&&hit.first[0]+hit.first[1]>0);
});
test("the pairs of a project: only leaves with a known direction, no unplaced neighbours",()=>{
 const row=(key,id,index,s,unknown=false)=>({key,id,index,cell:index,spec:s,unknown});
 const corner=sweepSpec({...item,placement:{x:0,y:100,z:0,orientation:90}},leaf(100,900),false,90,false);
 assert.equal(leafPairs([row("a","k1",0,spec(100,900,false)),row("b","k2",0,corner)]).found.length,1);
 assert.equal(leafPairs([row("k1","k1",0,spec(100,900,false)),row("k2","k2",0,corner)]).tested,0);
 assert.equal(leafPairs([row("a","k1",0,spec(100,900,false)),row("b","k2",0,corner,true)]).skipped,1);
 // with the hinge side known both ways are tried
 const open=leafPairs([row("a","k1",0,spec(100,900,false)),{...row("b","k2",0,corner,true),anySide:true}]);
 assert.equal(open.skipped,0);
 assert.ok(open.found.length===1&&open.found[0].assumed);
});
test("a handle hits what the flat leaf passes",()=>{
 const plane=x=>[new Vector3(x,200,900),new Vector3(x,900,900),new Vector3(x,900,1200)];
 const handle=assumedHandle({w:900,t:30,h:2000},true);
 assert.equal(handle.length,2);
 // a leaf hung left and opened inward stands at x = 0, 30 mm thick each way
 assert.equal(checker(spec(0,900,false))(plane(-50)),null);
 assert.ok(checker(spec(0,900,false,true,handle))(plane(-50))>80);
});
test("fittings of the core land on the leaf, mirrored for a right hung one",()=>{
 const part=leaf(100,800);
 const geometry={cellRects:[{cellIndex:0,hardwareLeaves:[{leaf:null,opensOutward:false,set:{handle:{handleType:"kruk"}},components:[{kind:"handle",mount:"sash",position:[860,1000],tangent:[0,1]},{kind:"keeper",mount:"frame",position:[905,1000],tangent:[0,1]}]}]}]};
 const left=leafBoxes(part,0,geometry,false,false),right=leafBoxes(part,0,geometry,true,false);
 assert.equal(left.length,3);
 assert.ok(left.every(b=>b.x[0]>700&&b.x[1]<800&&b.y[0]>=30),JSON.stringify(left));
 assert.ok(right.every(b=>b.x[1]<100&&b.y[1]<=-30));
 assert.ok(left.every(b=>b.z[0]>900&&b.z[1]<1100));
});
