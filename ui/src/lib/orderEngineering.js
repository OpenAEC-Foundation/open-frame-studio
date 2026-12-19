import {aansluitDoorsnede,aansluitSvg,edgeFields} from "./aansluitDoorsnede.js";
import {beadModels} from "./woodGlazing.js";
import {arrangement} from "./orderControl.js";
export function junctions(k,g,profiles){
 if(!g)return [];
 return ["Linkerstijl","Rechterstijl","Bovendorpel","Onderdorpel"].flatMap((side,i)=>
  edgeFields(k.frame,g.cellRects??[],i,g.dts).map(field=>{
   const part=aansluitDoorsnede(k,i,{field,profiles,dts:g.dts});
   const title=k.mark+" · "+side+" · vak "+(field.cellIndex+1);
   const rows=part.legend.map(x=>[x.n,x.detail||x.kind].join(" · "));
   return {title,notes:part.notes,svg:aansluitSvg(part,{title,rows,outside:"Buiten"})}
  }))
}
export function assemblyParts(frames,turn,gap,width){
 if(!Number.isFinite(width)||width<20||width>600)throw Error("Controleer de koppelbreedte");
 const entries=arrangement(frames,turn,gap),joins=[];
 const rad=Math.PI/180,vec=a=>[Math.cos(a*rad),Math.sin(a*rad)];
 const add=([x,y],a,l)=>[x+l*vec(a)[0],y+l*vec(a)[1]];
 let at=[0,0];
 for(const [j,e] of entries.entries()){
  [e.x,e.y]=at;
  const f=frames[j].frame,next=frames[j+1]?.frame;
  if(!next)break;
  const angle=e.angle,t=angle+turn;
  const setback=width/2+Math.max(f.frameDepth,next.frameDepth)*Math.max(0,Math.tan(turn*rad/2));
  const start=add(at,angle,f.outerWidth+gap),centre=add(start,angle,setback),end=add(centre,t,setback);
  const footprint=[start,centre,end,add(end,t+90,next.frameDepth),add(start,angle+90,f.frameDepth)];
  const length=Math.min(f.outerHeight,next.outerHeight);
  joins.push({label:turn?"Hoekstijl":"Koppelprofiel",angle:turn,length,footprint,width,gap});
  at=add(end,t,gap)
 }
 return {entries,joins}
}
export const partNotes={schematic:"Schematisch profiel",noWall:"Wand ontbreekt",negge:"Negge controleren",noFixed:"Vulling controleren",glazingSize:"Glasoplegging",glassConflict:"Glasconflict",insulation:"Isolatie",noSeat:"Oplegging",rebateConflict:"Muursponning"};
export function sillAdvice(k){
 const f=k.frame,doors=k.cells.filter(c=>c.panelType==="door");
 if(!doors.length||!f.material?.wood||k.interior||k.layout||f.frameWidth!==67||f.frameDepth!==114||f.shape.shapeType!=="rectangular"||f.sill||f.jointsConfigured||f.bottomProfile||f.bottomMaterial||f.edges?.[3]?.customRebate||f.edges?.[3]?.dtsArticle)return null;
 if(doors.every(c=>c.openingDirection==="inward"))return {id:"464400",label:"DTS BI51 · 464410 / 464414 / 464411"};
 if(doors.every(c=>c.openingDirection==="outward"))return {id:"464405",label:"DTS BU67 · 464420 / 464425 / 464421"};
 return null
}
export function planWork(k,production,g){
 const result=[];
 for(const [i,c] of k.cells.entries()){
  const kind=c.panelType;
  const specs=(production?.hardwareList??[]).filter(r=>r.cellIndex===i);
  const steps=kind==="fixed_glass"?["Glasoplegging","Glaslatten"]:kind==="ventilation"?["Roosteropening","Rooster bevestigen"]:kind==="panel"?["Paneelsponning"]:kind==="door"?["Scharnierzijde","Slotkast en voorplaat","Sluitkom","Kruk en cilinder"]:["Vleugelsponning","Beslaggroef","Sluitpunten"];
  const rect=g?.cellRects?.find(r=>r.cellIndex===i)?.rect;
  let lock;
  try{lock=lockPlan(k,g,i)}catch(e){lock={issue:e.message}}
  result.push({lock,vak:i+1,kind,width:Math.round(rect?.width||0),height:Math.round(rect?.height||0),steps,hardware:specs.map(r=>r.component+" × "+r.quantity)})
 }
 return result
}
export function profileChecks(k,g){
 const issues=[];
 if(g?.dts?.issue)issues.push(g.dts.issue);
 for(const [i,c] of k.cells.entries()){
  const r=g?.cellRects?.find(v=>v.cellIndex===i)?.rect;
  try{lockPlan(k,g,i)}catch(e){issues.push("Vak "+(i+1)+" · "+e.message)}
  if(!r||!(r.width>0&&r.height>0))issues.push("Vak "+(i+1)+" · dagmaat ontbreekt");
  if(c.sashProfile&&r&&2*c.sashWidth>=Math.min(r.width,r.height))issues.push("Vak "+(i+1)+" · vleugelprofiel te breed");
  if(c.glaslat&&(!(c.glaslat.widthMm>0&&c.glaslat.heightMm>0)||c.glaslat.widthMm+(c.glazing?.thicknessMm||0)>(c.sashProfile?c.sashDepth:k.frame.frameDepth)))issues.push("Vak "+(i+1)+" · glaslat en glas passen niet in de profieldiepte")
 }
 return issues
}
// Prefer the actual seat reported by the geometry engine, never infer from the glass name.
export function beadAdvice(k,g,vent=false){
 if(!k.frame.material?.wood||k.interior||k.layout||g?.dts||!k.cells.every(c=>c.panelType==="fixed_glass"))return [];
 const plan=[];
 for(let side=0;side<4;side++){
  const fields=edgeFields(k.frame,g?.cellRects??[],side);
  if(!fields.length||fields.some(c=>!c.fit))return [];
  const outside=fields[0].fit.beadPosition==="buiten";
  const available=Math.min(...fields.map(({fit:f})=>f.rebateDepth-f.glassThickness-2*f.sealThickness));
  if(!Number.isFinite(available)||fields.some(({fit:f})=>f.beadPosition!==fields[0].fit.beadPosition))return [];
  let bead=available>=17?"straight":"slope";
  if(outside&&side===3){
   const nose=Object.keys(beadModels).find(n=>n.startsWith("nose")&&beadModels[n].width>=available);
   if(!nose)return [];
   bead=vent?"vent":nose
  }
  if(available<(outside?15:13)||(!beadModels[bead].rise&&beadModels[bead].width>available))return [];
  plan.push({side,bead,label:beadModels[bead].label,available:Math.round(available*10)/10})
 }
 return plan
}

