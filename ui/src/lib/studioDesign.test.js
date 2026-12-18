import test from "node:test";
import assert from "node:assert/strict";
import {finish} from "./finish.js";
import {ralToHex} from "./ral-colors.js";
import {encodeLabel} from "./barcode.js";
import {aansluitDoorsnede} from "./aansluitDoorsnede.js";
test("Vakkleur gaat voor onderdeel en kozijn, per zijde",()=>{
 const k={frame:{colorOutside:"RAL6009",colorInside:"RAL9010"},studio:{colors:{sash:{inside:"RAL3005"}},cells:{1:{colors:{sash:{outside:"#123456"}}}}}};
 assert.equal(finish(k,"sash",1),"#123456");
 assert.equal(finish(k,"sash",1,"inside"),"RAL3005");
 assert.equal(finish(k,"sash",2),"RAL6009");
 assert.equal(finish(k,"door",1,"inside"),"RAL9010");
 assert.equal(ralToHex("#123456"),"#123456");
 assert.equal(ralToHex("RAL 6009"),ralToHex("RAL6009"));
});
test("Etiketten controleren beschikbare breedte inclusief stille zones",()=>{
 const code=encodeLabel("KOZIJN-001");
 assert.ok(code);assert.equal(encodeLabel("KOZIJN-001",code.width/4-0.1),null);
 assert.ok(encodeLabel("KOZIJN-001",code.width/4));
});
test("Opdek en stomp hebben aparte aanslagen en vloerafstand",()=>{
 const k={frame:{shape:{shapeType:"rectangular"},frameWidth:56,frameDepth:90,material:{wood:"meranti"}},
   interior:true,cells:[{panelType:"door"}],studio:{doorFit:"opdek",base:"open"}};
 const outline=()=>aansluitDoorsnede(k,0).shapes.find(sh=>sh.kind==="frame").points;
 assert.deepEqual(outline()[3],[36.5,64.5]);
 assert.equal(aansluitDoorsnede(k,3).shapes.find(sh=>sh.kind==="doorLeaf").points[0][1],-20);
 k.studio={doorFit:"stomp",base:"dust",threshold:22};
 assert.deepEqual(outline()[3],[39,45]);
 assert.equal(aansluitDoorsnede(k,3).shapes.find(sh=>sh.kind==="doorLeaf").points[0][1],-44);
});