import test from "node:test";
import assert from "node:assert/strict";
import {indexPage,compareSchedule} from "./bookIndex.js";
import {editScan,readShape} from "./scanEdit.js";
import {rebasePlacements} from "./engineering.js";
import {lockPlan,assemblyParts,profileChecks,sillAdvice,planWork} from "./orderEngineering.js";
import {ledger,keepRests,priceUpdate,compareOrder,advance,verified,tasks,stats,toolCheck} from "./orderFlow.js";
import {approvalKey} from "./orderControl.js";
const k={id:"a",mark:"X",frame:{frameWidth:67,frameDepth:114,outerWidth:1200,outerHeight:2400,shape:{shapeType:"rectangular"},material:{wood:"meranti"}},cells:[{panelType:"door",openingDirection:"outward"}]};
test("Table, scale, view, quantity and ambiguous links",()=>{
 const tokens=["Binnenaanzicht 1:50","Merk Breedte Hoogte Aantal","X 1200 2400 2"].map((text,j)=>({x:0,y:j*12,text}));
 const p=indexPage(tokens,4);
 assert.equal(p.rows.length,1);assert.equal(p.rows[0].scale,50);
 assert.equal(p.rows[0].view,"Binnen");assert.equal(p.rows[0].qty,2);
 assert.ok(compareSchedule(p.rows[0],[k]).issues.includes("Aantal verschilt"));
 assert.equal(compareSchedule({...p.rows[0],mark:"A"},[k,k]).score,0)
});
test("Edit and remove partial divider without disturbing the upper light",()=>{
 const row={x:0,y:0,w:240,h:360,width:1200,height:1800,face:67,analysis:{root:{cell:0},bars:[],cells:[{kind:"glas"}]}};
 row.analysis=editScan(row,{split:0,vertical:false});
 row.analysis=editScan(row,{split:1,vertical:true});
 assert.equal(row.analysis.cells.length,3);
 row.analysis=editScan(row,{move:1,pos:450});
 assert.equal(row.analysis.cells[1].w,90);
 assert.throws(()=>editScan(row,{move:1,pos:-5}));
 assert.throws(()=>editScan(row,{remove:0}));
 row.analysis=editScan(row,{remove:1});
 assert.equal(row.analysis.cells.length,2)
});
test("Circle, circular arch, sloping special shape, rectangular crop",()=>{
 function draw(fn,bottom=()=>0){
  const mask=new Uint8Array(401**2);
  for(let x=0;x<=400;x++){
   mask[x+401*Math.round(fn(x/400)*400)]=1;
   mask[x+401*(400-Math.round(bottom(x/400)*400))]=1
  }
  return readShape(mask,401,401,3)
 }
 const circle=t=>.5-Math.sqrt(t*(1-t));
 assert.equal(draw(circle,circle).shapeType,"round");
 assert.equal(draw(t=>.725-Math.sqrt(.725**2-(t-.5)**2)).shapeType,"arched");
 assert.equal(draw(t=>.3*t).shapeType,"polygon");
 assert.equal(draw(()=>0),null)
});
test("Rotation preserves local offsets, source reference and engineering",()=>{
 const placement={x:0,y:0,z:0,orientation:0};
 const src={guid:"p",placement,m:{signature:"x"}};
 const position={...placement,x:20};
 const [draft]=rebasePlacements([{...k,placement:position,studio:{ifcInstances:[{guid:"p",origin:placement,placement:position}]}}],[src],[{...src,placement:{...placement,orientation:90}}]);
 assert.equal(draft.placement.y,20);assert.equal(draft.placement.orientation,90);
 assert.deepEqual(draft.cells,k.cells)
});
test("Profile checks, sill handing, work operations and generated coupling footprint",()=>{
 assert.equal(sillAdvice(k).id,"464405");
 assert.equal(sillAdvice({...k,interior:true}),null);
 assert.ok(planWork(k)[0].steps.includes("Sluitkom"));
 assert.ok(profileChecks(k,null).length);
 const {joins,entries}=assemblyParts([k,k],90,5,67);
 assert.equal(joins[0].length,2400);assert.equal(entries[1].angle,90);
 assert.ok(entries[1].x>1200&&entries[1].y>0)
});
test("Release tied to current scan, position, repairs and design",()=>{
 const frame={...k,studio:{scanReview:true,cells:{0:{hinge:"right"}}}};
 const audit={failures:[]},cache={hasha:"v1"},cfg={units:{a:{checks:[{review:true,design:"v1"}]}}};
 const sign=()=>cfg.release={a:[{reviewKey:approvalKey(frame,cache,cfg),mark:"X"}]};
 const ok=()=>verified(frame,audit,cache,cfg,[frame]);
 sign();assert.ok(!ok());
 cfg.scanChecks={a:{hash:"v1"}};sign();assert.ok(ok());
 cfg.punch=[{id:"a"}];assert.ok(!ok());cfg.punch[0].closed=true;assert.ok(!ok());
 sign();assert.ok(ok());cache.hasha="v2";assert.ok(!ok())
});
test("Stock receipts and remnant reconciliation are bounded",()=>{
 const c={remnants:[{length:800,article:"a"}]};
 ledger(c,"a",3,"T","100");assert.throws(()=>ledger(c,"a",-4,"T","102"));
 assert.equal(c.available.a,3);
 const plan={bars:[{...c.remnants[0],reused:true,remaining:325}],hold:[]};
 keepRests(c,plan,300,"1");assert.equal(c.remnants[0].length,325);
 assert.throws(()=>keepRests(c,plan,300,"1"));
 const r={role:"A",supplier:"B",article:"C",unit:"st",price:10};
 assert.equal(priceUpdate([r],[{...r,price:11}]).changes[0].from,10);
 assert.throws(()=>priceUpdate([r],[{...r,unit:"m"}]))
});
test("Tool and cut comparison detect missing, altered and duplicate pieces, never release",()=>{
 const p={pieceId:"P1",quantity:2,grossLengthMm:900,material:"hout",profileName:"M",miterLeftDeg:90,miterRightDeg:90};
 const prod={cutList:[p],hardwareList:[],panelList:[],glassList:[],glaslatList:[],gasketList:[]},rows=[{k,production:prod}];
 const t={machine:"M",code:"D",revision:"1",operation:"drill",diameter:6,depth:60};
 toolCheck(t);assert.throws(()=>toolCheck({...t,depth:0}));
 const part={...p,mark:"X",operations:[{...t,tool:t.code,x:100}]};
 const run=pieces=>compareOrder({machine:"M",order:"A",pieces},rows,[t]);
 assert.deepEqual(run([part]).issues,[]);assert.ok(!run([part]).productionReleased);
 assert.ok(run([part,part]).issues.length);
 assert.ok(run([{...part,grossLengthMm:100}]).issues.length);
 assert.ok(run([{...part,operations:[{...t,tool:"D",x:901}]}]).issues.length);
 const cfg={},list=tasks([{key:"a",id:"a",mark:"X"}],rows,{hasha:"1"},cfg);
 assert.equal(new Set(list.map(t=>t.code)).size,2);
 assert.throws(()=>advance(cfg,list[0],"test",false));advance(cfg,list[0],"test",true);
 assert.throws(()=>advance(cfg,list[0],"test",true));
 assert.equal(stats([{total:100}],[{actual:115}],list,cfg).variance,15)
})
test("Paired lock cases and keeps use explicit template dimensions and reject overlaps",()=>{
 const a={...k,studio:{cells:{0:{hinge:"right"}}},cells:[{...k.cells[0],hardwareSet:{locking:{lockType:"multi_point",lockingPoints:3}}}]};
 const g={cellRects:[{cellIndex:0,rect:{height:2300}}]};
 const cut={offset:0,width:20,length:100,depth:30};
 const template={article:"fixture",revision:"r",hinge:"right",direction:"outward",referenceHeight:2300,points:[300,1000,1900].map(z=>({z,slot:cut,kom:{...cut,offset:2}}))};
 assert.equal(lockPlan(a,g,0,template).operations[3].z,1002);
 assert.throws(()=>lockPlan(a,g,0));
 template.points[1].z=302;
 assert.throws(()=>lockPlan(a,g,0,template),/overlap/);
})
