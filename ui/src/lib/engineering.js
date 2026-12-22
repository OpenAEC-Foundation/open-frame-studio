import {partPath} from "./partPaths.js";
import {profileChecks} from "./orderEngineering.js";
import {origin,revision,parseRates,count,mm,section,roles,contourIssues} from "./contourDesk.js";
import {unzipSync,strFromU8} from "fflate";
import {aansluitDoorsnede,edgeFields} from "./aansluitDoorsnede.js";
import {sections,memberRef} from "./supplierSections.js";
import {glassCheck} from "./sectionAudit.js";

export function rebasePlacements(frames,oldRows,newRows){
 const changes=revision(oldRows,newRows).filter(r=>r.changes.length===1&&r.changes[0]==="plaatsing");
 const updates=new Map(changes.map(r=>[r.guid,[oldRows.find(a=>a.guid===r.guid),newRows.find(a=>a.guid===r.guid)]]));
 const seen=new Set(),out=[];
 for(const src of frames){
  const k=structuredClone(src);
  let touched=false;
  for(const [index,i] of (k.studio?.ifcInstances??[]).entries()){
   if(seen.has(i.guid))throw Error("Dubbele koppeling "+i.guid);
   seen.add(i.guid);
   if(!updates.has(i.guid))continue;
   const [a,b]=updates.get(i.guid);
   const from=origin(a),to=origin(b);
   if(![...from,...to].every(Number.isFinite))continue;
   const rotation=to[3]-from[3],angle=rotation*Math.PI/180;
   if(rotation!==0&&a.placement.orientation===b.placement.orientation)continue;
   const p=i.placement,axes=["x","y","z"];
   // Only migrate an unchanged source reference. Keep local placement adjustments.
   if(!i.origin||![...axes,"orientation"].every(key=>Math.abs(i.origin[key]-a.placement[key])<.001))continue;
   for(const destination of new Set(index?[p]:[p,k.placement])){
    const dx=destination.x-from[0],dy=destination.y-from[1];
    destination.x=to[0]+Math.cos(angle)*dx-Math.sin(angle)*dy;
    destination.y=to[1]+Math.sin(angle)*dx+Math.cos(angle)*dy;
    destination.z+=to[2]-from[2];
    destination.orientation+=rotation
   }
   i.origin=structuredClone(b.placement);
   if(b.placement.wallId){p.wallId=b.placement.wallId;if(!index)k.placement.wallId=p.wallId}
   touched=true;
  }
  if(touched)out.push(k)
 }
 return out;
}

export async function readPrices(file){
 if(file.size>8e6)throw Error("Prijslijst groter dan 8 MB");
 if(!/\.xlsx$/i.test(file.name))return parseRates(await file.text());
 let size=0;
 const zip=unzipSync(new Uint8Array(await file.arrayBuffer()),{filter:e=>{
  if(!["xl/sharedStrings.xml","xl/worksheets/sheet1.xml"].includes(e.name))return false;
  size+=e.originalSize;if(size>16e6)throw Error("Te veel werkbladgegevens");return true
 }});
 function xml(path){
  const data=strFromU8(zip[path]??new Uint8Array());
  if(!data||/<!DOCTYPE/i.test(data))throw Error("Ongeldig werkblad");
  const doc=new DOMParser().parseFromString(data,"application/xml");
  if(doc.querySelector("parsererror"))throw Error("Ongeldige Excel XML");return doc
 }
 const strings=zip["xl/sharedStrings.xml"]?[...xml("xl/sharedStrings.xml").querySelectorAll("si")].map(s=>s.textContent):[];
 const sheet=xml("xl/worksheets/sheet1.xml");
 if(sheet.querySelector("f"))throw Error("Sla formules eerst op als waarden");
 const table=[...sheet.querySelectorAll("sheetData row")].map(row=>{
  const values=Array(5).fill("");
  for(const c of row.querySelectorAll("c")){
   const x=c.getAttribute("r")?.match(/^([A-E])\d+$/);
   const v=c.querySelector("v,is")?.textContent??"";
   if(!x&&v)throw Error("Gebruik vijf kolommen A t/m E");
   if(x)values[x[1].charCodeAt(0)-65]=c.getAttribute("t")==="s"?strings[+v]??"":v;
  }
  return values.some(Boolean)?values.map(v=>'"'+v.replaceAll('"','""')+'"').join(";"):""
 });
 return parseRates(table.filter(Boolean).join("\n"))
}

