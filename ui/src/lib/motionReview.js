import {leafData,leafNodes,movingIndices} from "./leafData.js";
import {handing,sweepSpec} from "./sweep3d.js";
import {geometryKey} from "./openingFit.js";
export async function sourceDigest(bytes){
 const hash=await crypto.subtle.digest("SHA-256",bytes);
 return Array.from(new Uint8Array(hash),x=>x.toString(16).padStart(2,"0")).join("")
}
export function motionJobs(items,frames,cache){
 const map=new Map(frames.map(k=>[k.id,k]));
 return items.flatMap(i=>{
  const k=map.get(i.id),parts=(cache[i.id]??[]).filter(p=>["Sash","DoorLeaf"].includes(p.role));
  const cells=leafData(k),indices=movingIndices(cells);
  return Array.from({length:Math.max(parts.length,indices.length)},(_,index)=>{
   const op=handing(k,index,cells),cell=indices[index];
   const row={key:i.key,id:i.id,index,cell,mark:k.mark,geometry:geometryKey(i),hash:cache["hash"+k.id]};
   if(indices.length!==parts.length)return {...row,issue:"Controleer de koppeling tussen vleugel en vak"};
   if(!op.supported)return {...row,issue:"Handmatige bewegingscontrole"};
   const hinge=cells[cell].hinge??k.studio?.cells?.[cell]?.hinge??cells[cell].openingDirection;
   const hands=op.tilt||["left","right"].includes(hinge)?[op.right]:[false,true];
   try{return hands.map(right=>({...row,unknown:op.unknown,spec:sweepSpec(i,parts[index],right,op.tilt?15:90,op.inward,op.tilt)}))}
   catch(e){return {...row,issue:e.message}}
  }).flat()
 })
}
export function attachResults(jobs,results){
 if(results.length!==jobs.filter(j=>j.spec).length)throw Error("Onvolledige draaiproef");
 let n=0;
 return jobs.map(j=>{
  if(!j.spec)return j;
  const r=results[n++];
  if(!r.matched||!r.tested)return {...j,issue:!r.matched?"Bronpositie ontbreekt":"Geen gebouwvlakken"};
  return {...j,trials:r.trials}
 })
}
export function reviewRows(jobs,report,source=null){
 const key=j=>JSON.stringify([j.key,j.index,j.spec?.right]);
 const old=new Map((report?.rows??[]).map(r=>[key(r),r]));
 return jobs.map(j=>{
  const r=old.get(key(j));
  const valid=r&&r.id===j.id&&r.geometry===j.geometry&&r.hash===j.hash&&r.spec?.angle===j.spec?.angle&&r.spec?.inward===j.spec?.inward;
  const trials=valid?r.trials:null;
  const complete=trials?.length===2&&trials.every((t,i)=>Array.isArray(t.hits)&&t.inward===(i?!j.spec?.inward:j.spec?.inward));
  const issue=j.issue??(source&&report&&source!==report.digest?"IFC-bron gewijzigd":!valid?r?"Opnieuw testen":"Niet getest":r.issue??(complete?null:"Onvolledige proef"));
  const hits=trials?.[0]?.hits??[],other=trials?.[1]?.hits??[];
  return {...j,issue,hits,other,status:issue??(j.unknown?"Kies draairichting":hits.length?"Mogelijk contact":"Geen contact gevonden")}
 })
}
export function applyMotion(k,row,rows,inward){
 const group=rows.filter(r=>r.id===k.id&&r.cell===row.cell&&r.spec?.right===row.spec?.right);
 const positions=k.studio?.ifcInstances?.map(i=>i.guid)??[k.id];
 if(!row.spec||row.spec.tilt||!positions.length||!positions.every(key=>group.some(r=>r.key===key&&!r.issue&&!(r.spec.inward===inward?r.hits:r.other).length)))throw Error("Geen vrije proefstand op alle posities van dit merk. Controleer of splits het merk.");
 const a=JSON.parse(JSON.stringify(k)),nodes=leafNodes(a.layout),c=leafData(a)[row.cell];
 if(!["turn","turn_tilt","door"].includes(c?.panelType)||c.hardware?.length||c.hardwareSet&&!c.hardwareSet.autoSelected||a.studio?.lockTemplates?.[row.cell]||a.studio?.doorFit)throw Error("Controleer indeling, deurpassing of handmatig beslag eerst");
 if(a.layout){
  const v=nodes[row.cell].vulling;
  if(v.hardware)throw Error("Controleer handmatig beslag eerst");
  v.opensOutward=!inward;v.hingeSide=row.spec.right?"rechts":"links"
 }
 if(!a.layout||nodes.length===a.cells.length)a.cells[row.cell].openingDirection=inward?"inward":"outward";
 (a.studio??={}).resolveHardware=true;
 ((a.studio.cells??={})[row.cell]??={}).hinge=row.spec.right?"right":"left";
 return a
}