// The supplied template uses a common elevation datum for each paired lock and keep.
// Store the original data, and re-evaluate it against the current leaf on every use.
export function lockPlan(k,g,index,template=k.studio?.lockTemplates?.[index]){
 const c=k.cells[index],lock=c?.hardwareSet?.locking;
 if(lock?.lockType!=="multi_point"){
  if(template)throw Error("Mal zonder bijbehorende meerpuntsluiting");
  return null
 }
 const leaf=g?.cellRects?.find(r=>r.cellIndex===index);
 const height=(leaf?.openingBounds??leaf?.rect)?.height;
 const hand=k.studio?.cells?.[index]?.hinge;
 if(!template||!template.article?.trim()||!template.revision?.trim())throw Error("Ordermal en revisie ontbreken");
 if(c.panelType!=="door"||!["left","right"].includes(hand)||hand!==template.hinge||!["inward","outward"].includes(c.openingDirection)||template.direction!==c.openingDirection)throw Error("Controleer deur en scharnierkant");
 if(!(height>0)||Math.abs(template.referenceHeight-height)>.5||!Number.isFinite(template.referenceHeight))throw Error("Referentiehoogte wijkt af");
 if(!Array.isArray(template.points)||template.points.length!==lock.lockingPoints||template.points.length<3||template.points.length>20)throw Error("Aantal sluitpunten wijkt af");
 const ops=[];
 for(const point of template.points){
  for(const part of ["slot","kom"]){
   const cut=point[part];
   if(!cut||![cut.width,cut.length,cut.depth].every(n=>Number.isFinite(n)&&n>0)||!Number.isFinite(point.z)||!Number.isFinite(cut.offset))throw Error("Onvolledige freesmaat");
   const z=point.z+cut.offset,from=z-cut.length/2,to=z+cut.length/2;
   if(from<0||to>height||ops.some(r=>r.part===part&&r.from<to&&from<r.to))throw Error("Freesvlak buiten referentie of overlap");
   ops.push({part,side:hand==="left"?"rechts":"links",z,from,to,width:cut.width,depth:cut.depth})
  }
 }
 const drills=template.drills??[];
 if(!Array.isArray(drills)||drills.length>128||drills.length&&!(k.frame?.frameDepth>0))throw Error("Controleer de boorlijst");
 const holes=[];
 for(const d of drills){
  if(!["slot","kom"].includes(d?.part)||![d.z,d.diameter,d.depth,d.y].every(Number.isFinite)||d.diameter<=0||d.depth<=0||d.z<d.diameter/2||d.z+d.diameter/2>height||d.y<d.diameter/2||d.y+d.diameter/2>k.frame.frameDepth)throw Error("Boring buiten referentie of ongeldig");
  if(holes.some(a=>a.part===d.part&&Math.hypot(a.z-d.z,a.y-d.y)<(a.diameter+d.diameter)/2))throw Error("Overlappende schroefboringen");
  holes.push({...d,side:hand==="left"?"rechts":"links"})
 }
 return {article:template.article,revision:template.revision,referenceHeight:height,datum:"onderzijde vakopening",operations:ops,drills:holes,productionReleased:false}
}
