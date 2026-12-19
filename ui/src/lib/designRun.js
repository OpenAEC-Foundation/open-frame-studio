import {geometryKey} from "./openingFit.js";
import {leafNodes} from "./leafData.js";
import {layoutToRects} from "./layout.js";
const copy=a=>JSON.parse(JSON.stringify(a));
export function chain(axis,delta,mode){
 const total=axis.reduce((n,a)=>n+a.size,0),target=total+delta;
 let used=0,sum=0;
 return axis.map((a,j)=>{
  sum+=a.size;
  const end=j===axis.length-1?target:Math.round(mode==="equal"?target*(j+1)/axis.length:mode==="edges"?sum+delta/2:sum*target/total);
  const size=end-used;used=end;
  if(!Number.isFinite(size)||size<50)throw Error("Vak smaller dan 50 mm");
  return {...a,size}
 })
}
function raster(k){
 if(k.frame.shape?.shapeType!=="rectangular"||!k.layout&&k.grid.rows.length*k.grid.columns.length!==k.cells.length)throw Error("Alleen rechthoekige rasters");
 if(leafNodes(k.layout).some(n=>n.vulling?.hardware)||k.cells.some(c=>c.hardware?.length||c.hardwareSet&&!c.hardwareSet.autoSelected)||Object.keys(k.studio?.lockTemplates??{}).length)throw Error("Controleer handmatig beslag en mallen eerst")
}
export function resize(k,w,h,mode){
 raster(k);
 if(![w,h].every(v=>Number.isSafeInteger(v)&&v>0))throw Error("Gebruik hele mm");
 const a=copy(k);
 if(a.layout){
  if(mode!=="ratio")throw Error("Kies bij vrije indeling Verhoudingen behouden");
  const b=a.frame.frameWidth;
  const rects=layoutToRects(a.layout,{x:b,y:b,width:w-2*b,height:h-2*b},b);
  if(rects.leaves.some(({rect:r})=>Math.min(r.width,r.height)<50))throw Error("Vrij vak kleiner dan 50 mm")
 }
 a.grid.columns=chain(a.grid.columns,w-a.frame.outerWidth,mode);
 a.grid.rows=chain(a.grid.rows,h-a.frame.outerHeight,mode);
 Object.assign(a.frame,{outerWidth:w,outerHeight:h});
 (a.studio??={}).resolveHardware=true;
 return a
}
export function openingDraft(k,items,cfg){
 const margin=cfg.threshold;
 if(!Number.isFinite(margin)||margin<0||!k.studio?.ifcInstances?.length)throw Error("Meet eerst de IFC-sparingen en stel de voeg in");
 let draft;
 for(const [j,position] of k.studio.ifcInstances.entries()){
  const i=items.find(i=>i.id===k.id&&i.key===position.guid),fit=cfg.fits?.[position.guid],choice=cfg.units?.[position.guid]?.opening;
  if(!i||fit?.geometry!==geometryKey(i))throw Error("Meet alle posities opnieuw");
  const same=fit.shared&&fit.options?.length>1&&fit.options.every(o=>o.gaps?.length===4&&o.gaps.every((g,j)=>g===fit.gaps?.[j]));
  const option=choice?fit.options?.find(o=>String(o.id)===String(choice)):fit.shared&&!same?null:fit;
  if(option?.gaps?.length!==4||!option.gaps.every(Number.isFinite))throw Error("Kies eerst de juiste wand");
  const [l,r,t,b]=option.gaps,w=Math.round(i.width+l+r-2*margin),h=Math.round(i.height+t+b-2*margin);
  draft??=resize(k,w,h,"ratio");
  if(w!==draft.frame.outerWidth||h!==draft.frame.outerHeight)throw Error("Sparingen verschillen, splits het merk");
  const p=draft.studio.ifcInstances[j].placement,rad=p.orientation*Math.PI/180;
  p.x+=(margin-l)*Math.cos(rad);p.y+=(margin-l)*Math.sin(rad);p.z+=margin-b;
  if(!j)draft.placement={...p}
 }
 return draft
}
export function mirror(k){
 raster(k);
 const a=copy(k),n=k.grid.columns.length,f=a.frame;
 if(a.studio?.details||a.ornaments?.length||a.studio?.studyCurve?.length||a.extensions?.length||a.studio?.ornaments?.length)throw Error("Controleer asymmetrische randdetails en sierwerk handmatig");
 let order;
 if(a.layout){
  const leaves=leafNodes(a.layout);
  if(a.cells.length!==1&&a.cells.length!==leaves.length)throw Error("Controleer vakvolgorde");
  function flip(node){
   if(node.kind==="leaf"){
    const v=node.vulling;
    if(v.hingeSide==="links"||v.hingeSide==="rechts")v.hingeSide=v.hingeSide==="links"?"rechts":"links";
    return
   }
   if(node.direction==="row")node.children.reverse();
   node.children.forEach(c=>flip(c.node))
  }
  flip(a.layout);
  order=leafNodes(a.layout).map(v=>leaves.indexOf(v))
 }
 const index=j=>order?order[j]:j+n-1-2*(j%n);
 a.grid.columns=k.grid.columns.map((_,j)=>({...k.grid.columns[j===n-1?j:n-2-j],size:k.grid.columns[n-1-j].size}));
 if(!order||order.length===k.cells.length)a.cells=k.cells.map((_,j)=>copy(k.cells[index(j)]));
 a.studio??={};a.studio.cells={};a.studio.resolveHardware=true;
 (order??a.cells).forEach((_,j)=>{
  const c=a.cells[j]??{};
  const s=copy(k.studio?.cells?.[index(j)]??{});
  if(["left","right"].includes(c.openingDirection))c.openingDirection=c.openingDirection==="left"?"right":"left";
  if(s.hinge)s.hinge=s.hinge==="right"?"left":"right";
  else if(["left","right"].includes(c.openingDirection))s.hinge=c.openingDirection;
  a.studio.cells[j]=s
 });
 for(const key of ["Profile","Material"])[f["left"+key],f["right"+key]]=[f["right"+key],f["left"+key]];
 if(f.edges?.length>=2)[f.edges[0],f.edges[1]]=[f.edges[1],f.edges[0]];
 if(f.cornerJoints?.some(j=>JSON.stringify(j)!==JSON.stringify(f.cornerJoints[0])))throw Error("Ongelijke hoekverbindingen");
 return a
}
export function anchors(length,edge,pitch){
 if(![length,edge,pitch].every(Number.isFinite)||length<=2*edge||edge<0||pitch<1||length/pitch>10000)throw Error("Controleer hartafstand en rand");
 const n=Math.ceil((length-2*edge)/pitch);
 return Array.from({length:n+1},(_,i)=>+(edge+i*(length-2*edge)/n).toFixed(3))
}
export function nest(pieces,width,height,kerf){
 if(![width,height,kerf].every(Number.isFinite)||Math.min(width,height)<=0||kerf<0)throw Error("Controleer plaat en zaagsnede");
 const sheets=[];
 for(const p of [...pieces].sort((a,b)=>b.h-a.h||b.w-a.w)){
  if(!(p.w>0&&p.h>0&&p.w<=width&&p.h<=height))throw Error("Past niet op plaat · "+p.name);
  let sheet=sheets.find(s=>s.type===p.type&&(s.lines.some(l=>p.h<=l.h&&l.x+p.w<=width)||s.y+p.h<=height));
  if(!sheet){sheet={type:p.type,lines:[],y:0,parts:[],area:0};sheets.push(sheet)}
  let row=sheet.lines.find(l=>p.h<=l.h&&l.x+p.w<=width);
  if(!row){row={x:0,y:sheet.y,h:p.h};sheet.lines.push(row);sheet.y+=p.h+kerf}
  sheet.parts.push({...p,x:row.x,y:row.y});row.x+=p.w+kerf;sheet.area+=p.w*p.h
 }
 return sheets
}
export function rebate({crossSection:p,width:w,depth:h}){
 if(p?.length!==6||!p.every(([x,y],j)=>x===p[(j+1)%6][0]||y===p[(j+1)%6][1]))return null;
 const inner=p.filter(([x,y])=>x>0&&x<w&&y>0&&y<h);
 if(inner.length!==1||!p.some(([x,y])=>x===0&&y===0)||!p.some(([x,y])=>x===0&&y===h))return null;
 const [x,y]=inner[0],inside=p.some(([x,y])=>x===w&&y===0);
 return {width:inside?h-y:y,depth:w-x,position:inside?"binnen":"buiten",sponningType:inside?"binnensponning":"buitensponning"}
}
export function volume(cuts){
 let gross=0,net=0,unknown=0;
 for(const p of cuts){
  const m=p.profileName?.match(/(\d+(?:[.,]\d+)?)\s*[x×]\s*(\d+(?:[.,]\d+)?)/i);
  if(!m||!(p.grossLengthMm>=p.netLengthMm&&p.netLengthMm>0)){unknown++;continue}
  const a=Number(m[1].replace(",","."))*Number(m[2].replace(",","."))*p.quantity/1e9;
  gross+=a*p.grossLengthMm;net+=a*p.netLengthMm
 }
 return {gross,net,unknown}
}
