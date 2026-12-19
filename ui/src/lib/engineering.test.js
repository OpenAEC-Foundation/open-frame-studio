import test from "node:test";
import assert from "node:assert/strict";
import {Vector3} from "three";
import {strFromU8,unzipSync} from "fflate";
import {issueArchive} from "./issueArchive.js";
import {sweepSpec,checker} from "./sweep3d.js";
import {rebasePlacements,attachWall,wallProposal,drawingPages} from "./engineering.js";
import {arrangement,positions,schedule,projectWarnings,budget,validateRelease,ironmongery} from "./orderControl.js";

const placement={x:100,y:100,z:0,orientation:0};
const i={key:"0OFzUQDnL5dQNXXRA1vSNe",width:800,height:2100,placement,mark:"A",id:"a"};
const k={id:i.id,mark:i.mark,frame:{outerWidth:i.width,outerHeight:i.height,frameWidth:67,frameDepth:114,colorOutside:"RAL6009",aansluiting:{wall:{}}},cells:[{panelType:"door"}],placement:{...placement},studio:{ifcInstances:[{guid:i.key,placement:{...placement,x:112},origin:{...placement}}]}};
const p={path:[[0,0],[800,0],[800,2100],[0,2100]],hole:[],offset:0,depth:40,role:"DoorLeaf"};
test("IFC rebase keeps engineering and local offset, avoids double application",()=>{
 const a={guid:i.key,width:800,height:2100,m:{signature:"X"},placement},b={...a,placement:{...placement,x:200}};
 const [result]=rebasePlacements([k],[a],[b]);
 assert.equal(result.studio.ifcInstances[0].placement.x,212);
 assert.equal(result.frame.colorOutside,"RAL6009");assert.equal(k.placement.x,100);
 assert.deepEqual(rebasePlacements([result],[a],[b]),[]);
 assert.deepEqual(rebasePlacements([k],[a],[{...b,width:999}]),[]);
 assert.deepEqual(rebasePlacements([k],[a],[{...b,m:{signature:"Y"}}]),[]);
});
test("Wall proposal respects layer boundaries, overlap and unknown materials",()=>{
 const options=[{wall:1,start:-184,end:-84,depth:100,gaps:[0,0,0,0]},{wall:2,start:-44,end:101,depth:145,gaps:[0,0,16,46],wallName:"isolatie"},{wall:3,start:101,end:201,depth:100,gaps:[0,0,14,20]}];
 const a=wallProposal({options});
 assert.equal(a.wall.cavityMm,185);assert.equal(a.wall.neggeMm,184);
 assert.equal(attachWall(k,a).studio.details[3].gaps.innerLeaf,20);
 options[1].wallName="";assert.equal(wallProposal({options}),null);
 a.sides[1].innerLeaf=-2;assert.throws(()=>attachWall(k,a));
});
test("3D collision is directional and respects height, rotation and hinge",()=>{
 const run=(inward,right=false,rot=0)=>checker(sweepSpec({...i,placement:{...placement,orientation:rot}},p,right,90,inward));
 const triangle=(x,y,z)=>[new Vector3(x,y,z),new Vector3(x+5,y,z),new Vector3(x,y,z+1)];
 assert.ok(run(false)(triangle(200,-150,500))>0);
 assert.equal(run(false)(triangle(200,-150,2150)),null);
 assert.equal(run(true)(triangle(200,-150,200)),null);
 assert.ok(run(false,true)(triangle(800,-150,200))>0);
 assert.ok(run(false,false,90)(triangle(300,300,200))>0);
});
test("Project schedule, costs, stock and engineering hold",()=>{
 const plan={jobs:[{kozijnMark:"A",phases:[{name:"Zaag",estimatedHours:4},{name:"Frees",estimatedHours:4}]}]};
 const phases=schedule(plan,[k],{},2);assert.equal(phases[1].end,3);
 const rows=[{id:"a",actual:50,hours:3}];
 const cfg={rates:[{role:"DoorLeaf",unit:"st",price:50}],labour:20,machine:10,margin:10,waste:10};
 const cost=budget(k,[p],rows,phases,cfg);
 assert.equal(cost.actual,110);assert.equal(cost.cost,295);assert.equal(cost.sale,324.5);
 assert.equal(budget(k,[p],rows,phases,{}).cost,null);
 assert.equal(ironmongery([{k,production:{hardwareList:[]}}])[0].pending,true);
 const missing=validateRelease(k,{hasha:"x"},{failures:[]},{units:{}});
 assert.ok(missing.some(m=>m.includes("draairichting")));
 assert.ok(missing.some(m=>m.includes("kwaliteitscontrole")));
 assert.ok(projectWarnings([k,k]).length);
});
test("Assembly, deduplication and position numbering",()=>{
 const b={...k,mark:"B",id:"b"};
 assert.deepEqual(arrangement([k,b,k],90,10)[2],{id:"a",x:810,y:810,angle:180});
 assert.equal(drawingPages([k,b],{a:[p],b:[p]},true).length,2);
 assert.equal(positions([i],{},"K")[0].code,"K-0-001")
});
test("BCF includes the selected assembly and orthogonal camera",()=>{
 const files=unzipSync(issueArchive(i,"Stijl","<issue>"));
 const read=name=>strFromU8(files[Object.keys(files).find(key=>key.endsWith(name))]);
 assert.ok(read("markup.bcf").includes("&lt;issue&gt;"));
 assert.ok(read("viewpoint.bcfv").includes(i.key));
 assert.ok(read("viewpoint.bcfv").includes("OrthogonalCamera"))
});

test("Kiepvleugel kantelt bovenaan naar binnen en blijft op het onderdraaipunt",()=>{
 const check=checker(sweepSpec(i,p,false,30,true,true));
 const face=z=>[new Vector3(500,620,z),new Vector3(505,620,z),new Vector3(500,620,z+6)];
 assert.ok(check(face(1700))>0);assert.equal(check(face(100)),null);
});
test("Missing hardware prevents internal approval even after a visual check",()=>{
 const unit={checks:[{review:true,design:"x"}]};
 const cfg={units:{[i.key]:unit},company:{references:{}}};
 const issues={failures:[],hardware:ironmongery([{k,production:{hardwareList:[]}}])};
 assert.ok(validateRelease(k,{hasha:"x"},issues,cfg).some(s=>s.includes("beslag")));
});
