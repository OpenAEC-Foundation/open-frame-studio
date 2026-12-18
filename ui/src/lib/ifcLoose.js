// Unnested Revit families. Keep explicit IFC relationships authoritative.
// All comparisons are in millimetres, in the local axes of the frame.
export const isDirection=c=>/draairichting|swing.?symbol/i.test(c.name+" "+c.typeName);
const nameOf=c=>(c.name+" "+c.typeName).toLowerCase();
const glass=c=>/wi_glas|beglazing|glazing|glass.?pane/.test(nameOf(c));
const symbolSide=s=>/links|left/.test(s)?"left":/rechts|right/.test(s)?"right":"";
const angle=c=>c.placement.orientation*Math.PI/180;
const near=(x,y,d=2)=>Math.abs(x-y)<=d;

function profile(c,parts){
 const a=angle(c),co=Math.cos(a),si=Math.sin(a);
 const xs=new Set(),zs=new Set();
 let y=Infinity,Y=-Infinity;
 for(const {xyz} of parts)for(let i=0;i<xyz.length;i+=3){
  const u=xyz[i]*1000,v=-xyz[i+2]*1000;
  xs.add(Math.round(co*u+si*v));
  zs.add(Math.round(xyz[i+1]*1000));
  const depth=co*v-si*u;
  y=Math.min(y,depth);Y=Math.max(Y,depth);
 }
 const x=[...xs].sort((a,b)=>a-b),z=[...zs].sort((a,b)=>a-b);
 return {c,parts,co,si,x,z,y,Y,w:x.at(-1)-x[0],h:z.at(-1)-z[0],d:Y-y};
}
function openingSlots(frame){
 const {x,z,c,d}=frame;
 const door=c.kind==="Deur";
 if(d<65||d>400||x.length<4||x.length%2||x.length>44||
    !(z.length===4||door&&z.length===3))return [];
 const face=x[1]-x[0];
 if(face<20||face>200||!near(face,x.at(-1)-x.at(-2)))return [];
 const slots=[];
 for(let i=1;i<x.length-1;i+=2){
  if(x[i+1]-x[i]<150)return [];
  if(i>1&&(x[i]-x[i-1]<20||x[i]-x[i-1]>200))return [];
  slots.push({frame,l:x[i],r:x[i+1],b:z.length===3?z[0]:z[1],t:z.at(-2),items:[]});
 }
 return slots;
}
function fits(slot,item){
 const f=slot.frame;
 if(f===item||item.d>=f.d-1||Math.abs(Math.sin(angle(f.c)-angle(item.c)))>.001)return false;
 const door=item.c.kind==="Deur";
 const reversed=f.co*item.co+f.si*item.si<0;
 const [y,Y,l,r]=reversed?[-item.Y,-item.y,-item.x.at(-1),-item.x[0]]:
    [item.y,item.Y,item.x[0],item.x.at(-1)];
 if(door!==(f.c.kind==="Deur")||y<f.y-2||Y>f.Y+2)return false;
 const tol=door?25:3; // door leaf may overlap the rebate
 return near(l,slot.l,tol)&&near(r,slot.r,tol)&&
  near(item.z[0],slot.b,tol)&&near(item.z.at(-1),slot.t,tol);
}
function markerFits(mark,item){
 const {x,z,co,si,y,Y}=item,p=mark.placement;
 const depth=co*p.y-si*p.x;
 return near(mark.width,item.w)&&near(p.z,z[0])&&near(co*p.x+si*p.y,(x[0]+x.at(-1))/2)
  &&depth>=y-40&&depth<=Y+40&&Math.abs(Math.sin(angle(mark)-angle(item.c)))<.001;
}
function openingCode(item,marker){
 const info=marker?nameOf(marker):"";
 if(glass(item.c))return "fixed:";
 const door=item.c.kind==="Deur";
 const kind=door?"door":/draai.?kiep|tilt.?turn/.test(info)?"turn_tilt":
  /kantel|kiep|tilt/.test(info)?"tilt":/vast|fixed/.test(info)?"fixed":symbolSide(info)?"turn":null;
 if(!kind)return null;
 const side=symbolSide(info)||symbolSide(nameOf(item.c));
 return kind+":"+side+(/exterieur|outward|buiten/.test(info)?":outward":kind==="tilt"?":inward":"");
}

export function linkLoose(rows,byId){
 const nested=new Set(rows.flatMap(c=>c.children));
 const loose=rows.filter(c=>c.placement&&!c.children.length&&!nested.has(c.expressId)&&c.kind!=="Vliesgevel");
 const markers=loose.filter(isDirection);
 const components=loose.filter(c=>!isDirection(c)&&byId.has(c.expressId))
  .map(c=>profile(c,byId.get(c.expressId)));
 const slots=components.flatMap(openingSlots);
 const frames=new Set(slots.map(s=>s.frame));
 const markerOwners=new Map();
 for(const part of components){
  if(frames.has(part)||part.d>120||!(/raam|sash|window/.test(nameOf(part.c))||glass(part.c)||part.c.kind==="Deur"))continue;
  const matches=slots.filter(s=>fits(s,part));
  if(matches.length!==1)continue;
  matches[0].items.push(part);
  for(const marker of markers.filter(m=>markerFits(m,part))){
   markerOwners.set(marker,markerOwners.has(marker)?null:part);
  }
 }
 const groups=new Map();
 for(const f of frames){
  const openings=slots.filter(s=>s.frame===f);
  if(openings.some(s=>s.items.length!==1))continue;
  const children=[],panels=[],columns=[],columnWidths=[];
  for(const [i,s] of openings.entries()){
   const item=s.items[0],marks=markers.filter(m=>markerOwners.get(m)===item);
   const code=marks.length<=1&&openingCode(item,marks[0]);
   if(!code)break;
   children.push(item.c.expressId,...marks.map(m=>m.expressId));
   panels.push(code);
   if(i){
    const prev=openings[i-1].r;
    columns.push((prev+s.l)/2-f.x[0]);
    columnWidths.push(s.l-prev);
   }
  }
  if(panels.length===openings.length){
   groups.set(f.c.expressId,{componentIds:children,panels,columns,columnWidths,face:f.x[1]-f.x[0]});
   for(const s of openings)for(const p of s.items[0].parts){
    p.fill=true;
    p.role=glass(s.items[0].c)||p.role==="glass"?"glass":"sash";
   }
  }
 }
 return groups;
}
