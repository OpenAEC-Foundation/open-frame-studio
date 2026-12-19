import {readShape} from "./scanEdit.js";
import {cleanMask} from "./scanCorrect.js";
import {readLayout,asLayout} from "./scanLayout.js";
// Scan for four supported edges. Coordinates are page pixels, before calibration.
export function scanFrames({width:w,height:h,data},scale,threshold=165,analyse=false,clean=false,crop=false){
 if(!Number.isFinite(scale)||scale<=0||!Number.isFinite(threshold)||threshold<1||threshold>254)throw Error("Controleer de schaal en lijndrempel");
 if(!(w>0&&h>0)||w*h>3500*3500||data.length!==4*w*h)throw Error("Ongeldig tekenblad");
 const min=Math.max(16,Math.ceil(200/scale)),max=Math.floor(12000/scale);
 const mask=new Uint8Array(w*h);
 for(let i=0,j=0;i<mask.length;i++,j+=4){
  const shade=(data[j]*3+data[j+1]*6+data[j+2])/10;
  mask[i]=(255-shade)*data[j+3]>(255-threshold)*255?1:0;
 }
 if(clean)cleanMask(mask,w);
 if(crop){
  const box={x:0,y:0,w,h};
  const shape=readShape(mask,w,h,scale);
  try{return [{...box,shape,analysis:readLayout(box,mask,w,scale)}]}
  catch(e){if(!shape)throw e;return [{...box,shape,issue:e.message}]}
 }
 // Merge adjacent rows of the same pen stroke. A small break may be scan noise.
 const lines=[],active=new Map();
 for(let y=0;y<h;y++){
  let first=-1,last=-1,ink=0;
  for(let x=0;x<=w;x++){
   if(x<w&&mask[y*w+x]){
    if(first<0)first=x;
    last=x;ink++;continue
   }
   if(first<0||x<w&&x-last<=2)continue;
   if(last-first>=min-2&&last-first<=max+10&&ink/(last-first+1)>.82){
    const id=first*w+last,prev=active.get(id);
    if(prev&&prev.end===y-1)prev.end=y;
    else{
     const line={l:first,r:last,start:y,end:y};
     active.set(id,line);lines.push(line);
     if(lines.length>18000)throw Error("Te veel lijnwerk. Verhoog het contrast of gebruik een uitsnede.");
    }
   }
   first=last=-1;ink=0;
  }
 }
 const columns=new Map(),boxes=[];
 let comparisons=0;
 const side=(x,y1,y2)=>{
  let hit=0,first=0,last=0;
  for(let y=y1;y<=y2;y++){
   for(let dx=Math.max(0,x-2);dx<=Math.min(w-1,x+2);dx++){
    if(mask[y*w+dx]){hit++;if(y>y1+2&&y<=y1+7)first++;if(y<y2-2&&y>=y2-7)last++;break}
   }
  }
  return first>=3&&last>=3?hit/(y2-y1+1):0
 };
 for(const line of lines){
  const y=Math.round((line.start+line.end)/2);
  if(line.end-line.start>=min/2)continue;
  for(let dx=-3;dx<=3;dx++)for(const top of columns.get(line.l+dx)??[]){
   if(++comparisons>500000)throw Error("Te veel kruisende lijnen. Gebruik een uitsnede.");
   if(Math.abs(top.r-line.r)>3||y-top.y<min||y-top.y>max)continue;
   const l=Math.round((line.l+top.l)/2),r=Math.round((line.r+top.r)/2);
   if(r-l<min||r-l>max||side(l,top.y,y)<.90||side(r,top.y,y)<.90)continue;
   let dark=0;
   for(let j=1;j<=7;j++)for(let i=1;i<=7;i++)dark+=mask[Math.round(top.y+(y-top.y)*j/8)*w+Math.round(l+(r-l)*i/8)];
   if(dark>36)continue;
   // Measure through the stroke centres, as for the horizontal edges.
   const inset=Math.min((r-l)/8,(top.end-top.start+line.end-line.start)/4);
   boxes.push({x:l+inset,y:top.y,w:r-l-2*inset,h:y-top.y});
   if(boxes.length>1200)throw Error("Te veel kaders. Gebruik een uitsnede.");
  }
  if(!columns.has(line.l))columns.set(line.l,[]);
  columns.get(line.l).push({...line,y});
 }
 const area=b=>b.w*b.h;
 const contains=(a,b)=>a.x<=b.x+3&&a.y<=b.y+3&&a.x+a.w>=b.x+b.w-3&&a.y+a.h>=b.y+b.h-3;
 const results=[];
 let pixels=0;
 for(const a of boxes.sort((a,b)=>area(b)-area(a))){
  if(a.w>=.94*w&&a.h>=.94*h)continue;
  if(results.some(b=>contains(b,a)))continue;
  // Do not collapse separate frames inside a much larger drawing border.
  const inside=boxes.filter(b=>contains(a,b)&&area(b)<area(a)*.5);
  const separated=axis=>{
   const size=axis==="x"?"w":"h";
   let edge=-Infinity;
   for(const c of inside.sort((p,q)=>p[axis]-q[axis])){
    if(edge!==-Infinity&&(c[axis]-edge)*scale>160)return true;
    edge=Math.max(edge,c[axis]+c[size])
   }
   return false
  };
  if(separated("x")||separated("y"))continue;
  if(analyse){
   if((pixels+=area(a))>2*w*h)throw Error("Te veel overlappende kaders. Gebruik een uitsnede.");
   try{a.analysis=readLayout(a,mask,w,scale)}
   catch(e){a.issue=e.message}
  }
  results.push(a);
 }
 return results.sort((a,b)=>a.y-b.y||a.x-b.x);
}

export function scanRows(boxes,scale,k,existing){
 const used=new Set(existing.map(a=>a.mark.toLowerCase()));
 let n=1;
 const a=k.placement.orientation*Math.PI/180;
 const left=Math.min(...boxes.map(b=>b.x)),bottom=Math.max(...boxes.map(b=>b.y+b.h));
 return boxes.map(b=>{
  let mark;
  do{mark="S"+String(n++).padStart(2,"0")}while(used.has(mark.toLowerCase()));
  const offset=k.frame.outerWidth+200+(b.x-left)*scale;
  return {...b,useScan:!!b.analysis,face:k.frame.frameWidth,selected:false,mark,width:Math.round(b.w*scale),height:Math.round(b.h*scale),
   px:Math.round(k.placement.x+offset*Math.cos(a)),py:Math.round(k.placement.y+offset*Math.sin(a)),
   pz:Math.round(k.placement.z+(bottom-b.y-b.h)*scale)};
 })
}
export function variantsFromScan(rows){
 const list=rows.filter(r=>r.selected);
 if(!list.length||list.length>100)throw Error("Kies 1 tot 100 kaders");
 return list.map(r=>{
  if(!r.mark.trim()||![r.width,r.height,r.px,r.py,r.pz].every(Number.isSafeInteger)||r.width<200||r.height<200||r.width>12000||r.height>12000)throw Error("Controleer merk, gehele maten en positie van "+r.mark);
  return {...(r.useScan?{scanLayout:asLayout(r,r.face)}:{}),mark:r.mark.trim(),width:r.width,height:r.height,x:r.px,y:r.py,z:r.pz}
 })
}
