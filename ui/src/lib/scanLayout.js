// All geometry is in the outside elevation. Pixels are used for evidence only.
// A split stores its centre from the outside left/top in millimetres.
export const fills={glas:"Vast glas",draai:"Draairaam",draaikiep:"Draaikiep",valraam:"Kiepraam",uitzet:"Uitzetraam",deur:"Deur"};
export const lateral=kind=>["draai","draaikiep","deur"].includes(kind);

function stripes(rect,vertical,pixel,scale){
 const lo=vertical?rect.x:rect.y,length=vertical?rect.w:rect.h;
 const start=vertical?rect.y:rect.x,span=vertical?rect.h:rect.w;
 const margin=Math.max(6,Math.ceil(135/scale)),end=Math.floor(start+span*.92);
 const from=Math.ceil(start+span*.08);
 const bands=[];
 if(end-from<8)return [];
 for(let p=Math.ceil(lo+margin);p<=lo+length-margin;p++){
  let hit=0,run=0,gap=0;
  for(let q=from;q<=end;q++){
   if(vertical?pixel(p,q):pixel(q,p)){hit++;run=0}
   else gap=Math.max(gap,++run);
  }
  if(hit/(end-from+1)<.84||gap>Math.max(4,span*.1))continue;
  const last=bands.at(-1);
  if(last&&p<=last.end+2)last.end=p;
  else bands.push({start:p,end:p});
 }
 const bars=[];
 for(let n=0;n<bands.length;n++){
  const band=bands[n],next=bands[n+1];
  const a=(band.start+band.end)/2,b=next?(next.start+next.end)/2:Infinity;
  // A pair of strokes is one profile. A single line represents its axis.
  if((b-a)*scale<=115){bars.push((a+b)/2);n++}
  else bars.push(a);
 }
 return bars
}

function arm(pixel,x0,y0,x1,y1){
 const dx=x1-x0,dy=y1-y0,len=Math.hypot(dx,dy);
 const steps=Math.max(12,Math.min(450,Math.floor(len)));
 let hits=0,run=0,breaks=0,worst=0;
 for(let j=0;j<steps;j++){
  const t=.06+.88*j/steps,x=x0+dx*t,y=y0+dy*t;
  let found=false;
  const ix=Math.round(x),iy=Math.round(y),flat=Math.abs(dx)>Math.abs(dy);
  for(let s=-2;s<=2&&!found;s++)found=flat?pixel(ix,iy+s):pixel(ix+s,iy);
  if(found){if(run>=2)breaks++;run=0;hits++}
  else {worst=Math.max(worst,++run);if(worst>.27*steps)break}
 }
 return {score:hits/steps,breaks,worst:worst/steps}
}
function triangle(r,pixel,axis,sign){
 const cx=r.x+r.w/2,cy=r.y+r.h/2;
 let best={score:0};
 // Fit both diagonals together. Tolerate a symbol drawn in the sash or the glass.
 const xs=Math.min(48,Math.ceil(r.w*.14)),ys=Math.min(48,Math.ceil(r.h*.14));
 for(let nx=-1;nx<=xs;nx++)for(let ny=-1;ny<=ys;ny++){
  const dx=r.w*(nx<0?.36:.49-.28*nx/xs),dy=r.h*(ny<0?.36:.49-.28*ny/ys);
  const a=axis==="x"?arm(pixel,cx+sign*dx,cy,cx-sign*dx,cy-dy):arm(pixel,cx,cy+sign*dy,cx-dx,cy-sign*dy);
  if(a.score<.38||a.worst>.27)continue;
  const b=axis==="x"?arm(pixel,cx+sign*dx,cy,cx-sign*dx,cy+dy):arm(pixel,cx,cy+sign*dy,cx+dx,cy-sign*dy);
  if(b.worst>.27)continue;
  const score=Math.min(a.score,b.score);
  if(score===1)return {score,dashes:0,solid:true};
  if(score>best.score)best={score,dashes:a.breaks+b.breaks,solid:score>=.92&&a.breaks+b.breaks<2};
 }
 return best
}
function symbol(rect,pixel){
 const cell={...rect,kind:"glas",hinge:"",sense:"",reason:"Geen draaisymbool"};
 if(Math.min(rect.w,rect.h)<30)return {...cell,reason:"Te weinig pixels"};
 // Avoid template fitting for clear glazing with only a few specks.
 let ink=0;
 for(let y=Math.ceil(rect.y+rect.h*.08);y<rect.y+rect.h*.92&&ink<12;y++)
  for(let x=Math.ceil(rect.x+rect.w*.08);x<rect.x+rect.w*.92&&ink<12;x++)
   if(pixel(x,y))ink++;
 if(ink<12)return cell;
 const left=triangle(rect,pixel,"x",1),right=triangle(rect,pixel,"x",-1);
 const tilt=triangle(rect,pixel,"y",-1),top=triangle(rect,pixel,"y",1);
 const side=left.score>right.score?left:right;
 const up=tilt.score>top.score?tilt:top;
 const valid=t=>t.score>=.48&&(t.solid||t.dashes>=2||t.score>.78);
 if((valid(side)&&Math.abs(left.score-right.score)<.12)||(valid(up)&&Math.abs(tilt.score-top.score)<.12)){
  return {...cell,kind:"",reason:"Tegengestelde symbolen"}
 }
 if(valid(side)){
  cell.kind=valid(tilt)?"draaikiep":"draai";
  cell.hinge=side===left?"links":"rechts";
 }else if(valid(up))cell.kind=up===tilt?"valraam":"uitzet";
 else {
  // A compact annotation (e.g. a question mark) is not evidence of fixed glass.
  let middle=0,other=0;
  for(let y=Math.ceil(rect.y+.1*rect.h);y<rect.y+.9*rect.h;y++){
   for(let x=Math.ceil(rect.x+.1*rect.w);x<rect.x+.9*rect.w;x++){
    if(!pixel(x,y))continue;
    if(Math.abs(x-rect.x-rect.w/2)<.22*rect.w&&Math.abs(y-rect.y-rect.h/2)<.2*rect.h)middle++;
    else other++
   }
  }
  if(middle>=12&&middle>other*2)return {...cell,kind:"",reason:"Markering in vak · controleer type en richting"};
  return Math.max(side.score,up.score)>.3?{...cell,reason:"Onvolledige lijnen"}:cell
 }
 const evidence=valid(side)?side:up;
 cell.sense=evidence.solid?"buiten":evidence.dashes>=2?"binnen":"";
 cell.reason=evidence.solid?"Doorgetrokken":cell.sense?"Onderbroken":"Lijnstijl onzeker";
 return cell
}
// Use the nearest continuous profile edge for each side of the light.
// A divider contributes half its width, the outer frame its full width.
function opening(r,pixel,scale){
 function inset(vertical,reverse){
  const origin=vertical?r.x:r.y,span=vertical?r.w:r.h;
  const start=vertical?r.y:r.x,len=vertical?r.h:r.w;
  let last=0;
  for(let i=1;i<=Math.min(span*.24,130/scale);i++){
   const p=Math.round(origin+(reverse?span-i:i));
   let hits=0;
   for(let j=0;j<40;j++){
    const q=Math.round(start+len*(.2+.6*j/40));
    if(vertical?pixel(p,q):pixel(q,p))hits++
   }
   if(hits>=36)last=i
  }
  return last
 }
 const l=inset(true,false),t=inset(false,false);
 return {x:r.x+l,y:r.y+t,w:r.w-l-inset(true,true),h:r.h-t-inset(false,true)}
}
export function readLayout(box,mask,width,scale){
 const pixel=(x,y)=>x>=0&&x<width&&mask[y*width+x]===1;
 const cells=[],bars=[];
 function visit(r,depth){
  if(depth>10||cells.length>150||bars.length>150)throw Error("Te veel deelvakken. Gebruik een uitsnede.");
  // Horizontal rails first so a full fanlight remains a single leaf.
  for(const vertical of [false,true]){
   const lines=stripes(r,vertical,pixel,scale);
   if(!lines.length)continue;
   if(lines.length>20)throw Error("Te veel verdelers. Verlaag de lijndrempel.");
   const start=vertical?r.x:r.y,limit=start+(vertical?r.w:r.h);
   const edges=[start,...lines,limit];
   const indices=lines.map(p=>bars.push({vertical,pos:Math.round((p-(vertical?box.x:box.y))*scale),
    x:vertical?p:r.x,y:vertical?r.y:p,w:vertical?0:r.w,h:vertical?r.h:0})-1);
   const children=edges.slice(1).map((end,j)=>visit(vertical?{...r,x:edges[j],w:end-edges[j]}:{...r,y:edges[j],h:end-edges[j]},depth+1));
   return {vertical,indices,children}
  }
  return {cell:cells.push({...symbol(opening(r,pixel,scale),pixel),...r})-1}
 }
 const root=visit({x:box.x,y:box.y,w:box.w,h:box.h},0);
 for(const c of cells){
  const height=c.h*scale,width=c.w*scale;
  if(c.kind==="draai"&&height>=1850&&height<=3000&&width>=650&&width<=1450&&height/width>=1.55&&Math.abs(c.y+c.h-box.y-box.h)<1){
   c.kind="deur";
   c.reason+=" · mogelijke deur op basis van maat en onderkant, controleer";
  }
 }
 return {root,cells,bars}
}

