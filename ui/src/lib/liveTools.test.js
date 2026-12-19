import test from "node:test";
import assert from "node:assert/strict";
import {liveRequest} from "./liveTools.js";

function context(){
 const placement={x:1000,y:500,z:0,orientation:90};
 const k={id:"a",mark:"K01",name:"Ramen",frame:{outerWidth:1000,outerHeight:1600},
  studio:{ifcSource:"private-path",ifcInstances:[{guid:"one",placement},{guid:"two",placement}]}};
 return {project:{id:"project",kozijnen:[k]},dirty:true,selectedKozijnId:k.id};
}
const rpc=(ctx,method,params)=>liveRequest({path:"/mcp",data:{jsonrpc:"2.0",id:2,method,params}},ctx);
const api=(ctx,name,data={})=>liveRequest({path:"/api/"+name,data},ctx);
test("live API and MCP share the active selection without exposing the source path",async()=>{
 const ctx=context();
 const state=await api(ctx,"frame_stand");
 assert.equal(state.counts.exemplaren,2);
 assert.equal(state.dirty,true);
 const r=await rpc(ctx,"tools/call",{name:"frame_plaatsingen",arguments:{offset:1}});
 assert.equal(JSON.parse(r.result.content[0].text).items[0].guid,"two");
 assert.ok(!JSON.stringify(r).includes("private-path"));
 assert.equal((await api(ctx,"frame_oppervlakte")).inclusiefExemplaren.areaM2,3.2);
 ctx.project.kozijnen[0].frame.outerHeight=2000;
 assert.equal((await api(ctx,"frame_oppervlakte")).inclusiefExemplaren.areaM2,4);
 assert.equal((await api(ctx,"frame_kozijnen")).items[0].aantal,2);
});
test("navigation requires explicit control and valid arguments",async()=>{
 const ctx=context();
 assert.equal((await rpc(ctx,"tools/list")).result.tools.length,6);
 const order=await api(ctx,"frame_orderverloop",{id:"a"});
 assert.equal(order[0].aantal,2);
 assert.equal(order[0].productionReleased,false);
 assert.equal((await api(ctx,"frame_orderverloop",{id:"missing"})).error,"ongeldige_argumenten");
 assert.equal((await api(ctx,"frame_toon",{id:"a"})).error,"onbekende_tool");
 assert.equal((await rpc(ctx,"tools/call",{name:"frame_toon",arguments:{id:"a"}})).error.code,-32602);
 const calls=[];
 ctx.show=(...args)=>calls.push(args);
 assert.equal((await api(ctx,"tools")).tools.length,7);
 assert.ok((await api(ctx,"frame_toon",{id:"a",view:"export"})).error);
 assert.ok((await api(ctx,"frame_toon",{id:"b"})).error);
 assert.ok((await api(ctx,"frame_plaatsingen",{filePath:"x"})).error);
 await rpc(ctx,"tools/call",{name:"frame_toon",arguments:{id:"a",view:"3d"}});
 assert.deepEqual(calls,[["a","3d"]]);
});

test("free layouts describe leaves rather than the underlying default grid",async()=>{
 const ctx=context();
 ctx.project.kozijnen[0].layout={kind:"split",children:["glas","deur"].map(type=>({node:{kind:"leaf",vulling:{type}}}))};
 const detail=await api(ctx,"frame_kozijn");
 assert.equal(detail.cells.total,2);
 assert.equal(detail.cells.byPanelType.deur,1);
 assert.equal((await api(ctx,"frame_kozijnen")).items[0].cellCount,2);
});

test("write and IFC permissions are independent for HTTP and MCP",async()=>{
 const ctx=context(), actions=[];
 const submit=(name,args)=>{actions.push(name);return {ok:true}};
 for(const name of ["frame_aanmaken","frame_wijzigen","frame_export_ifc"]){
   assert.equal((await api(ctx,name)).error,"onbekende_tool");
   assert.equal((await rpc(ctx,"tools/call",{name})).error.code,-32602);
 }
 ctx.write=submit;
 assert.equal((await api(ctx,"frame_export_ifc")).error,"onbekende_tool");
 await rpc(ctx,"tools/call",{name:"frame_aanmaken",arguments:{mark:"K02",widthMm:1000,heightMm:1500}});
 await api(ctx,"frame_wijzigen",{id:"a",widthMm:1150});
 ctx.write=null;
 ctx.exportIfc=submit;
 assert.equal((await api(ctx,"frame_wijzigen",{id:"a"})).error,"onbekende_tool");
 await rpc(ctx,"tools/call",{name:"frame_export_ifc",arguments:{ids:["a"]}});
 assert.deepEqual(actions,["frame_aanmaken","frame_wijzigen","frame_export_ifc"]);
});

test("Order tool distinguishes the sheet for each occurrence and hides stale links",async()=>{
 const ctx=context(),base={width:1000,height:1600,qty:1};
 ctx.project.workshop={operations:{sheetLinks:{a:{mark:"K01",qty:2,page:1,guids:["one","two"],sources:[
  {...base,page:1,guids:["one"]},{...base,page:5,guids:["two"]}]}}}};
 const [result]=await api(ctx,"frame_orderverloop");
 assert.deepEqual(result.bladen,[1,5]);
 assert.equal(result.blad,null);
 assert.deepEqual(result.posities.map(i=>i.bronblad),[1,5]);
 ctx.project.kozijnen[0].frame.outerHeight=1700;
 const [stale]=await api(ctx,"frame_orderverloop");
 assert.equal(stale.bladVerouderd,true);assert.equal(stale.posities[1].bronblad,null)
});
