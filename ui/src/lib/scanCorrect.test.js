import test from "node:test";
import assert from "node:assert/strict";
import {rectify,cleanMask} from "./scanCorrect.js";
import {scanFrames} from "./scanFrames.js";

test("Restore a trapezoidal scan with speckle and a partial centre line",()=>{
 const w=540,h=500,data=new Uint8ClampedArray(w*h*4).fill(255);
 function ink(x,y){const i=(w*y+x)*4;data.fill(20,i,i+3)}
 let seed=5;
 for(let i=0;i<1300;i++){
  seed=(seed*16807)%2147483647;
  ink(seed%w,Math.floor(seed/w)%h)
 }
 // Symmetric trapezoid, horizontal midpoint at y=200 (projective division).
 for(let y=50;y<450;y++)for(let x=268;x<=272;x++)if(y%60!==0)ink(x,y);
 for(let y=198;y<=202;y++)for(let x=119;x<=421;x++)ink(x,y);
 const points=[[150,50],[390,50],[470,450],[70,450]];
 const input={width:w,height:h,data};
 const {image,scale}=rectify(input,{points,width:1600,height:2000});
 const [box]=scanFrames(image,scale,165,true,true,true);
 assert.equal(box.analysis.cells.length,4);
 assert.deepEqual(box.analysis.bars.map(b=>Math.round(b.pos/10)),[100,80,80]);
 assert.throws(()=>rectify(input,{points:points.reverse(),width:1600,height:2000}));
 assert.throws(()=>rectify(input,{points,width:0,height:1500}))
});
test("Isolated noise is removed without erasing fine diagonal strokes",()=>{
 const mask=new Uint8Array(100);
 for(const i of [11,33,44,55,72,74])mask[i]=1;
 cleanMask(mask,10);
 assert.equal(mask[11],0);
 assert.equal(mask[44],1);
 assert.equal(mask[73],1)
})