// A depth reconstruction requires three individual, non-overlapping voids.
// It is a proposal, not a material declaration or a replacement for the wall geometry.
export function wallProposal(fit){
 const rows=fit?.options?.slice().sort((a,b)=>a.start-b.start);
 if(rows?.length!==3||!rows.every(r=>Number.isFinite(r.start+r.end)&&r.wall&&r.end>r.start)||new Set(rows.map(r=>r.wall)).size!==3)return null;
 if(rows.some(r=>r.layers?.length&&Math.abs(r.layers.reduce((n,l)=>n+l.mm,0)-r.depth)>1))return null;
 const [outer,ins,inner]=rows;
 if(!/isolat|insulat|steenwol|glaswol|pir\b/i.test(ins.wallName)||outer.end>ins.start+.1||ins.end>inner.start+.1)return null;
 return {wall:{neggeMm:Math.round(-outer.start),outerLeafMm:outer.depth,cavityMm:Math.round(inner.start-outer.end),insulationMm:ins.depth,innerLeafMm:inner.depth},
 sides:[0,1,2,3].map(j=>({outerLeaf:outer.gaps[j],insulation:ins.gaps[j],innerLeaf:inner.gaps[j]}))}
}
export function attachWall(k,proposal){
 if(!proposal||proposal.sides.some(side=>Object.values(side).some(x=>x<0)))throw Error("Controleer de overlap eerst");
 const draft=structuredClone(k);
 Object.assign(draft.frame.aansluiting.wall,proposal.wall);
 draft.studio??={};draft.studio.details??={};
 proposal.sides.forEach((gaps,j)=>{(draft.studio.details[j]??={}).gaps=gaps});
 return draft
}
export function drawingPages(frames,cache,details=false){
 const map=new Map();
 const path=p=>p?.length?"M"+p.map(q=>q.join(" ")).join("L")+"Z":"";
 for(const k of frames){
  const parts=cache[k.id],w=k.frame.outerWidth,h=k.frame.outerHeight;
  if(!parts?.length)throw Error("Geen contour voor "+k.mark);
  if(!details){map.set(k.id,{name:k.mark+" · "+count(k)+" st.",left:0,top:0,w,h,path:parts.map(p=>partPath(p,path)).join(""),dimensions:w+" × "+h+" mm · buitenaanzicht · "+k.cells.map(c=>[c.panelType,c.openingDirection].filter(Boolean).join(" ")).join(" / ")});continue}
  for(const vertical of [false,true]){
   const spans=section(parts,vertical,(vertical?w:h)/2);
   if(!spans.length)continue;
   const signature=JSON.stringify([vertical,k.frame.profile,k.frame.aansluiting,k.studio?.details,k.frame.memberProfiles,k.frame.edges,k.cells.map(c=>[c.glaslat,c.glazing,c.sashProfile]),spans]);
   const page=map.get(signature)??{name:vertical?"Verticale middensnede":"Horizontale middensnede",left:0,top:0,w:vertical?h:w,h:k.frame.frameDepth,path:spans.map(s=>path([[s.start,s.front],[s.end,s.front],[s.end,s.back],[s.start,s.back]])).join(""),dimensions:spans.map(s=>(roles[s.role]??s.role)+" "+mm(s.start)+"–"+mm(s.end)).join(" / ")};
   page.name+=" · "+k.mark;map.set(signature,page)
  }
 }
 return [...map.values()]
}
export function control(k,parts,production,geometry,profiles=[]){
 const failures=parts?.length?contourIssues(k,parts):["Geometrie ontbreekt"];
 const glass=glassCheck(k);
 failures.push(...profileChecks(k,geometry));
 try{glass.push(...assemblyReview(k,geometry,profiles))}catch{failures.push("Profielcontrole onvolledig")}
 failures.push(...glass.filter(g=>!g.ok).map(g=>g.what));
 if(!production)failures.push("Productiedata ontbreekt");
 for(const p of [...production?.cutList??[],...production?.glassList??[]]){
  if(p.productionReady===false||p.productionIssue)failures.push(p.pieceId+" "+(p.productionIssue||"niet gereed"))
 }
 return {failures,glass}
}

export function assemblyReview(k,geometry,profiles){
 const checks=[],pinned=k.studio?.profileRevisions??{};
 if(!geometry)return [{what:"Profielgeometrie ontbreekt",ok:false}];
 for(const [side,key] of ["left","right","top","bottom"].entries()){
  const label=["Links","Rechts","Boven","Onder"][side];
  const ref=memberRef(k.frame,key),p=sections.get(ref?.id)??profiles.find(a=>a.id===ref?.id);
  if(pinned[key]&&pinned[key].sha256!==p?.supplierSection?.sha256)checks.push({what:label+" · bronrevisie gewijzigd",ok:false});
  for(const field of edgeFields(k.frame,geometry.cellRects??[],side,geometry.dts)){
   const part=aansluitDoorsnede(k,side,{field,profiles,dts:geometry.dts});
   const issues={glazingSize:"Glasoplegging of achterhout controleren",glassConflict:"Glaspakket en glaslat passen niet in de sponning",insulation:"Isolatie dikker dan spouw",noSeat:"Drager buiten profiel",rebateConflict:"Muursponning controleren"};
   for(const issue of part.notes)if(issues[issue])checks.push({what:label+" · vak "+(field.cellIndex+1)+" · "+issues[issue],ok:false});
   for(const row of part.legend)if(row.detail?.includes("oplegging "))checks.push({what:label+" · "+row.detail,ok:!part.notes.includes("glazingSize")});
  }
 }
 return checks
}
export function profileSources(k){
 return Object.fromEntries(["left","right","top","bottom"].flatMap(key=>{
  const p=sections.get(memberRef(k.frame,key)?.id),source=p?.supplierSection;
  return source?.sha256?[[key,{name:p.name,detail:source.detail,sha256:source.sha256}]]:[]
 }))
}
