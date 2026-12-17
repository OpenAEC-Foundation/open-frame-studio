import test from "node:test";
import assert from "node:assert/strict";
import * as T from "three";
import {sliceModel} from "./detailBook.js";
import {checkSeat} from "./woodGlazing.js";
test("sneden in lokale mm, ook gespiegeld en schuin",()=>{
 const group=new T.Group(),box=new T.Mesh(new T.BoxGeometry(100,200,30));
 group.scale.x=-1;box.position.set(50,-100,0);group.add(box);
 assert.equal(sliceModel(T,group,"y",50).w,100);
 assert.equal(sliceModel(T,group,"x",50).h,200);
 assert.equal(sliceModel(T,group,"x",50,90,100).h,100);
 assert.equal(sliceModel(T,group,"z",0).h,200);
 box.visible=false;assert.throws(()=>sliceModel(T,group,"y",50));
});
test("KVT 12.2 · oplegging begrensd door band, achterhout per hoogte",()=>{
 const base={depth:58,pocket:45,glass:24,seal:4,bead:15,height:17,clearance:5};
 assert.ok(checkSeat(base).ok);
 assert.equal(checkSeat({...base,outside:true}).ok,false);
 assert.equal(checkSeat({...base,height:20}).ok,false);
 assert.ok(checkSeat({...base,height:20,depth:60}).ok);
});