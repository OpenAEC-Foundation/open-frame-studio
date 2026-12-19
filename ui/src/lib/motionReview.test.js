import test from "node:test";
import assert from "node:assert/strict";
import {unzipSync,strFromU8} from "fflate";
import {motionJobs,attachResults,reviewRows,applyMotion} from "./motionReview.js";
import {splitInstances} from "./projectOps.js";
import {validateRelease} from "./orderControl.js";
import {issueArchive} from "./issueArchive.js";
import {openingDraft,mirror} from "./designRun.js";
import {geometryKey} from "./openingFit.js";
import {leafData} from "./leafData.js";
const pos={x:200,y:300,z:0,orientation:0};
const k={id:"test",mark:"D",placement:pos,frame:{outerWidth:1000,outerHeight:2400,frameWidth:50,frameDepth:114,shape:{shapeType:"rectangular"}},grid:{columns:[{size:900}],rows:[{size:2300}]},cells:[{panelType:"door",openingDirection:null}],studio:{cells:{0:{hinge:"right"}},ifcInstances:["a","b"].map(guid=>({guid,placement:pos}))}};
const cache={hashtest:"V1",test:[{role:"DoorLeaf",offset:10,depth:54,path:[[50,50],[950,50],[950,2350],[50,2350]]}]};
const items=splitInstances([k]);
const jobs=motionJobs(items,[k],cache);
const result=(hits=[],other=[])=>({matched:true,tested:2,trials:[{inward:false,hits},{inward:true,hits:other}]});
const report={rows:attachResults(jobs,[result(),result([{angle:33}])])};
test("Een botsing bij één positie voorkomt wijziging van de hele serie",()=>{
 const rows=reviewRows(jobs,report);
 assert.equal(rows[0].unknown,true);
 assert.throws(()=>applyMotion(k,rows[0],rows,false),/alle posities/);
 const a=applyMotion(k,rows[0],rows,true);
 assert.equal(a.cells[0].openingDirection,"inward");assert.equal(a.studio.cells[0].hinge,"right");
 assert.equal(k.cells[0].openingDirection,null)
});
test("Ontbrekende bron, andere plaatsing, oude versie en onvolledig rapport blijven herkenbaar",()=>{
 assert.throws(()=>attachResults(jobs,[result()]));
 const r={rows:attachResults(jobs,[{matched:false},result()])};
 assert.match(reviewRows(jobs,r)[0].issue,/Bronpositie/);
 assert.match(reviewRows(jobs,{...report,digest:"A"},"B")[0].issue,/IFC-bron gewijzigd/);
 assert.equal(reviewRows([{...jobs[0],geometry:"oud"}],report)[0].issue,"Opnieuw testen");
 assert.equal(reviewRows([{...jobs[0],hash:"V2"}],report)[0].issue,"Opnieuw testen");
 assert.equal(reviewRows(jobs,{rows:[{...jobs[0],trials:[]} ]})[0].issue,"Onvolledige proef")
});
test("Bekende richting met contact blokkeert de vrijgave",()=>{
 const a=structuredClone(k);a.cells[0].openingDirection="outward";
 const issues=validateRelease(a,cache,{failures:[]},{units:{},motionReport:report});
 assert.ok(issues.some(s=>s.includes("33°")))
});
test("Vrije indeling met onbekende scharnierkant krijgt twee onafhankelijke proeven",()=>{
 const a=structuredClone(k);a.studio.cells={};a.cells=[{panelType:"fixed_glass"}];
 const leaf=(id,type)=>({size:450,node:{kind:"leaf",id,vulling:{type}}});
 a.layout={kind:"split",direction:"row",children:[leaf("a","glas"),leaf("b","deur")]};
 const work=motionJobs(items,[a],cache);
 assert.equal(work.length,4);assert.deepEqual(work.map(r=>r.spec.right),[false,true,false,true]);
 const rows=reviewRows(work,{rows:attachResults(work,work.map(()=>result()))});
 const b=applyMotion(a,rows[0],rows,true);
 assert.equal(leafData(b)[1].openingDirection,"inward");
 assert.equal(leafData(mirror(b))[0].hinge,"right");
 assert.equal(leafData(mirror(mirror(b)))[1].hinge,"left")
});
test("Gedeelde sparing accepteert alleen vier identieke voegen op alle lagen",()=>{
 const gaps=[20,15,12,5];
 const cfg={threshold:5,fits:Object.fromEntries(items.map(i=>[i.key,{geometry:geometryKey(i),shared:true,gaps,options:[{gaps},{gaps:[...gaps]}]}]))};
 assert.equal(openingDraft(k,items,cfg).frame.outerWidth,1025);
 cfg.fits.b.options[1].gaps[3]++;
 assert.throws(()=>openingDraft(k,items,cfg),/wand/)
});
test("BCF selecteert de bron en unieke geldige obstakels",()=>{
 const key="1"+"A".repeat(21),hit="2"+"B".repeat(21);
 const files=unzipSync(issueArchive({...items[0],key},"Vak 1","Controle",[hit,hit,"invalid"]));
 const xml=strFromU8(Object.values(files).find((_,i)=>Object.keys(files)[i].endsWith(".bcfv")));
 assert.equal(xml.match(/IfcGuid=/g).length,2);assert.ok(xml.includes(key)&&xml.includes(hit))
})
