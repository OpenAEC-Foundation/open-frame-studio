import {count,mm} from "./contourDesk.js";

export function splitInstances(frames){
 return frames.flatMap(k=>(k.studio?.ifcInstances?.length?k.studio.ifcInstances:[{guid:k.id,placement:k.placement,level:""}]).map(i=>({
  key:i.guid,componentGuids:i.componentGuids??[],id:k.id,mark:k.mark,level:i.level,placement:i.placement,width:k.frame.outerWidth,height:k.frame.outerHeight,depth:k.frame.frameDepth
 })));
}
export function assemblyOrder(items,units){
 const order=s=>[s.house,s.face].join(" · ");
 return items.map(i=>({...i,...units[i.key]})).sort((a,b)=>
  (a.sequence??1e6)-(b.sequence??1e6)||order(a).localeCompare(order(b),"nl",{numeric:true})||
  a.placement.z-b.placement.z||a.placement.x-b.placement.x||a.placement.y-b.placement.y);
}
export function rackIssues(item,limits){
 const issues=[];
 for(const [key,label,dimension,unit] of [["height","Hoogte","height","mm"],["width","Breedte","width","mm"],["depth","Diepte","depth","mm"],["mass","Massa","kg","kg"]]){
  const n=item[key],max=limits[dimension];
  if(!Number.isFinite(n)||n<=0)issues.push(label+" ontbreekt");
  else if(n>max)issues.push(label+" "+Math.ceil(n)+" "+unit+" · "+Math.ceil(n-max)+" "+unit+" boven grens")
 }
 return issues
}
// Last on, first off. Do not assign units of unknown mass to a rack.
export function racks(order,{width,height,depth,kg,spacing}){
 if(![width,height,depth,kg].every(n=>Number.isFinite(n)&&n>0)||!Number.isFinite(spacing)||spacing<0)throw Error("Controleer bokmaten en draagvermogen");
 const result=[],hold=[];
 for(const item of order){
  if(rackIssues(item,{width,height,depth,kg}).length){hold.push(item);continue}
  let rack=result.at(-1);
  if(!rack||rack.used+spacing+item.depth>depth||rack.mass+item.mass>kg){
   rack={nr:result.length+1,used:0,mass:0,load:[]};result.push(rack)
  }
  rack.used+=(rack.load.length?spacing:0)+item.depth;
  rack.mass+=item.mass;rack.load.unshift(item);
 }
 return {result,hold};
}
export function swing({leaf,angle,hinge,obstacles=[],thickness=0}){
 if(![leaf,angle,thickness].every(Number.isFinite)||leaf<=0||angle<0||angle>180||thickness<0)throw Error("Controleer vleugel en hoek");
 if(obstacles.some(o=>![o.x,o.y,o.r].every(Number.isFinite)||o.r<0))throw Error("Controleer obstakel");
 const sign=hinge==="rechts"?-1:1,origin=sign<0?leaf:0;
 const radians=angle*Math.PI/180;
 const end=[origin+sign*leaf*Math.cos(radians),leaf*Math.sin(radians)];
 // Minimum distance to the entire swept sector, including both boundary rays.
 const clashes=obstacles.filter(({x,y,r})=>{
  const u=(x-origin)*sign,theta=Math.atan2(y,u);
  const a=theta>=0&&theta<=radians?theta:(u>u*Math.cos(radians)+y*Math.sin(radians)?0:radians);
  const along=Math.min(leaf,Math.max(0,u*Math.cos(a)+y*Math.sin(a)));
  return Math.hypot(u-Math.cos(a)*along,y-Math.sin(a)*along)<=r+thickness/2;
 });
 return {origin,end,clashes};
}
export function hardware(options,kind,width,height,mass,security=""){
 if(!(width>0&&height>0&&mass>0))return [];
 return options.filter(o=>(!security.trim()||o.security?.trim().toLowerCase()===security.trim().toLowerCase())&&o.kind===kind&&o.minW<=width&&o.maxW>=width&&o.minH<=height&&o.maxH>=height&&o.maxKg>=mass&&o.source?.trim()).sort((a,b)=>a.price-b.price);
}
export function renovation(values){
 if(values.length!==8||values.some(n=>!Number.isFinite(n)||n<=0))return null;
 const widths=values.slice(0,3),heights=values.slice(3,6);
 return {width:Math.min(...widths),height:Math.min(...heights),diffW:Math.max(...widths)-Math.min(...widths),diffH:Math.max(...heights)-Math.min(...heights),diagonal:Math.abs(values[6]-values[7])};
}
export function optimise(rows,stock,kerf,remnants){
 if(!Number.isFinite(kerf)||!(stock>0)||!(kerf>=0)||!Number.isFinite(stock+kerf))throw Error("Controleer zaaglengte en zaagsnede");
 const needs=[],hold=[];
 for(const {k,production} of rows){
  if(!production?.cutList?.length){hold.push(k.mark);continue}
  for(const p of production.cutList){
   const n=p.quantity*count(k);
   if(!(p.grossLengthMm>0)||!p.profileName||!p.material||!Number.isSafeInteger(n)||n<1||p.productionIssue||p.productionReady===false||p.miterLeftDeg!==90||p.miterRightDeg!==90){
    hold.push(p.pieceId);continue
   }
   if(n+needs.length>20000)throw Error("Splits de order in kleinere partijen");
   for(let i=0;i<n;i++)needs.push({article:p.material+" · "+p.profileName,length:Math.ceil(p.grossLengthMm),code:p.pieceId});
  }
 }
 const bars=remnants.map(r=>({...r,remaining:r.length,cuts:[],reused:true}));
 for(const piece of needs.sort((a,b)=>b.length-a.length)){
  const use=piece.length+kerf;
  let bar;
  for(const b of bars){
   if(b.article===piece.article&&b.remaining>=use&&(!bar||b.remaining<bar.remaining))bar=b;
  }
  if(!bar){
   if(use>stock){hold.push(piece.code);continue}
   bar={article:piece.article,length:stock,remaining:stock,cuts:[]};bars.push(bar)
  }
  bar.remaining-=use;bar.cuts.push(piece);
 }
 return {bars:bars.filter(b=>b.cuts.length),hold,articles:[...new Set(needs.map(p=>p.article))]};
}
export function capacity(frames,plan,settings){
 const machines=new Map();
 for(const [i,job] of (plan?.jobs||[]).entries()){
  const k=frames[i];if(!k||k.mark!==job.kozijnMark)throw Error("Planning verschilt van project");
  for(const phase of job.phases){
   const config=settings[phase.name]??{};
   const name=config.machine?.trim()||phase.name;
   const cell=machines.get(name)??{name,hours:0,days:null,phases:new Set(),available:config.hours??8};
   if(cell.available!==(config.hours??8)||cell.available<=0)throw Error("Gebruik één dagcapaciteit per machine");
   cell.hours+=phase.estimatedHours*count(k);cell.days=Math.ceil(cell.hours/cell.available);
   cell.phases.add(phase.name);machines.set(name,cell)
  }
 }
 return [...machines.values()];
}
export function costs(frames,estimates,units,options={}){
 return frames.map((k,i)=>{
  const price=estimates[i]?.totalCost;
  if(!Number.isFinite(price))throw Error("Geen kostprijs voor "+k.mark);
  const work=k.studio?.floorLog??[];
  const actual=splitInstances([k]).reduce((n,u)=>n+(units[u.key]?.spent??0),0);
  const qty=count(k),extra=options[k.id]?.extra??0;
  return {id:k.id,mark:k.mark,qty,width:k.frame.outerWidth,height:k.frame.outerHeight,unit:mm(price+extra),total:mm((price+extra)*qty),hours:mm(work.reduce((n,r)=>n+r.minutes,0)/60),actual:mm(actual)};
 });
}
export function changeOrder(was,now){
 const a=new Map(was.map(v=>[v.id,v])),b=new Map(now.map(v=>[v.id,v]));
 return [...new Set([...a.keys(),...b.keys()])].map(id=>{
  const old=a.get(id),item=b.get(id);
  const changes=["mark","qty","width","height","unit","design"].filter(key=>old?.[key]!==item?.[key]);
  return {id,mark:(item??old).mark,change:!old?"Nieuw":!item?"Vervallen":changes.length?"Gewijzigd":"Gelijk",changes,was:old?.total??0,now:item?.total??0,delta:mm((item?.total??0)-(old?.total??0))};
 });
}
export function offers(list,qty){
 return list.filter(r=>r.supplier&&Number.isFinite(r.price)&&Number.isFinite(r.freight)&&r.price>=0&&r.freight>=0).map(r=>({...r,total:mm(qty*r.price+r.freight)})).sort((a,b)=>a.total-b.total);
}
export function erp(rows,columns,sep){
 const quote=v=>{let s=String(v??"");if(typeof v==="string"&&/^\s*[=+@-]/.test(s))s="'"+s;return '"'+s.replaceAll('"','""')+'"'};
 return "\uFEFF"+[columns.map(c=>c.title),...rows.map(r=>columns.map(c=>r[c.key]))].map(row=>row.map(quote).join(sep)).join("\r\n");
}