import {approvalKey,validateRelease,projectWarnings} from "./orderControl.js";
import {mm} from "./contourDesk.js";
export const stages=["Voorbereid","Gezaagd","Bewerkt","Gemonteerd","Gereed"];
export function verified(k,audit,cache,cfg,frames){
 const signed=cfg.release?.[k.id]?.at(-1);
 return !!signed&&signed.reviewKey===approvalKey(k,cache,cfg)&&signed.mark===k.mark&&
  !projectWarnings(frames).length&&!validateRelease(k,cache,audit,cfg).length
}
const rank=t=>/frame_bottom|sill/.test(t)?1:/frame_left|frame_right/.test(t)?2:/divider|mullion|transom/.test(t)?3:/frame_top/.test(t)?4:5;
export function tasks(items,rows,cache,cfg){
 const map=new Map(rows.map(({k,production})=>[k.id,production]));
 const list=[];
 for(const item of items){
  const p=map.get(item.id);
  if(!p)continue;
  const lines=[...p.cutList,...p.glaslatList,...p.panelList,...p.glassList,...p.hardwareList,...p.gasketList];
  lines.forEach((v,j)=>{
   const qty=v.quantity??1;
   if(!Number.isSafeInteger(qty)||qty<1||qty+list.length>50000)throw Error("Controleer aantal onderdelen of splits de order");
   for(let i=1;i<=qty;i++){
    const category=v.position&&v.totalLengthMm?"Glaslat":v.glassType?"Glas":v.gasketType?"Dichting":v.memberType?"Profiel":v.component?"Beslag":"Vulling";
    const name=category+" · "+(v.pieceId||v.component||v.glassType||v.gasketType||v.description||"Onderdeel "+(j+1));
    const code=[item.key,cache["hash"+item.id],j,i].join("/");
    const history=cfg.tracking?.[code]??[];
    list.push({code,id:item.id,key:item.key,mark:item.mark,name,index:i,rank:rank(v.memberType||"")+(j>=p.cutList.length?5:0),mm:v.grossLengthMm??v.lengthMm??(v.glassType?v.widthMm+" × "+v.heightMm:null),status:history.at(-1)?.status||stages[0]})
   }
  })
 }
 return list.sort((a,b)=>a.rank-b.rank||a.name.localeCompare(b.name))
}
export function advance(cfg,task,by,ok){
 if(!ok||!by.trim())throw Error("Actuele interne vrijgave en naam vereist");
 const log=((cfg.tracking??={})[task.code]??=[]),current=log.at(-1)?.status||stages[0];
 const route=task.name.startsWith("Profiel")||task.name.startsWith("Glaslat")?stages:["Voorbereid","Gemonteerd","Gereed"];
 const next=route[route.indexOf(current)+1];
 if(!next||current!==task.status)throw Error("Controleer de actuele status");
 log.push({by,time:new Date().toISOString(),status:next})
}
export function ledger(c,article,delta,by,ref){
 const old=c.available?.[article]??0;
 if(!article||!Number.isSafeInteger(delta)||!delta||!Number.isSafeInteger(old+delta)||old+delta<0||!by.trim()||!ref.trim())throw Error("Controleer artikel, aantallen, naam en boekstuk");
 (c.available??={})[article]=old+delta;
 (c.ledger??=[]).push({article,delta,by,ref,balance:old+delta,time:new Date().toISOString()})
}
export function keepRests(c,plan,min,ref){
 if(!ref.trim()||c.cutRefs?.includes(ref.trim())||!Number.isSafeInteger(min)||min<1||plan.hold.length)throw Error("Controleer partij, restlengte en geblokkeerde zaagregels");
 const next=structuredClone(c.remnants??[]);
 for(const b of plan.bars){
  if(b.reused){
   const i=next.findIndex(r=>r.article===b.article&&r.length===b.length);
   if(i<0)throw Error("Reststuk niet meer beschikbaar");
   next.splice(i,1)
  }
  if(b.remaining>=min)next.push({article:b.article,length:Math.floor(b.remaining),ref})
 }
 c.remnants=next;(c.cutRefs??=[]).push(ref.trim())
}
export function priceUpdate(old,prices){
 const rates=structuredClone(old),changes=[];
 for(const p of prices){
  const i=rates.findIndex(r=>r.role===p.role),r=rates[i];
  if(r&&(r.supplier!==p.supplier||r.article!==p.article||r.unit!==p.unit))throw Error("Artikel, leverancier of eenheid wijkt af voor "+p.role);
  if(!p.supplier||!p.article||!Number.isFinite(p.price)||p.price<0)throw Error("Ongeldige prijsregel");
  if(r?.price!==p.price)changes.push({role:p.role,from:r?.price,to:p.price});
  if(i>=0)rates[i]={...r,...p};else rates.push(p)
 }
 return {rates,changes}
}
export function toolCheck(tool){
 if(!tool?.machine?.trim()||!tool.code?.trim()||!tool.operation?.trim()||!tool.revision?.trim()||!(tool.diameter>0&&tool.depth>0&&Number.isFinite(tool.depth+tool.diameter)))throw Error("Vul machine, nummer, bewerking, revisie en gereedschapsmaten in")
}
export function compareOrder(input,rows,tools){
 if(!input?.order?.trim()||!input.machine?.trim()||!Array.isArray(input.pieces)||!input.pieces.length)throw Error("Order, machine of stukregels ontbreken");
 const expected=new Map(),issues=[];
 for(const {k,production:p} of rows){
  for(const part of p.cutList){
   const key=JSON.stringify([k.mark,part.pieceId]);
   if(expected.has(key))issues.push("Dubbel modelstuk "+key);
   expected.set(key,{...part,quantity:part.quantity*(k.studio?.ifcInstances?.length||1)})
  }
 }
 for(const v of input.pieces){
  const key=JSON.stringify([v.mark,v.pieceId]),p=expected.get(key);
  if(!p){issues.push("Onbekend of dubbel stuk "+key);continue}
  expected.delete(key);
  if(p.productionReady===false||p.productionIssue)issues.push("Geblokkeerd "+key);
  for(const field of ["grossLengthMm","quantity","profileName","material","miterLeftDeg","miterRightDeg"])if(v[field]!==p[field]||v[field]==null)issues.push(key+" · "+field);
  if(!Array.isArray(v.operations)||!v.operations.length)issues.push(key+" · bewerkingen ontbreken");
  else for(const o of v.operations){
   if(v.clamps!=null){
    const radius=Math.max(o.diameter,o.holderDiameter??o.diameter)/2;
    const a=Math.min(o.x,o.endX??o.x)-radius,b=Math.max(o.x,o.endX??o.x)+radius;
    if(!Array.isArray(v.clamps)||!v.clamps.length||!Number.isFinite(a+b)||a<0||b>p.grossLengthMm||v.clamps.some(c=>!c||!Number.isFinite(c.from+c.to)||c.from<0||c.to>p.grossLengthMm||c.from>=c.to||a<=c.to&&b>=c.from))issues.push(key+" · klem, houder of freesbaan controleren")
   }
   const t=tools.find(t=>t.machine===input.machine&&t.code===o.tool);
   if(!t||t.operation!==o.operation||t.diameter!==o.diameter||t.revision!==o.revision||!Number.isFinite(o.depth)||o.depth<=0||o.depth>t.depth||!Number.isFinite(o.x)||o.x<0||o.x>p.grossLengthMm)issues.push(key+" · gereedschap of bereik "+o.tool)
  }
 }
 for(const key of expected.keys())issues.push("Ontbreekt "+key);
 return {order:input.order,machine:input.machine,issues,productionReleased:false}
}
export function stats(totals,values,list,cfg){
 const sum=(a,f)=>mm(a.reduce((s,v)=>s+f(v),0));
 const actual=values.length===totals.length&&values.every(v=>Number.isFinite(v.actual))?sum(values,v=>v.actual):null;
 const estimate=sum(totals,v=>v.total);
 const ready=list.filter(r=>r.status==="Gereed").length;
 return {estimate,actual,variance:actual==null?null:mm(actual-estimate),ready,total:list.length,open:[...cfg.repairs??[],...cfg.punch??[]].filter(i=>!i.closed).length}
}
export function snapshot(cfg,k,unit,hash,actor){
 if(!actor.trim())throw Error("Naam ontbreekt");
 return {id:k.id,key:unit.key,mark:k.mark,hash,by:actor.trim(),time:new Date().toISOString()}
}