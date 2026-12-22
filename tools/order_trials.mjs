import {snapshotLayer} from "../ui/src/lib/projectLayer.js";
import * as w from "../ui/public/wasm/ofs_wasm.js";
import fs from "node:fs";
import assert from "node:assert/strict";
import {sampleMill} from "../ui/src/lib/profilePaths.js";
import {detailHeader,glueTrial} from "../ui/src/lib/jointDetail.js";
import {grades,woodSource} from "../ui/src/lib/penMaterial.js";
import {sampleJoint} from "../ui/src/lib/woodTrial.js";
import {pathReport} from "./path_report.mjs";
import {overview} from "./trial_overview.mjs";
import {frameSection} from "../ui/src/lib/trialGeometry.js";
import {models} from "../ui/src/lib/lineInterface.js";
import {lineCsv} from "../ui/src/lib/lineSetup.js";
import {sheet} from "../ui/src/lib/partSheet.js";
import {movingParts} from "../ui/src/lib/partPlan.js";
import {evidence} from "../ui/src/lib/frameAudit.js";
import {requestFor} from "../ui/src/lib/jigRequest.js";
import {drillPost} from "../ui/src/lib/drillPost.js";
import {woodTargets} from "../ui/src/lib/woodPost.js";
import {linePlan,lines} from "../ui/src/lib/linePlan.js";
w.initSync({module:fs.readFileSync("ui/public/wasm/ofs_wasm_bg.wasm")});
const dir="docs/Orderproeven/";
fs.mkdirSync(dir,{recursive:true});
const matrix=["Uitvoering;Lengte standaard mm;Breedte mm;Hoogte mm;Dubbel mm;Overpakken max. mm;Bron"];
for(const m of models)matrix.push([m.name,m.length.join(" - "),m.width.join(" - "),m.height.join(" - "),m.pair?.join(" - "),m.rerun,m.url].join(";"));
fs.writeFileSync(dir+"Machinegrenzen.csv","\ufeff"+matrix.join("\r\n"));
const src=fs.readFileSync("docs/Werkplaats/Werkplaats.ofs","utf8");
w.open_project_json(src);
const original=JSON.parse(src);
for(const k of original.kozijnen)delete k.stockMinima;
w.open_project_json(JSON.stringify(original));
const oldCuts=new Map(JSON.parse(w.get_production_data_project()).flatMap(job=>job.cutList.map(c=>[c.pieceId,c.grossLengthMm])));
w.open_project_json(src);
fs.writeFileSync(dir+"Werkplaats.ifcx",snapshotLayer(src));
const partsByOrder=JSON.parse(w.get_production_data_project());
const records=evidence(true,{});
fs.writeFileSync(dir+"Toetslijst.csv","\ufeffOnderdeel;Controle;Status;Onderbouwing;Bron\r\n"+records.map(r=>[r.key,r.title,r.status,"",r.url].join(";")).join("\r\n"));
const trials=[],detailList=[detailHeader],alternatives=["Merk;Model;Artikel;Paarpassing hele order;Proeflengte;Correctie;Tekort na correctie;Afstandsconflicten;Klemcontact;Vrijgave"];
const parts=["Merk;Richting;Machine;Artikel;Aantal;Netto zaaglijst mm;Bruto zaaglijst mm;Brutolengte mm;Brutobreedte mm;Brutohoogte mm;Bos-machinehoogte mm;Rol;Materiaal;Langste maat;Hoek;Klemzone 1 mm;Klemzone 2 mm;Bewerkingen;Opstelling;Zaagtekort mm;Vrijgave"];
let results=["Merk;Beslag;Richting;Besturing;Boordiameter;Boringen;Uitgesloten;PZ-paren;Waarschuwingen;Fouten;Vrijgave"];
for(const [i,k] of JSON.parse(src).kozijnen.entries()){
 const h=partsByOrder[i].hsInstallation,p=JSON.parse(fs.readFileSync("docs/Werkplaats/"+k.mark+".json"));
 for(const c of p.cuts)assert.equal(c.grossLengthMm,partsByOrder[i].cutList.find(v=>v.pieceId===c.pieceId).grossLengthMm);
 p.parts=movingParts(h);p.section=frameSection(k.frame);
 const generate=(extra={},order=p)=>lines.slice(0,2).map((line,j)=>linePlan(order,{line,version:"PROEF",variant:j?"Conturex 125 Vario":"WindowMaster 30 / 3600",
   cxLength:10,cxWidth:0,cxHeight:3,toolLength:145,toolDiameter:200,toolMass:6,exchange:true,through:true,extra:10,first:1,last:2,
   orientation:"buiten onder",stop:j?"einde":"begin",clampA:415,clampB:815,pad:50,margin:15,travel:3500,autoClamps:true,simulateMill:true,...sampleMill,catalogueChisel:true,profileTrial:true,...sampleJoint,sideMode:"wmc",...extra},h));
 if(i<4){
   const variant=generate({...glueTrial,glueStudy:true});
   const adjusted=structuredClone(p);
   const delta=new Map();
   for(const b of variant)for(const a of b.billets.filter(x=>x.joinery))
     delta.set(a.id,Math.max(delta.get(a.id)??0,a.shortage));
   for(const c of adjusted.cuts)c.grossLengthMm+=delta.get(c.pieceId)??0;
   for(const b of generate({...glueTrial,glueStudy:true},adjusted)){
     const ok=b.pairs.length===16&&b.pairs.every(p=>p.profile?.fits);
     for(const a of b.billets.filter(x=>x.joinery))
       alternatives.push([k.mark,b.model.name,a.id,ok?"passend":"open",a.fit?.stock?.length,delta.get(a.id),a.shortage,a.mill?.motion?.hitCount??"open",a.setup?.steps.filter(s=>s.contact.length).length??"open","NEE"].join(";"));
   }
 }
 const batches=generate();
 if(i<4)detailList.push(...batches[0].strength.detail.template.split("\n"));
 for(const [j,batch] of batches.entries()){
   trials.push(batch);
   assert.equal(batch.pairs.length,i<4?16:0);
   assert.ok(batch.pairs.every(v=>v.valid&&v.profile?.fits));
   for(const b of batch.billets){
     assert.equal(b.setup?.zones.length,2,b.id);
     assert.equal(b.setup.steps.some(op=>op.contact.length),false,b.id);
     if(b.joinery)assert.ok(b.mill.paths.length&&b.mill.clamps.length===2,b.id);
     assert.equal(b.shortage,0);
     const s=b.fit?.stock;
     parts.push([k.mark,batch.direction,batch.model.name,b.id,b.quantity,b.net,b.blank,s?.length,s?.width,s?.height,
       b.allowance?.netHeight,b.role,b.material,b.setup.size[0],b.angles[0],...b.setup.zones.map(z=>z.join(" – ")),
       b.setup.steps.length,b.geometryOnly?"Alleen geometrie":b.moving?"Beslagstudie":b.joinery?"Dubbele pen en gat":"Profielbewerkingen open",b.shortage,"NEE"].join(";"));
   }
   if(batch.billets.some(item=>item.setup))fs.writeFileSync(dir+k.mark+(j?"-Nexus":"-Bos")+".csv",lineCsv(batch));
 }
 const lock=p.parts.find(part=>part.ops.some(op=>op.kind==="pz"));
 if(lock)fs.writeFileSync(dir+k.mark+"-cilinder.svg",sheet(p,p.cuts.find(c=>c.pieceId===lock.id),"PROEF"));
 const q=requestFor(h,k.mark,"",k.frame.profile.id);
 fs.writeFileSync(dir+k.mark+"-"+h.input.system+"-concept.txt",q.text);
 const ds=[...new Set(p.parts.flatMap(p=>p.ops).filter(o=>o.kind==="handle"||o.kind==="pz"||o.kind==="pilot").map(o=>o.diameter))];
 const samples=[];
 for(const target of woodTargets)for(const diameter of ds){
   const config={target,diameter,model:"HOMAG",tool:diameter,x:3500,y:400,z:180,safe:8,feed:100,reach:60};
   const out=drillPost(p.parts,config);
   assert.deepEqual(out.errors,[]);assert.deepEqual(out.warnings,[]);
   results.push([p.mark,h.input.system,h.installed.left?"links":"rechts",target,diameter,out.setups.flatMap(s=>s.holes).length,out.excluded.length,out.setups.flatMap(s=>s.groups).length,out.warnings.length,out.errors.length,"NEE"].join(";"));
   samples.push({config,out});
 }
 fs.writeFileSync(dir+p.mark+"-simulatie.json",JSON.stringify({mark:k.mark,release:false,warning:"Proefwaarden. Geen machinebestand.",samples,lines:batches},null,2));
}
assert.equal(parts.length,145);
const changes=["Merk;Artikel;Aantal;Oud bruto mm;Bos nodig mm;Nexus nodig mm;Gecorrigeerd bruto mm;Toegevoegd mm;Vrijgave"];
const jointList=["Merk;Machine;Hoekpaar;Pendeel;Ontvanger;Speling breedte mm;Gatradius mm;Afschuining mm;Penoppervlak mm2;Paarcontrole;Vrijgave"];
for(let i=0;i<trials.length;i+=2){
  const [bos,nexus]=trials.slice(i,i+2);
  for(const a of bos.billets){
    const b=nexus.billets.find(x=>x.id===a.id);
    assert.equal(a.quantity,b.quantity);
    const old=oldCuts.get(a.id);
    if(old===a.blank)continue;
    assert.equal(a.blank-old,16);
    assert.equal(a.blank,Math.max(a.fit.stock.length,b.fit.stock.length));
    changes.push([bos.mark,a.id,a.quantity,old,a.fit.stock.length,b.fit.stock.length,a.blank,a.blank-old,"NEE"].join(";"));
  }
  for(const line of [bos,nexus])for(const pair of line.pairs){
    jointList.push([line.mark,line.model.name,pair.corner,pair.pen,pair.hole,String(pair.gap).replace(".",","),pair.profile.radius,pair.profile.bevel,pair.profile.areaLeft,pair.profile.fits?"Passend":"Afwijkend","NEE"].join(";"));
  }
}
assert.equal(changes.length,17);
assert.equal(jointList.length,129);
fs.writeFileSync(dir+"Zaagcorrecties-proef.csv","\ufeff"+changes.join("\r\n"));
fs.writeFileSync(dir+"Verbindingscontrole.csv","\ufeff"+jointList.join("\r\n"));
overview(dir,trials);
pathReport(dir,trials);
const stockRows=["Merk;Staf;Profiel;Artikel;Lengte mm;Rest staf mm;Bron"];
for(let i=1;i<=4;i++){
 const p=JSON.parse(fs.readFileSync("docs/Werkplaats/P"+i+".json"));
 const bars=(p.stock??p.trialStockPlan).bars;
 bars.forEach((bar,n)=>bar.items.forEach(part=>{
   assert.equal(p.cuts.find(c=>c.pieceId===part.id).grossLengthMm,part.length);
   stockRows.push([p.mark,n+1,part.profile,part.id,part.length,bar.left.toFixed(2).replace(".",","),p.stock?"Project":"Proefvoorraad"].join(";"));
 }));
}
fs.writeFileSync(dir+"Stafindeling.csv","\ufeff"+stockRows.join("\r\n"));
fs.writeFileSync(dir+"Artikelmaten.csv","\ufeff"+parts.join("\r\n"));
fs.writeFileSync(dir+"Boorsimulaties.csv","\ufeff"+results.join("\r\n"));assert.equal(results.length,49);
assert.equal(results.filter(line=>line.split(";")[7]==="1").length,16);
console.log("48 formaatproeven, 16 PZ-paren, geen boorwaarschuwingen.")
const bench=["Merk;Model;Artikel;Vlak;U;V;W;Bodem W;Beitel;Zijde;Proefbereik;Einde snede U;Einde snede V;Restvolume voor mm3;Doel na mm2;Vrijgave"];
const switches=["Merk;Model;Wissel;Soort;Van;Naar;Parkeren UVW;Herstart UVW;Controle;Vrijgave"];
const strength=["Detailcode;Geval;F N;R N;M Nmm;Mr Nmm;Rapport"];
for(const b of trials){
  if(b.line===lines[0]&&b.strength.template)strength.push(...b.strength.template.split("\n"));
  for(const item of b.billets.filter(x=>x.mill)){
    const motion=item.mill.motion;
    assert.equal(motion.hitCount,0);
    for(const s of motion.stops??[])bench.push([b.mark,b.model.name,item.id,s.face,...s.corner,s.bottom,motion.tool.code,s.edge,s.reach,s.cutEnds[0][0],s.cutEnds[1][1],s.volume,item.mill.paths.at(-1).finish.afterArea,"NEE"].join(";"));
    for(const c of motion.changes)switches.push([b.mark,b.model.name,c.id,c.kind,c.from,c.to,c.retract[1].join(" / "),c.resume?.[0].join(" / ")??"handmatig",c.required.join(" / "),"NEE"].join(";"));
  }
}
assert.deepEqual([bench.length,switches.length,strength.length],[65,129,97]);
for(const [file,rows] of [["Hoeknabewerking",bench],["Wissels",switches],["Sterkte-invoer",strength]]){
  fs.writeFileSync(dir+file+".csv","\ufeff"+rows.join("\r\n"));
}