export function asLayout(row,face){
 let seq=0;
 const {root,bars,cells}=row.analysis;
 function convert(node,x,y,w,h){
  const id="scan"+(++seq);
  if(Math.min(w,h)<40||!Number.isFinite(w+h))throw Error(row.mark+" · controleer de hartmaten en profielbreedte");
  if(node.cell!=null){
   const c=cells[node.cell],type=c.kind==="glas"?"glas":c.kind==="deur"?"deur":"raam";
   if(!Object.hasOwn(fills,c.kind))throw Error(row.mark+" · kies het type van vak "+(node.cell+1));
   const vulling={type};
   if(type==="raam")vulling.openType=c.kind;
   if(type==="deur")vulling.doorKind="enkel";
   if(lateral(c.kind)){
    if(!c.hinge)throw Error(row.mark+" · kies scharnierkant van vak "+(node.cell+1));
    vulling.hingeSide=c.hinge
   }
   if(type!=="glas"){
    if(!c.sense)throw Error(row.mark+" · kies draairichting van vak "+(node.cell+1));
    vulling.opensOutward=c.sense==="buiten"
   }
   return {kind:"leaf",id,vulling}
  }
  const v=node.vertical,centres=node.indices.map(n=>bars[n].pos);
  if(!centres.every(Number.isFinite))throw Error("Vul alle hartmaten in");
  let low=v?x:y;
  const children=node.children.map((child,j)=>{
   const high=j<centres.length?centres[j]-face/2:(v?x+w:y+h);
   const size=high-low;
   const branch=v?convert(child,low,y,size,h):convert(child,x,low,w,size);
   low=high+face;
   return {size,node:branch}
  });
  return {kind:"split",id,direction:v?"row":"column",children}
 }
 return convert(root,face,face,row.width-2*face,row.height-2*face)
}
