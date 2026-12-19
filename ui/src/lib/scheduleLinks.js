import {compareSchedule} from "./bookIndex.js";

export function fitsSheet(row,k){
 return Math.abs(k.frame.outerWidth-row.width)<=2&&Math.abs(k.frame.outerHeight-row.height)<=2&&k.studio?.ifcInstances?.length>0
}
const ids=k=>(k.studio?.ifcInstances??[]).map(i=>i.guid);
const equalSet=(a,b)=>a.length===b.length&&new Set(a).size===a.length&&new Set(b).size===b.length&&a.every(id=>id&&b.includes(id));
const key=r=>JSON.stringify([r.page,r.idx,r.mark,r.width,r.height,r.qty,r.view]);

export function reconcile(rows,frames,choices,file){
 const index=new Map(),assignments=new Map();
 for(const k of frames)for(const id of ids(k))index.set(id,index.has(id)?null:k);
 const results=rows.map(row=>{
  const match=compareSchedule(row,frames);
  const own=choices[row.idx],manual=!!own?.length;
  const picked=manual?own:match.issues.length?[]:match.guids;
  const frame=index.get(picked[0]);
  const issues=manual?[]:[...match.issues];
  if(manual){
   if(row.view!=="Buiten"||row.source==="OCR")issues.push("Bevestig de bronregel");
   if(!frame||!fitsSheet(row,frame)||picked.some(id=>index.get(id)!==frame))issues.push("Kies passende posities van één merk");
   if(picked.length!==row.qty)issues.push("Aantal geselecteerde posities wijkt af")
  }
  for(const id of picked){
   if(!index.get(id))issues.push("IFC-identiteit niet uniek");
   if(!assignments.has(id))assignments.set(id,[]);
   assignments.get(id).push(row.idx)
  }
  return {row,frame,match,manual,picked,issues}
 });
 const links={};
 for(const r of results)if(r.picked.some(id=>assignments.get(id).length>1))r.issues.push("Positie dubbel gekozen");
 for(const k of frames){
  const group=results.filter(r=>r.frame===k);
  if(!group.length)continue;
  const guids=ids(k);
  if(!equalSet(group.flatMap(r=>r.picked),guids)||group.some(r=>r.issues.length)){
   for(const r of group)if(!r.issues.length)r.issues.push("Merk nog niet volledig verdeeld");
   continue
  }
  const sources=group.map(({row,picked,manual})=>({
   key:key(row),mark:row.mark,page:row.page,width:row.width,height:row.height,
   qty:row.qty,source:row.source,original:row.original,guids:[...picked],manual
  }));
  links[k.id]={file,mark:k.mark,qty:guids.length,width:sources[0].width,height:sources[0].height,
   page:sources[0].page,guids,source:sources.some(s=>s.manual)?"Handmatig":sources[0].source,sources}
 }
 return {results,links,unmatched:frames.filter(k=>ids(k).length&&!links[k.id])}
}

export function linkCurrent(link,k){
 const guids=ids(k);
 if(!Array.isArray(link?.guids)||typeof link.mark!=="string"||!guids.length)return false;
 if(link.mark.toLowerCase()!==k.mark.toLowerCase()||!equalSet(guids,link.guids)||link.qty!==guids.length)return false;
 const sources=link.sources??[link];
 return Array.isArray(sources)&&sources.every(s=>Array.isArray(s?.guids))&&equalSet(sources.flatMap(s=>s.guids),guids)&&sources.every(s=>s.qty===s.guids.length&&fitsSheet(s,k))
}
export function recoverChoices(rows,links,file){
 const choices={};
 for(const link of Object.values(links??{})){
  if(link.file!==file)continue;
  for(const s of link.sources??[]){
   if(!s.manual)continue;
   const row=rows.find(r=>key(r)===s.key);
   if(row)choices[row.idx]=[...s.guids]
  }
 }
 return choices
}