const comparisons=["Merk;Hoek;Referentie;A mm2;I mm4;W mm3;Trek k N/mm2;Druk k N/mm2;Buiging k N/mm2;Schuif k N/mm2;Dichtheid k kg/m3;Partij;Bron"];
for(const b of trials.filter(t=>t.line===lines[0])){
  for(const joint of b.strength.results){
    const {area,I,W}=b.strength.section;
    assert.ok(Math.abs(area-joint.area)<1e-6);
    for(const [code,g] of Object.entries(grades))
      comparisons.push([b.mark,joint.key,code,area,I.toFixed(3),W.toFixed(3),g.tension,g.compression,g.bending,g.shear,g.densityK,"ONBEKEND",woodSource].join(";"));
  }
}
assert.equal(comparisons.length,65);
assert.equal(detailList.length,193);
assert.equal(alternatives.length,65);
for(const [file,rows] of [["Pencontrole-invoer",detailList],["Penvariant-26x13",alternatives]])
  fs.writeFileSync(dir+file+".csv","\ufeff"+rows.join("\r\n"));
fs.writeFileSync(dir+"Houtreferenties.csv","\ufeff"+comparisons.join("\r\n"));

const {reportHeader,referenceTests}=await import("../ui/src/lib/jointEvidence.js");
const reportList=[reportHeader];
for(const b of trials.filter(t=>t.line===lines[0]&&t.strength.results.length))
  reportList.push(...b.strength.detail.evidence.template.split("\n"));
assert.equal(reportList.length,193);
fs.writeFileSync(dir+"Proefrapporten-invoer.csv","\ufeff"+reportList.join("\r\n"));
const refRows=referenceTests.map(r=>[r.test,r.mean,r.unit,r.n,r.sd??"","Nee",r.source].join(";"));
fs.writeFileSync(dir+"Literatuurproeven.csv","\ufeffProef;Gemiddelde;Eenheid;Aantal;Standaardafwijking;Rekenwaarde;Bron\r\n"+refRows.join("\r\n"));
