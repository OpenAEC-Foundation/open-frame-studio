import {leafData} from "./leafData.js";
import {motionJobs,reviewRows} from "./motionReview.js";
import {splitInstances} from "./projectOps.js";
import {linkCurrent} from "./scheduleLinks.js";
import {count,mm,bill} from "./contourDesk.js";
export const defaults={labour:0,machine:0,waste:0,margin:0,lead:0,company:"",paper:"A4",prefix:"K",rates:[],stock:[],prices:[],references:{}};
export function standard(a={}){
 const b={...defaults,...a};
 for(const key of ["labour","machine","waste","margin","lead"])if(!Number.isFinite(b[key])||b[key]<0||b[key]>1e5)throw Error("Controleer tarieven en levertijd");
 if(!Array.isArray(b.rates)||b.rates.some(r=>r.discountPct!=null&&(!Number.isFinite(r.discountPct)||r.discountPct<0||r.discountPct>100)))throw Error("Controleer de korting");
 if(!b.references||typeof b.references!=="object"||Array.isArray(b.references)||Object.values(b.references).some(r=>!r||typeof (r.article??"")!=="string"||typeof (r.location??"")!=="string")||!["A3","A4"].includes(b.paper)||typeof b.company!=="string"||typeof b.prefix!=="string"||!Array.isArray(b.rates))throw Error("Ongeldige bedrijfsgegevens");
 return b
}
export function schedule(plan,frames,settings,lead){
 const end=new Map(),rows=[];
 for(const [index,job] of (plan?.jobs??[]).entries()){
  const k=frames[index];if(k.mark!==job.kozijnMark)throw Error("Planning is verouderd");
  let day=lead;
  for(const phase of job.phases){
   const cfg=settings[phase.name]??{hours:8},machine=cfg.machine?.trim()||phase.name;
   if(!(cfg.hours>0))throw Error("Controleer dagcapaciteit");
   const start=Math.max(day,end.get(machine)??0);
   day=start+phase.estimatedHours*count(k)/cfg.hours;
   end.set(machine,day);
   rows.push({id:k.id,mark:k.mark,phase:phase.name,machine,start:mm(start),end:mm(day),hours:phase.estimatedHours*count(k)})
  }
 }
 return rows
}
export function budget(k,parts,totals,schedule,rules){
 const a=standard(rules),row=totals.find(r=>r.id===k.id);
 const hours=schedule.filter(p=>p.id===k.id).reduce((s,p)=>s+p.hours,0);
 const material=bill(parts,a.rates,count(k)),missing=material.filter(p=>!p.rate).map(p=>p.role);
 const net=material.reduce((s,p)=>s+(p.total??0),0);
 const cost=missing.length||!material.length?null:mm(net*(1+a.waste/100)+hours*(a.labour+a.machine));
 return {hours:mm(hours),net:mm(net),missing,cost,sale:cost===null?null:mm(cost*(1+a.margin/100)),actual:mm(row.actual+row.hours*a.labour)}
}
export function products(rows){
 return rows.flatMap(({k,production:p})=>[
  ...Object.entries(k.studio?.vents??{}).filter(([i])=>k.cells[i]?.panelType==="ventilation").map(([,v])=>({type:"Ventilatie",article:v.article+" · "+v.flow+" dm³/s",qty:count(k)})),
  ...p.cutList.map(o=>({type:"Hout / profiel",article:o.material+" · "+o.profileName+" · "+Math.ceil(o.grossLengthMm)+" mm",qty:o.quantity*count(k)})),
  ...p.glassList.map(o=>({type:"Glas",article:o.glassType+" "+o.widthMm+" × "+o.heightMm+" × "+o.thicknessMm+" "+JSON.stringify(o.cutContour??""),qty:o.quantity*count(k)})),
  ...p.hardwareList.map(o=>({type:"Beslag",article:o.component+" "+o.description,qty:o.quantity*count(k)}))
 ]).reduce((map,p)=>{
  const key=p.type+" "+p.article;
  map.set(key,{...p,key,qty:p.qty+(map.get(key)?.qty??0)});return map
 },new Map())
}
export function positions(items,units,prefix){
 const sorted=items.map(i=>({...i,house:units[i.key]?.house||"",face:units[i.key]?.face||String(Math.round(i.placement.orientation))})).sort((a,b)=>
 [a.house,a.level,a.face].join("/").localeCompare([b.house,b.level,b.face].join("/"),"nl",{numeric:true})||a.placement.z-b.placement.z||a.placement.x-b.placement.x||a.placement.y-b.placement.y);
 return sorted.map((i,n)=>({...i,code:[prefix,i.house,i.level,i.face,String(n+1).padStart(3,"0")].filter(Boolean).join("-")}))
}
export function elevation(items,cache){
 if(!items.length)return null;
 const theta=items[0].placement.orientation*Math.PI/180;
 const boxes=items.map(i=>({...i,x:i.placement.x*Math.cos(theta)+i.placement.y*Math.sin(theta),y:-i.placement.z-i.height,parts:cache[i.id]}));
 const x=Math.min(...boxes.map(b=>b.x)),y=Math.min(...boxes.map(b=>b.y));
 const w=Math.max(...boxes.map(b=>b.x+b.width))-x,h=Math.max(...boxes.map(b=>b.y+b.height))-y;
 return {boxes,view:[x-200,y-300,w+400,h+600].join(" "),w,h}
}
export function validateRelease(k,cache,issues,cfg){
 const list=[...issues.failures];
 if(cfg.motionReport){
  const jobs=motionJobs(splitInstances([k]),[k],cache);
  for(const r of reviewRows(jobs,cfg.motionReport,cfg.modelDigest)){
   const issue=r.issue??(r.unknown?"Draairichting niet bevestigd":r.hits.length?"Mogelijk contact bij "+r.hits[0].angle+"°":null);
   if(issue&&(r.spec||r.issue?.includes("koppeling")))list.push("Draaiproef · "+r.key+" · vak "+(r.cell+1)+" · "+issue)
  }
 }
 if(k.studio?.scanReview&&cfg.scanChecks?.[k.id]?.hash!==cache["hash"+k.id])list.push("Controle van de onderlegger ontbreekt");
 if(cfg.repairs?.some(r=>r.id===k.id&&!r.closed))list.push("Open herstelwerk");
 if(cfg.punch?.some(r=>r.id===k.id&&!r.closed))list.push("Open restpunten");
 const linked=cfg.sheetLinks?.[k.id];
 if(linked&&!linkCurrent(linked,k))list.push("Gekoppelde kozijnstaat controleren");
 for(const [i,c] of (leafData(k)??[]).entries()){
  if(["door","turn","turn_tilt"].includes(c.panelType)&&(!["inward","outward"].includes(c.openingDirection)||!["left","right"].includes(c.hinge??k.studio?.cells?.[i]?.hinge)))list.push("Vak "+(i+1)+" · scharnierkant of draairichting ontbreekt");
 }
 const positions=k.studio?.ifcInstances?.length?k.studio.ifcInstances.map(i=>i.guid):[k.id];
 for(const guid of positions){
  const check=cfg.units[guid]?.checks?.at(-1);
  if(!check?.review||check.design!==cache["hash"+k.id])list.push("Actuele kwaliteitscontrole ontbreekt · "+guid);
 }
 if(cfg.company&&issues.hardware){
  for(const p of issues.hardware){
   const ref=cfg.company.references?.[p.component];
   if(p.pending||!ref?.article?.trim()||!ref?.location?.trim())list.push("Vak "+(p.cellIndex+1)+" · beslag en montage controleren · "+p.component)
  }
 }else if(issues.hardware?.length)list.push("Beslagbibliotheek ontbreekt");
 if(!cache["hash"+k.id])list.push("Ontwerp onbekend");
 return list
}
export function approvalKey(k,cache,cfg){
 const ids=k.studio?.ifcInstances?.map(i=>i.guid)??[k.id];
 const report=cfg.motionReport;
 const motion=report?.rows?.some(r=>r.id===k.id)?[report.time,report.digest,cfg.modelDigest]:[];
 return JSON.stringify([k.mark,cache["hash"+k.id],cfg.scanChecks?.[k.id],cfg.sheetLinks?.[k.id],cfg.repairs?.filter(r=>r.id===k.id),cfg.punch?.filter(r=>r.id===k.id),cfg.company?.references,cfg.glass?.[k.id],cfg.threshold,...motion,ids.map(id=>[id,cfg.units[id]?.checks?.at(-1)?.time,cfg.units[id]?.opening,cfg.fits?.[id]?.geometry,cfg.fits?.[id]?.gaps])])
}
export function pathData(p){return p?.length?"M"+p.map(([x,y])=>Number(x)+" "+Number(y)).join("L")+"Z":""}
export function projectWarnings(frames){
 const seen=new Set(),guids=new Set(),out=[];
 for(const k of frames){
  const mark=k.mark?.trim().toLowerCase();
  if(!mark||seen.has(mark))out.push((k.mark||"—")+" · leeg of dubbel merk");
  seen.add(mark);
  if(!(k.frame.outerWidth>2*k.frame.frameWidth&&k.frame.outerHeight>2*k.frame.frameWidth))out.push(k.mark+" · controleer dagmaat");
  for(const i of k.studio?.ifcInstances??[]){
   if(!i.guid||guids.has(i.guid))out.push(k.mark+" · ontbrekende of dubbele IFC-identiteit");guids.add(i.guid)
  }
 }
 return out
}

export function arrangement(frames,turn,gap){
 if(!Number.isFinite(gap)||gap<0||!Number.isFinite(turn)||Math.abs(turn)>135)throw Error("Controleer koppelhoek en afstand");
 let x=0,y=0;
 return frames.map((k,index)=>{
  const angle=index*turn,a=angle*Math.PI/180;
  const entry={id:k.id,x:Math.round(x),y:Math.round(y),angle};
  x+=Math.cos(a)*(k.frame.outerWidth+gap);y+=Math.sin(a)*(k.frame.outerWidth+gap);
  return entry
 })
}
export function ironmongery(rows){
 return rows.flatMap(({k,production:p})=>{
  const result=p.hardwareList.map(r=>({...r,mark:k.mark,quantity:r.quantity*count(k)}));
  k.cells.forEach((c,j)=>{
   if(["fixed_glass","ventilation","panel"].includes(c.panelType)||result.some(r=>r.cellIndex===j))return;
   result.push({mark:k.mark,cellIndex:j,component:"Set "+c.panelType,description:"Beslag ontbreekt · "+(c.openingDirection??"richting controleren"),quantity:count(k),pending:true})
  });
  return result
 })
}
