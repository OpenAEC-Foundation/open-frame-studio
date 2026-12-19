import test from "node:test";
import assert from "node:assert/strict";
import {scanFrames,scanRows,variantsFromScan} from "./scanFrames.js";

function sample(){
 const width=640,height=640,data=new Uint8ClampedArray(width*height*4).fill(255);
 function line(x,y,a,b,dash=false){
  const n=Math.max(Math.abs(x-a),Math.abs(y-b));
  for(let i=0;i<=n;i++){
   if(dash&&i%13>=8)continue;
   const o=4*(Math.round(x+i*(a-x)/n)+width*Math.round(y+i*(b-y)/n));
   data.fill(30,o,o+3)
  }
 }
 line(20,20,620,20);line(20,620,620,620);
 line(20,20,20,620);line(620,20,620,620);
 return {width,height,data,line}
}
function selected(img){
 const boxes=scanFrames(img,4,165,true);
 assert.equal(boxes.length,1);
 const [row]=scanRows(boxes,4,{frame:{outerWidth:1200,frameWidth:67},placement:{x:0,y:0,z:0,orientation:0}},[]);
 row.selected=true;
 return row
}
test("Fanlight spans two lights, paired lines become one mullion and one transom",()=>{
 const img=sample();
 for(const x of [312,328])img.line(x,212,x,620);
 for(const y of [196,212])img.line(20,y,620,y);
 img.line(70,278,270,416);img.line(270,416,70,554);
 img.line(570,278,370,416,true);img.line(370,416,570,554,true);
 const row=selected(img);
 assert.deepEqual(row.analysis.bars.map(b=>b.pos),[736,1200]);
 assert.deepEqual(row.analysis.cells.map(c=>[c.kind,c.hinge,c.sense]),[["glas","",""],["draai","links","buiten"],["draai","rechts","binnen"]]);
 row.analysis.bars[1].pos=1150;
 const {scanLayout:l}=variantsFromScan([row])[0];
 assert.equal(l.direction,"column");
 assert.equal(l.children[1].node.direction,"row");
 assert.equal(l.children[1].node.children[0].size,1049.5);
 row.analysis.bars[1].pos=100;
 assert.throws(()=>variantsFromScan([row]));
 row.useScan=false;
 assert.equal(variantsFromScan([row])[0].scanLayout,undefined)
});
test("Top hung and incomplete symbol",()=>{
 const img=sample();
 img.line(110,110,320,530);
 assert.equal(selected(img).analysis.cells[0].kind,"glas");
 img.line(530,110,320,530);
 const c=selected(img).analysis.cells[0];
 assert.equal(c.kind,"uitzet");
 assert.equal(c.sense,"buiten")
});

test("A central annotation requires an explicit filling before import",()=>{
 const img=sample();
 img.line(305,300,335,300);img.line(335,300,320,323);
 img.line(320,335,320,338);
 const row=selected(img);
 assert.equal(row.analysis.cells[0].kind,"");
 assert.throws(()=>variantsFromScan([row]),/vak 1/);
 row.analysis.cells[0].kind="deur";
 assert.throws(()=>variantsFromScan([row]),/scharnierkant/);
 Object.assign(row.analysis.cells[0],{hinge:"rechts",sense:"binnen"});
 assert.equal(variantsFromScan([row])[0].scanLayout.vulling.type,"deur")
});
test("Door-sized bottom opening retains the measured hand",()=>{
 const img=sample();
 img.line(320,20,320,620);
 img.line(65,110,275,320);img.line(275,320,65,530);
 const c=selected(img).analysis.cells[0];
 assert.deepEqual([c.kind,c.hinge,c.sense],["deur","links","buiten"])
});
