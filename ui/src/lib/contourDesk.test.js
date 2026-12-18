import test from "node:test";
import assert from "node:assert/strict";
import {scheduleCsv} from "./frameSchedule.js";
import {cadOutline} from "./profileCad.js";
import {planar} from "./hsCadReaders.js";
import {liveRequest} from "./liveTools.js";
import {section,collisions,measures,crown,bill,parseRates,revision,contourIssues,fingerprint,scan} from "./contourDesk.js";

const rect=(a,b,c,d)=>[[a,b],[c,b],[c,d],[a,d]];
const frame={outerWidth:1000,outerHeight:1200,frameWidth:60,frameDepth:100};
const outer=rect(0,0,1000,1200),inner=rect(60,60,940,1140);
const parts=[{path:outer,hole:inner,role:"FrameMember",depth:100,offset:0},
 {path:inner,hole:[],role:"Glazing",depth:24,offset:38}];
const k={frame,id:"A",mark:"K01",studio:{ifcInstances:[{guid:"a"},{guid:"b"}]}};

test("Doorsnede trekt sparing af en telt rakende vlakken niet dubbel",()=>{
 const spans=section(parts,true,500);
 assert.deepEqual(spans.map(s=>[s.start,s.end]),[[0,60],[60,1140],[1140,1200]]);
 assert.deepEqual(collisions(spans),[]);
 assert.deepEqual(collisions(section([...parts,{...parts[1],offset:50}],false,900)),[[2,3]]);
 assert.equal(section(parts,false,40).length,1);
 assert.equal(measures(parts[0]).area,.2496);
 assert.equal(contourIssues(k,parts).length,0);
 assert.equal(contourIssues(k,[{...parts[1],offset:100}]).length,1);
});
test("Vrije boog behoudt maat en kruinhoogte",()=>{
 const p=crown(frame,350,10,35);
 assert.deepEqual(p[2],[1000,350]);
 assert.deepEqual(p.at(-1),[0,350]);
 assert.equal(Math.min(...p.map(v=>v[1])),0);
 assert.throws(()=>crown(frame,1100,10,25));
});
test("CAD-lijn op schaal met Y-omkering, geen zelfdoorsnijdingen",()=>{
 const dxf=["0","SECTION","2","ENTITIES","0","LWPOLYLINE","8","Stijl","90","4","70","1","10","2","20","2","10","8.7","20","2","10","8.7","20","13.4","10","2","20","13.4","0","ENDSEC","0","EOF"].join("\n");
 const row=planar(new TextEncoder().encode(dxf)).rows[0];
 assert.equal(row.layer,"Stijl");
 assert.throws(()=>cadOutline(row,null));
 const outline=cadOutline(row,10);
 assert.deepEqual([outline.width,outline.depth],[67,114]);
 assert.deepEqual(outline.crossSection[0],[0,0]);
 assert.throws(()=>cadOutline({...row,pts:[[0,0],[4,4],[4,0],[0,4]]},1));
});
test("Artikelprijs per merk over netto m², ontbrekende tarieven blijven open",()=>{
 const text="Rol;Artikel;Leverancier;Eenheid;Prijs\nGlazing;HR++;A;m²;50,50";
 const lines=bill(parts,parseRates(text),2);
 const csv=scheduleCsv(["Rol","Artikel","Leverancier","Eenheid","Prijs"],[["Glazing","HR++; dik",'A "B"',"m²","50,50"],["Sash","INVULLEN","INVULLEN","st",""]]);
 assert.deepEqual(parseRates(csv),[{role:"Glazing",article:"HR++; dik",supplier:'A "B"',unit:"m²",price:50.5}]);
 assert.equal(lines[1].total,95.99);
 assert.equal(lines[0].total,null);
 assert.throws(()=>parseRates(text+"\nGlazing;dubbel;B;st;1"));
 assert.throws(()=>parseRates(text.replace("50,50","-50")));
});
test("IFC-revisie volgt identiteit bij verplaatsing, vervallen en nieuwe exemplaren",()=>{
 const a={guid:"a",width:800,height:900,placement:{x:1,y:0,z:0,orientation:0},m:{signature:"1"}};
 const result=revision([a,{...a,guid:"b"}],[{...a,placement:{...a.placement,x:12},m:{signature:"2"}},{...a,guid:"c"}]);
 assert.deepEqual(result.map(r=>r.status),["Controleren","Vervallen","Nieuw"]);
 assert.deepEqual(result[0].changes,["geometrie","plaatsing"]);
 assert.throws(()=>revision([a,a],[]));
 assert.equal(revision([a],[a])[0].status,"Gelijk");
});
test("Werkregistratie blijft gekoppeld aan uitvoering en exacte IFC-identiteit",()=>{
 assert.equal(scan([k],"k01")[0],k);
 assert.equal(scan([k],"A").length,0);
 assert.equal(scan([k],"a")[0],k);
 assert.equal(fingerprint(k),fingerprint({...k,studio:{...k.studio,floorLog:[{}]}}));
 assert.notEqual(fingerprint(k),fingerprint({...k,frame:{...frame,outerWidth:990}}));
});
test("API en MCP geven dezelfde doorsnede zonder schrijfbevoegdheid",async()=>{
 const ctx={project:{kozijnen:[k]},previewParts:async()=>parts};
 const api=args=>liveRequest({path:"/api/frame_controle",data:args},ctx);
 const args={id:"A",axis:"y",offsetMm:600};
 const r=await api(args);
 assert.equal(r.amount,2);assert.equal(r.totalGlassM2,1.9);assert.equal(r.productionReleased,false);
 const mcp=await liveRequest({path:"/mcp",data:{jsonrpc:"2.0",id:2,method:"tools/call",params:{name:"frame_controle",arguments:args}}},ctx);
 assert.deepEqual(JSON.parse(mcp.result.content[0].text),r);
 assert.ok((await api({...args,offsetMm:-1})).error);
 assert.ok((await api({...args,release:true})).error);
});
