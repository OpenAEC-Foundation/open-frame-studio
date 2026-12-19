import test from "node:test";
import assert from "node:assert/strict";
import {scanFrames,scanRows,variantsFromScan} from "./scanFrames.js";

function page(){
 const width=800,height=500,data=new Uint8ClampedArray(width*height*4).fill(255);
 function rect(x,y,w,h,tone=0,open=false){
  for(let i=0;i<=w;i++)for(let j=0;j<=h;j++){
   if(j===0||j===h||i===0||i===w&&!open){
    const n=4*((y+j)*width+x+i);
    data.fill(tone,n,n+3)
   }
  }
 }
 return {width,height,data,rect}
}
test("Detect two separate frames despite muntins, a border and a nested opening",()=>{
 const img=page();
 img.rect(1,1,797,497);
 img.rect(50,30,200,0); // disconnected dimension line
 img.rect(50,60,200,300);img.rect(58,68,184,284);img.rect(150,60,100,300);
 img.rect(350,60,300,260);
 assert.deepEqual(scanFrames(img,5),[{x:50,y:60,w:200,h:300},{x:350,y:60,w:300,h:260}]);
});
test("Open and transparent strokes are omitted, contrast is adjustable",()=>{
 const img=page();img.rect(30,40,120,240,0,true);img.rect(300,50,250,300,190);
 assert.equal(scanFrames(img,5).length,0);
 assert.equal(scanFrames(img,5,220).length,1);
 for(let i=3;i<img.data.length;i+=4)img.data[i]=0;
 assert.equal(scanFrames(img,5,220).length,0);
 assert.throws(()=>scanFrames(img,0));
});
test("No implicit creation, avoid duplicate names, respect orientation and offsets",()=>{
 const rows=scanRows([{x:0,y:0,w:300,h:200},{x:400,y:20,w:200,h:100}],5,{frame:{outerWidth:1000},placement:{orientation:90,x:10,y:30,z:100}},[{mark:"s01"}]);
 assert.throws(()=>variantsFromScan(rows));
 rows[1].selected=true;
 assert.deepEqual(variantsFromScan(rows),[{mark:"S03",width:1000,height:500,x:10,y:3230,z:500}]);
 rows[1].width=null;assert.throws(()=>variantsFromScan(rows))
});
