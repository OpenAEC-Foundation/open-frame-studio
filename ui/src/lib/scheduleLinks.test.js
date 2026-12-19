import test from "node:test";
import assert from "node:assert/strict";
import {reconcile,linkCurrent,recoverChoices} from "./scheduleLinks.js";
import {racks,rackIssues} from "./projectOps.js";
const k={id:"f",mark:"A",frame:{outerWidth:900,outerHeight:2400},studio:{ifcInstances:[{guid:"one"},{guid:"two"}]}};
const rows=["A","A-bis"].map((mark,idx)=>({idx,mark,qty:1,width:900,height:2400,page:idx+1,source:"PDF",view:"Buiten"}));
const choices={0:["one"],1:["two"]};
const check=(sel,data=rows)=>reconcile(data,[k],sel,"x.pdf");

test("Partial coverage and duplicate choices never create an assignment",()=>{
 assert.deepEqual(check({}).links,{});
 assert.deepEqual(check({0:["one"]}).links,{});
 const both=check({0:["one"],1:["one"]});
 assert.ok(both.results.every(r=>r.issues.includes("Positie dubbel gekozen")));
 assert.deepEqual(both.links,{});
 assert.deepEqual(check({0:["one"],1:["missing"]}).links,{})
});
test("Split assignment keeps provenance and verifies all references after reload",()=>{
 const {links}=check(choices);
 assert.equal(links.f.sources[1].mark,"A-bis");
 assert.ok(linkCurrent(links.f,k));
 assert.deepEqual(recoverChoices(rows,links,"x.pdf"),choices);
 assert.deepEqual(recoverChoices(rows,links,"y.pdf"),{});
 const changed=structuredClone(k);changed.studio.ifcInstances.reverse();
 assert.ok(linkCurrent(links.f,changed));
 changed.studio.ifcInstances[1].guid="other";
 assert.equal(linkCurrent(links.f,changed),false);
 links.f.sources[1].height+=3;
 assert.equal(linkCurrent(links.f,k),false)
});
test("Manual assignment cannot bypass dimensions, view, quantity or OCR",()=>{
 for(const patch of [{width:903},{view:"Binnen"},{qty:2},{source:"OCR"}]){
  assert.deepEqual(check(choices,[rows[0],{...rows[1],...patch}]).links,{})
 }
});
test("Automatic and legacy links remain valid for a single complete rule",()=>{
 const {links}=check({},[{...rows[0],qty:2}]);
 assert.ok(linkCurrent(links.f,k));
 delete links.f.sources;
 assert.ok(linkCurrent(links.f,k))
});
test("Transport shows simultaneous height, mass and depth exceptions",()=>{
 const limits={width:3500,height:2600,depth:1000,kg:1500,spacing:10};
 const item={width:900,height:5394,depth:1100};
 assert.deepEqual(rackIssues(item,limits),["Hoogte 5394 mm · 2794 mm boven grens","Diepte 1100 mm · 100 mm boven grens","Massa ontbreekt"]);
 assert.equal(racks([item],limits).hold.length,1);
 assert.equal(racks([{...item,height:2600,depth:1000,mass:1500}],limits).result.length,1);
 assert.equal(racks([{...item,height:NaN,depth:1000,mass:1500}],limits).hold.length,1)
})