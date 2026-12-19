import test from "node:test";
import assert from "node:assert/strict";
import {anchors,nest,chain,volume,rebate,mirror,openingDraft,resize} from "./designRun.js";
import {geometryKey} from "./openingFit.js";
import {cadRooms} from "./profileCad.js";
import {study,crewSchedule,coupling,panels} from "./workStudy.js";
import {lockPlan} from "./orderEngineering.js";
import {compareOrder} from "./orderFlow.js";
import {bill} from "./contourDesk.js";
const pos={x:1000,y:500,z:100,orientation:90};
const k={id:"a",mark:"A",placement:pos,studio:{ifcInstances:["a1","a2"].map(guid=>({guid,placement:pos})),cells:{0:{hinge:"left"}}},
 frame:{frameWidth:50,frameDepth:114,outerWidth:1200,outerHeight:1500,shape:{shapeType:"rectangular"},material:{wood:"pine"},cornerJoints:[{jointType:"contramal",throughMember:"stijl"}]},
 grid:{columns:[{size:400,dividerProfile:"p"},{size:650}],rows:[{size:1400}]},cells:[{panelType:"door",openingDirection:"outward"},{panelType:"fixed_glass"}]};
test("Maatketen verdeelt het afrondingsverschil zonder maatverlies",()=>{
 assert.deepEqual(chain([{size:200},{size:300},{size:200}],31,"edges").map(a=>a.size),[216,300,215]);
 assert.deepEqual(resize(k,1201,1500,"equal").grid.columns.map(c=>c.size),[526,525]);
 assert.throws(()=>resize(k,50,1500,"equal"));
});
test("Spiegelen houdt tussenprofiel op de naad en verplaatst scharnierkant",()=>{
 const a=mirror(k);
 assert.equal(a.grid.columns[0].dividerProfile,"p");
 assert.equal(a.grid.columns[0].size,650);assert.equal(a.studio.cells[1].hinge,"right");
 assert.equal(a.cells[1].openingDirection,"outward");assert.equal(mirror(a).studio.cells[0].hinge,"left");
 assert.throws(()=>mirror({...k,cells:[{hardwareSet:{autoSelected:false}},{}]}))
});
test("Sparing gebruikt lokale assen en stopt bij afwijkend, dubbelzinnig of verouderd exemplaar",()=>{
 const items=["a1","a2"].map(key=>({id:"a",key,width:1200,height:1500,depth:114,placement:pos}));
 const cfg={threshold:10,fits:Object.fromEntries(items.map(i=>[i.key,{geometry:geometryKey(i),gaps:[20,30,40,15]}]))};
 const a=openingDraft(k,items,cfg);
 assert.equal(a.frame.outerWidth,1230);assert.equal(a.frame.outerHeight,1535);
 assert.equal(a.placement.y,490);assert.equal(a.studio.ifcInstances[1].placement.z,95);assert.equal(k.placement.y,500);
 cfg.fits.a2.gaps[1]++;assert.throws(()=>openingDraft(k,items,cfg),/splits/);
 cfg.fits.a2.shared=true;assert.throws(()=>openingDraft(k,items,cfg),/wand/);
 cfg.fits.a2.geometry="oud";assert.throws(()=>openingDraft(k,items,cfg),/opnieuw/)
});
test("Gesloten kamers blijven binnen de buitenlijn, enkele sponning herkend",()=>{
 const poly=pts=>({kind:"POLYGON",pts});
 const rows=[poly([[0,0],[10,0],[10,10],[0,10]]),poly([[2,2],[5,2],[5,4],[2,4]]),poly([[0,1],[9,1],[9,9],[0,9]])];
 assert.equal(cadRooms(rows,0,1).length,1);
 assert.deepEqual(rebate({width:67,depth:114,crossSection:[[0,0],[67,0],[67,63],[50,63],[50,114],[0,114]]}),{position:"binnen",width:51,depth:17,sponningType:"binnensponning"});
 assert.deepEqual(rebate({width:67,depth:114,crossSection:[[0,0],[50,0],[50,51],[67,51],[67,114],[0,114]]}),{position:"buiten",width:51,depth:17,sponningType:"buitensponning"});
 assert.equal(rebate({crossSection:rows[0].pts}),null)
});
test("Ankers inclusief eindpunten en glasblokken met grenscontrole",()=>{
 assert.deepEqual(anchors(1200,100,400),[100,433.333,766.667,1100]);assert.throws(()=>anchors(100,50,400));
 const glass={role:"Glazing",path:[[0,0],[300,0],[300,400],[0,400]],offset:12,depth:24};
 const model=study(k,[glass],3,10,30,5,80,80,[]);
 assert.equal(model.out.filter(p=>p.role==="Seal").length,8);
 assert.equal(model.out.filter(p=>p.pin).length,2);assert.equal(model.issues.length,1)
});
test("Plaatplan scheidt soorten en eerbiedigt zaagsnede en aantallen",()=>{
 const p=panels([{k,production:{panelList:[{pieceId:"p",widthMm:50,heightMm:60,panelType:"A",quantity:1}]}}]);
 assert.equal(p.length,2);assert.equal(nest(p,100,100,1).length,2);
 assert.equal(nest(p,101,100,1).length,1);
 assert.equal(nest([...p,{...p[0],type:"B"}],200,200,0).length,2);
 assert.throws(()=>nest(p,20,20,0));
 assert.equal(coupling([k,{...k,id:"b"}],[{ids:["a","b"],turn:90,gap:5,postWidth:67}]).length,1)
});
test("Volume, kortingsregel en gedeelde medewerker",()=>{
 const v=volume([{profileName:"50 × 100",quantity:2,grossLengthMm:1000,netLengthMm:900}]);
 assert.equal(v.gross,.01);assert.equal(v.unknown,0);
 assert.equal(bill([{role:"x",path:[[0,0],[1,1]],hole:[],depth:1}],[{role:"x",unit:"st",price:50,discountPct:15}],2)[0].total,85);
 const plan=crewSchedule([{id:"a",machine:"X",start:0,end:1},{id:"b",machine:"Y",start:0,end:.5}],{X:"E",Y:"E"});
 assert.equal(plan[1].start,1)
});
test("Ordermal stopt bij overlappende boringen",()=>{
 const a={...k,cells:[{...k.cells[0],hardwareSet:{locking:{lockType:"multi_point",lockingPoints:3}}}]};
 const cut={length:60,width:12,depth:30,offset:0};
 const t={article:"A",revision:"V1",hinge:"left",direction:"outward",referenceHeight:1400,points:[100,600,1200].map(z=>({z,slot:cut,kom:cut})),drills:[{part:"slot",z:230,y:14,diameter:6,depth:30}]};
 const g={cellRects:[{cellIndex:0,rect:{height:1400}}]};
 assert.equal(lockPlan(a,g,0,t).drills[0].side,"rechts");t.drills.push({...t.drills[0],z:234});assert.throws(()=>lockPlan(a,g,0,t),/Overlappende/)
});
test("Houder over de klem geeft een conflict, geen automatische vrijgave",()=>{
 const part={pieceId:"x",material:"hout",quantity:1,grossLengthMm:800,profileName:"A",miterLeftDeg:90,miterRightDeg:90};
 const order={order:"1",machine:"M",pieces:[{...part,quantity:2,mark:"A",clamps:[{from:300,to:350}],operations:[{tool:"T",operation:"F",x:100,endX:290,holderDiameter:30,diameter:8,depth:5,revision:"1"}]}]};
 const r=compareOrder(order,[{k,production:{cutList:[part]}}],[{machine:"M",code:"T",revision:"1",diameter:8,depth:12,operation:"F"}]);
 assert.equal(r.productionReleased,false);assert.equal(r.issues.length,1);assert.match(r.issues[0],/klem/)
})
