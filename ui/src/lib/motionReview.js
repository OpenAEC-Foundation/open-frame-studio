import {leafData,leafNodes,movingIndices} from "./leafData.js";
import {handing,sweepSpec} from "./sweep3d.js";
import {geometryKey} from "./openingFit.js";
import {leafBoxes} from "./leafHardware.js";
export async function sourceDigest(bytes){
 const hash=await crypto.subtle.digest("SHA-256",bytes);
 return Array.from(new Uint8Array(hash),x=>x.toString(16).padStart(2,"0")).join("")
}
export function motionJobs(items,frames,cache){
 const map=new Map(frames.map(k=>[k.id,k]));
 return items.flatMap(i=>{
  const k=map.get(i.id),parts=(cache[i.id]??[]).filter(p=>["Sash","DoorLeaf"].includes(p.role));
  const cells=leafData(k),moving=movingIndices(cells);
  // the core says of which light a leaf is; a light can hold a pair
  const paired=parts.length>0&&parts.every(p=>Number.isInteger(p.cell)&&moving.includes(p.cell))&&moving.every(c=>[1,2].includes(parts.filter(p=>p.cell===c).length));
  const indices=paired?parts.map(p=>p.cell):moving;
  return Array.from({length:Math.max(parts.length,indices.length)},(_,index)=>{
   const cell=indices[index],op=handing(k,moving.indexOf(cell),cells);
   const row={key:i.key,id:i.id,index,cell,mark:k.mark,geometry:geometryKey(i),hash:cache["hash"+k.id]};
   if(indices.length!==parts.length)return {...row,issue:"Controleer de koppeling tussen vleugel en vak"};
   if(!op.supported)return {...row,issue:"Handmatige bewegingscontrole"};
   const door=cells[cell].panelType==="door";
   const make=(right,tilt,unknown,handed=true)=>({...row,unknown,...(unknown&&handed?{anySide:true}:{}),spec:sweepSpec(i,parts[index],right,tilt?15:90,op.inward,tilt,leafBoxes(parts[index],cell,cache["geom"+k.id],right,door))});
   const mate=paired?parts.find((p,n)=>n!==index&&p.cell===cell):null;
   if(mate){
    // the leaves of a pair hang on the outer sides
    const left=p=>Math.min(...p.path.map(v=>v[0]));
    try{return [make(left(parts[index])>left(mate),false,!["inward","outward"].includes(cells[cell].openingDirection))]}
    catch(e){return {...row,issue:e.message}}
   }
   const hinge=cells[cell].hinge??k.studio?.cells?.[cell]?.hinge??cells[cell].openingDirection;
   const hands=op.tilt||["left","right"].includes(hinge)?[op.right]:[false,true];
   try{return hands.map(right=>make(right,op.tilt,op.unknown,hands.length===1))}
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
  const valid=r&&r.id===j.id&&r.geometry===j.geometry&&r.hash===j.hash&&r.spec?.angle===j.spec?.angle&&r.spec?.inward===j.spec?.inward&&JSON.stringify(r.spec?.boxes??[])===JSON.stringify(j.spec?.boxes??[]);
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
