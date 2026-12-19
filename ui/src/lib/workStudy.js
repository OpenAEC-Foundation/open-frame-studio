import {assemblyParts, junctions, partNotes} from "./orderEngineering.js";
import {count} from "./contourDesk.js";
const esc=s=>String(s).replaceAll("&","&amp;").replaceAll("<","&lt;").replaceAll(">","&gt;");
export function book(frames,cache,profiles){
 if(frames.some(a=>!cache["geom"+a.id]?.cellRects?.length))throw Error("Geen complete geometrie voor alle merken");
 const pages=frames.flatMap(k=>junctions(k,cache["geom"+k.id],profiles));
 if(!pages.length)throw Error("Geen details beschikbaar");
 return '<!doctype html><meta charset="utf-8"><title>Projectdetails</title><style>@page{size:A4;margin:12mm}body{font:12px Arial;color:#243347;margin:0}section{break-before:page}section:first-child{break-before:auto}img{width:100%;height:228mm;object-fit:contain}h2{border-bottom:2px solid #ee9600;padding-bottom:8px}</style>'+pages.map((p,j)=>'<section><h2>'+esc(p.title)+'</h2><img alt="Doorsnede" src="data:image/svg+xml;charset=utf-8,'+encodeURIComponent(p.svg)+'"><p>'+esc((p.notes??[]).map(n=>partNotes[n]??n).join(" · "))+'</p>Open Frame Studio · controleblad '+(j+1)+' / '+pages.length+'</section>').join("")
}
export function coupling(frames,groups=[]){
 return groups.flatMap((g,index)=>{
  const ks=g.ids.map(id=>frames.find(a=>a.id===id));
  if(ks.some(k=>!k))throw Error("Koppeling met vervallen merk");
  return assemblyParts(ks,g.turn,g.gap,g.postWidth??67).joins.map((p,j)=>({
   type:"Koppeling",key:["Koppelstuk",index,j,p.width,p.length,p.angle].join("/"),qty:1,article:ks[j].mark+" – "+ks[j+1].mark+" · "+p.label+" "+p.width+" × "+p.length+" mm · "+p.angle+"°"
  }))
 })
}
export function panels(rows){
 const out=[];
 for(const {k,production:p} of rows)for(const v of p.panelList){
  const n=count(k)*v.quantity;
  if(!Number.isSafeInteger(n)||n<1||n+out.length>5000)throw Error("Controleer aantal panelen");
  for(let i=0;i<n;i++)out.push({name:k.mark+" "+v.pieceId,type:v.panelType,w:v.widthMm,h:v.heightMm})
 }
 return out
}
export function crewSchedule(times,people){
 const end=new Map(),progress=new Map();
 return times.map(t=>{
  const who=people[t.machine]||"",start=Math.max(t.start,end.get(t.machine)||0,end.get(":"+who)||0,progress.get(t.id)||0);
  const finish=start+t.end-t.start;
  end.set(t.machine,finish);progress.set(t.id,finish);
  if(who)end.set(":"+who,finish);
  return {...t,who,start,end:finish}
 })
}
export function study(k,parts,stage,dia,reach,seal,offset,block,curve,wall=null,g=null,work=[]){
 const f=k.frame,w=f.outerWidth,h=f.outerHeight,d=f.frameDepth,b=f.frameWidth;
 const out=parts.filter(p=>stage>=3||stage>=2&&["DoorLeaf","Sash"].includes(p.role)||stage>=1&&!["DoorLeaf","Sash","Glazing","Panel","GlazingBar"].includes(p.role)),issues=[];
 function bar(x,y,width,height,z,depth,color,role="Study"){
  const path=[[x,y],[x+width,y],[x+width,y+height],[x,y+height]];
  out.push({role,path,hole:[],offset:z,depth,color})
 }
 if(stage>=1&&f.material?.wood&&f.shape?.shapeType==="rectangular"){
  for(const [j,v] of (f.cornerJoints??[]).entries()){
   const x=j%2?w-b:b,y=j>=2?h-b:b,vertical=v.throughMember==="dorpel";
   const pin=v.jointType==="pen_slis",len=pin&&v.penLength>0?v.penLength:reach;
   if(!pin&&v.jointType!=="contramal")continue;
   if(!(dia>0&&dia<b/3&&len>0&&len<=b)){issues.push("Controleer pen of deuvel");continue}
   for(const at of pin?[.5]:[.30,.70]){
    const a=pin?b*.6:dia,t=pin?d/3:dia;
    const px=vertical?(j%2?w-b:0)+b*at:x,py=vertical?y:(j>=2?h-b:0)+b*at;
    if(pin)bar(px-(vertical?a:len*2)/2,py-(vertical?len*2:a)/2,vertical?a:len*2,vertical?len*2:a,(d-t)/2,t,"#cf793a");
    else out.push({pin:{px,py,vertical,len,dia,d}})
   }
  }
 }
 if(stage>=2)for(const p of parts.filter(p=>["Sash","DoorLeaf"].includes(p.role))){
  const xs=p.path.map(a=>a[0]),ys=p.path.map(a=>a[1]);
  const x=Math.min(...xs),y=Math.min(...ys),right=Math.max(...xs),bottom=Math.max(...ys);
  const idx=parts.filter(q=>["Sash","DoorLeaf"].includes(q.role)).indexOf(p);
  const hand=k.studio?.cells?.[k.cells.map((c,i)=>c.openingDirection?i:null).filter(a=>a!=null)[idx]]?.hinge;
  if(!hand)continue;
  const u=hand==="left"?right-25:x+13;
  bar(u,(y+bottom)/2-54,12,108,p.offset-18,18,"#455668","Handle");
 }
 if(stage>=3)for(const p of parts.filter(p=>p.role==="Glazing")){
  const xs=p.path.map(a=>a[0]),ys=p.path.map(a=>a[1]);
  const x=Math.min(...xs),y=Math.min(...ys),right=Math.max(...xs),bottom=Math.max(...ys);
  if(new Set(xs).size!==2||new Set(ys).size!==2){issues.push("Bijzonder glas · steunpunten handmatig");continue}
  if(!(seal>0&&2*seal<Math.min(right-x,bottom-y))){issues.push("Dichting controleren");continue}
  for(const z of [p.offset-3,p.offset+p.depth]){
   bar(x,y,right-x,seal,z,3,"#1a3338","Seal");bar(x,bottom-seal,right-x,seal,z,3,"#1a3338","Seal");
   for(const u of [x,right-seal])bar(u,y+seal,seal,bottom-y-2*seal,z,3,"#1a3338","Seal")
  }
  if(!(block>0&&offset>=0&&2*(offset+block)<right-x))issues.push("Glasblok overlapt of past niet");
  else for(const u of [x+offset,right-offset-block])bar(u,bottom,block,5,p.offset,p.depth,"#ee9209")
 }
 if(wall&&stage===4){
  const {edge,fastening}=wall;
  const color={"Multiplex":"#e7b580","Hardhout":"#874d36","Kunststof":"#ebf2f4"}[edge.material];
  if(!fastening.error&&edge.depth>0&&edge.over>0){
   const z=d/2;
   for(const x of [-18,w])bar(x,0,18,h,z,edge.depth,color);
   for(const y of [-18,h])bar(-18,y,w+36,18,z,edge.depth,color);
   const stone=edge.sill==="Raamdorpelsteen",thick=stone?35:edge.sill==="Lekdorpel"?18:3;
   bar(0,h+18,w,thick,-edge.over,edge.over+edge.depth,stone?"#996359":"#6c939b");
   for(const x of fastening[0])for(const y of [-32,h-4])bar(x-3,y,6,36,z+edge.depth/2,6,"#d7900e");
   for(const y of fastening[1])for(const x of [-32,w-4])bar(x,y-3,36,6,z+edge.depth/2,6,"#d7900e")
  }
 }
 if(stage>=2)for(const job of work){
  const r=g?.cellRects?.find(v=>v.cellIndex===job.vak-1);
  const a=r?.openingBounds??r?.rect;
  if(!a||!job.lock?.operations)continue;
  for(const op of job.lock.operations){
   const right=op.side==="rechts",x=right?a.x+a.width:a.x;
   const left=right===(op.part==="slot");
   bar(x-(left?op.depth:0),a.y+a.height-op.to,op.depth,op.to-op.from,(d-op.width)/2,op.width,op.part==="slot"?"#c6413d":"#3780a5","Machining")
  }
  for(const op of job.lock.drills??[]){
   const right=op.side==="rechts",x=right?a.x+a.width:a.x;
   out.push({pin:{px:x+(right===(op.part==="slot")?-1:1)*op.depth/2,py:a.y+a.height-op.z,vertical:false,len:op.depth/2,dia:op.diameter,d:op.y*2}})
  }
 }
 if(curve?.length===3&&curve.every(p=>Array.isArray(p)&&p.length===2&&p.every(Number.isFinite))){
  let last=curve[0];
  for(let i=1;i<=40;i++){
   const t=i/40,u=1-t,pt=[0,1].map(j=>u*u*curve[0][j]+2*u*t*curve[1][j]+t*t*curve[2][j]);
   const dx=pt[0]-last[0],dy=pt[1]-last[1],s=b/2/Math.hypot(dx,dy);
   if(Number.isFinite(s))out.push({role:"Study",path:[last,pt].map(([x,y])=>[x-dy*s,y+dx*s]).concat([pt,last].map(([x,y])=>[x+dy*s,y-dx*s])),offset:-10,depth:d,hole:[],color:"#bd803e"});
   last=pt
  }
 }
 return {out,issues:[...new Set(issues)]}
}
