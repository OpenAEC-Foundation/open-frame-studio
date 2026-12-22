import {isDirection,linkLoose} from "./ifcLoose.js";
// web-ifc uses metres, Y up. OFS uses the original (unrounded) STEP origin and X/Z elevation.
const empty=()=>[Infinity,Infinity,Infinity,-Infinity,-Infinity,-Infinity];
function include(b,x,y,z){
  b[0]=Math.min(b[0],x); b[1]=Math.min(b[1],y); b[2]=Math.min(b[2],z);
  b[3]=Math.max(b[3],x); b[4]=Math.max(b[4],y); b[5]=Math.max(b[5],z);
}
// Suppress float32 noise at half-millimetre boundaries after transforming the mesh.
const mm=x=>Math.round(Math.round(x*100)/100);
function local(part,p) {
  const b=empty(),a=p.orientation*Math.PI/180,s=Math.sin(a),c=Math.cos(a);
  for(let i=0;i<part.xyz.length;i+=3){
    const x=part.xyz[i]*1000-p.x,y=-part.xyz[i+2]*1000-p.y;
    include(b,c*x+s*y,c*y-s*x,part.xyz[i+1]*1000-p.z);
  }
  return b;
}
export function panel(name,op){
 const s=(op+' '+name).toLowerCase();
 const type=/sliding|schuif/.test(s)?'sliding':/deur|door|swing/.test(s)?'door':
 /draai.?kiep|tilt.?(and)?.?turn/.test(s)?'turn_tilt':/sidehung|side_hung|draai/.test(s)?'turn':
 /kiep|bottomhung/.test(s)?'tilt':/tophung/.test(s)?'top_hung':/pivotvertical/.test(s)?'pivot':/dicht|opaque|sandwich|paneel/.test(s)?'panel':'fixed';
 // the operation goes before the name: a name can say it the DIN way, the other way round
 const side=t=>/left|links/i.test(t)?'left':/right|rechts/i.test(t)?'right':'';
 const hinge=side(op)||side(name);
 return type+':'+hinge+(/outward|buitendraai/.test(s)?':outward':'');
}
const unique=(bars,span)=>bars.map(mm).sort((a,b)=>a-b).filter((x,i,a)=>x>103&&x<span-103&&(!i||x-a[i-1]>75));
// Infer the local X axis of Revit curtain systems whose parent is at the project origin.
function axis(parts,p){
 const candidates=new Map();
 for(const {xyz,idx,member} of parts)if(member){
  for(let i=0;i<idx.length;i+=3)for(let j=0;j<3;j++){
   const a=idx[i+j]*3,b=idx[i+(j+1)%3]*3;
   const dx=xyz[b]-xyz[a],dy=xyz[a+2]-xyz[b+2],len=Math.hypot(dx,dy);
   if(len<.2||Math.abs(xyz[a+1]-xyz[b+1])>.001)continue;
   const angle=Math.round((Math.atan2(dy,dx)*180/Math.PI+180)%180*100)/100;
   candidates.set(angle,(candidates.get(angle)||0)+len);
  }
 }
 const strongest=[...candidates].sort((a,b)=>b[1]-a[1])[0];
 if(!strongest)return p.orientation;
 return strongest[0]+180*Math.round((p.orientation-strongest[0])/180);
}
// Items may bring their own code; pad is what was taken off their boxes.
export function branches(items,depth=0,pad=0){
 if(!items.length||depth>32)return null;
 if(items.length===1){
  const n=items[0],code=n.code??panel(n.name,n.op),[kind,hinge]=code.split(':');
  const v=kind==='door'?{type:'deur',doorKind:'enkel'}:kind==='double'?{type:'deur',doorKind:'dubbel'}:kind==='ventilation'?{type:'rooster'}:kind==='outside'?{type:'buiten'}:kind==='fixed'?{type:'glas'}:kind==='panel'?{type:'paneel'}:
    {type:'raam',openType:({turn_tilt:'draaikiep',turn:'draai',tilt:'valraam',sliding:'schuif',top_hung:'uitzet',bottom_hung:'tuimel',lift_slide:'hefschuif',pivot:'taats'})[kind]};
  if(hinge)v.hingeSide=hinge==='left'?'links':'rechts';
  if(code.endsWith('outward'))v.opensOutward=true;
  if(code.endsWith(':inward'))v.opensOutward=false;
  return {id:'ifc-'+n.id,kind:'leaf',vulling:v};
 }
 for(const axis of [2,0]){
  const ordered=[...items].sort((a,b)=>a.b[axis]-b.b[axis]),groups=[];
  for(const item of ordered){
   let g=groups.at(-1);
   if(!g||item.b[axis]>=g.end-2){g={start:item.b[axis],end:item.b[axis+3],list:[]};groups.push(g)}
   g.list.push(item);g.end=Math.max(g.end,item.b[axis+3]);
  }
  if(groups.length<2)continue;
  if(axis===2)groups.reverse();
  const children=groups.map(g=>({size:Math.max(1,mm(g.end-g.start+pad)),node:branches(g.list,depth+1,pad)}));
  if(children.every(v=>v.node))return {kind:'split',direction:axis===2?'column':'row',id:'s-'+depth+'-'+items[0].id,children};
 }
 return null;
}
export function unsupported(c){
 return c.kind==="Deur"&&/sectionaal|sectional|overhead.?door|rollingup|rolluik/i.test([c.name,c.typeName,c.operation].join(" "))
   ? "Sectionaal- of roldeur met geleiding vraagt een eigen model" : "";
}
export function analyse(c,parts){
 if(unsupported(c))return null;
 if(!parts.length||!c.placement)return null;
 const orientation=c.kind==='Vliesgevel'?axis(parts,c.placement):c.placement.orientation;
 const bounds=empty(),components=[],byId=new Map();
 for(const part of parts){
  const b=local(part,{...c.placement,orientation});
  const a=byId.get(part.id)??{...part,b:empty()};
  byId.set(part.id,a);
  for(const box of [bounds,a.b]){include(box,...b);include(box,...b.slice(3))}
  components.push({...part,b});
 }
 const [x,y,z,X,Y,Z]=bounds,width=mm(X-x),height=mm(Z-z),depth=mm(Y-y);
 if(!(width>=200&&height>=200&&depth>0))return null;
 const curtain=c.kind==='Vliesgevel';
 const members=[...byId.values()].filter(q=>q.member);
 const panels=[...byId.values()].filter(q=>q.fill);
 if(curtain&&(!panels.length||members.length<2||depth>800||width>12000||height>12000))return null;
 const cols=[],rows=[];
 for(const {b} of members.length?members:components){
  const w=b[3]-b[0],h=b[5]-b[2];
  if(w>12&&w<200&&h>Math.max(180,w*3))cols.push((b[0]+b[3])/2-x);
  if(h>12&&h<200&&w>Math.max(180,h*3))rows.push(Z-(b[2]+b[5])/2);
 }
 // Adjacent glazing surfaces can define a rail even when the frame is one continuous Brep.
 const panes=panels.length?panels:components.filter(({b})=>b[3]-b[0]>130&&b[5]-b[2]>100&&b[4]-b[1]<56);
 if(panes.length<100)for(const {b} of panes)for(const {b:q} of panes){
  if(q[0]>=b[3]-1&&q[0]-b[3]<200&&Math.min(q[5],b[5])-Math.max(q[2],b[2])>75)cols.push((q[0]+b[3])/2-x);
  if(q[2]>=b[5]-1&&q[2]-b[5]<200&&Math.min(q[3],b[3])-Math.max(q[0],b[0])>75)rows.push(Z-(q[2]+b[5])/2);
 }
 const columns=unique(cols,width),lines=unique(rows,height),xs=[0,...columns,width],ys=[0,...lines,height];
 if(xs.length>22||ys.length>22)return null;
 const codes=[],used=new Set();
 let uncertain=false;
 for(let j=1;j<ys.length;j++)for(let i=1;i<xs.length;i++){
  const u=x+(xs[i]+xs[i-1])/2,v=Z-(ys[j]+ys[j-1])/2;
  const item=panels.find(({b})=>u>b[0]-2&&u<b[3]+2&&v>b[2]-2&&v<b[5]+2);
  if(item&&used.has(item.id)||!item&&curtain)uncertain=true;
  if(item)used.add(item.id);
  let code=item?panel(item.name,item.op):panel(c.kind+' '+c.typeName,c.operation);
  if(!item&&c.kind==='Deur'&&j<ys.length-1)code='fixed:';
  codes.push(code);
 }
 // A T junction cannot be represented by a full rectangular grid. Do not invent extra openings.
 const layout=uncertain&&panels.length<201?branches(panels):null;
 // A curtain panel often only identifies the leaf. Its host supplies
 // the swing direction. Do not copy handedness to both leaves of a pair.
 const host=(c.name+" "+c.typeName).toLowerCase();
 const doors=codes.filter(code=>code.startsWith("door:")).length;
 for(const [i,code] of codes.entries()){
  if(!curtain||!code.startsWith("door:")&&!code.startsWith("turn"))continue;
  const [kind,hinge,motion]=code.split(":");
  const side=hinge||(kind==="door"&&doors===1?panel(host,"").split(":")[1]:"");
  const direction=motion||(/buitenopengaand|buitendraai/.test(host)?"outward":
   /binnenopengaand|binnendraai/.test(host)?"inward":"");
  codes[i]=kind+":"+side+(direction?":"+direction:"");
 }
 const note=layout?'Vrije vakken · controleer aansluitingen en draairichting':uncertain?'Verspringende vakken · handmatig indelen':codes.some(s=>/^(door|turn|turn_tilt):(:|$)/.test(s))?'Scharnierzijde controleren':!panels.length?'Vakindeling controleren':'';
 const face=members.map(({b})=>mm(Math.min(b[3]-b[0],b[5]-b[2]))).filter(v=>v>=20&&v<=140).sort((a,b)=>a-b)[0];
 const signature=JSON.stringify(components.map(({b,idx,fill,name,op})=>[fill?panel(name,op):'',mm(b[0]-x),mm(b[1]-y),mm(b[2]-z),mm(b[3]-x),mm(b[4]-y),mm(b[5]-z),idx.length]).sort());
 return {width,height,depth,face,orientation,layout,offset:[x,Y,z],columns:uncertain?[]:columns,rows:uncertain?[]:lines,panels:uncertain?[]:codes,signature,note};
}
// Resolve the full assembly before assigning any mesh. Keep independent
// neighbours separate, even when their bounding boxes touch.
export function assemblyOwners(rows){
 const owner=new Map(rows.map(c=>[c.expressId,c]));
 for(const c of [...rows].sort((a,b)=>a.children.length-b.children.length)){
  for(const id of c.children)owner.set(id,c);
 }
 return owner;
}
export function selectionRows(rows,valid,parts=[]){
 const fills=new Map();
 for(const p of parts)if(p.fill&&p.tag)fills.set(p.id,p.tag);
 rows=rows.map(c=>c.m?.componentIds?{...c,children:c.m.componentIds}:c);
 const byId=new Map(rows.map(c=>[c.expressId,c]));
 const roots=rows.filter(c=>!isDirection(c)&&(c.kind!=="Vliesgevel"||c.m));
 const owners=assemblyOwners(roots.filter(valid));
 return roots.filter(c=>!owners.has(c.expressId)||owners.get(c.expressId)===c).map(c=>{
  const members=c.children.map(id=>byId.get(id)).filter(Boolean);
  const tags=[...new Set(c.children.map(id=>byId.get(id)?.tag||fills.get(id)).filter(Boolean))];
  const codes=c.m?.codes||c.m?.panels||[];
  const door=c.kind==="Deur"||codes.some(v=>v.startsWith("door:"))||members.some(v=>v.kind==="Deur");
  const sash=codes.some(v=>/^(turn|turn_tilt|tilt|sliding|top_hung|bottom_hung|lift_slide|pivot):/.test(v));
  const movements=codes.flatMap(code=>{
   const [kind,side,motion]=code.split(":");
   const type=({door:"Deur",tilt:"Kantelraam",turn_tilt:"Draaikiepraam",turn:"Draairaam",top_hung:"Uitzetraam",bottom_hung:"Tuimelraam",pivot:"Taatsraam",lift_slide:"Hefschuifdeel",double:"Dubbele deur"})[kind];
   if(!type)return [];
   return [[type,side==="left"?"links":side==="right"?"rechts":"",
    motion==="outward"?"naar buiten":motion==="inward"?"naar binnen":""].filter(Boolean).join(" ")];
  });
  const label=door&&sash?"Kozijn met raam en deur":door?"Kozijn met deur":sash?"Kozijn met raam":
    c.kind==="Raam"?"Raamkozijn":c.kind==="Sparing"?"Sparing":codes.length&&codes.every(v=>v.startsWith("fixed:"))?"Kozijn met vast glas":"Kozijn";
  return {...c,tags,label,movements};
 });
}
export function readScene(api,m,rows){
 const owner=assemblyOwners(rows),parts=[],byId=new Map(),measures={};
 let bytes=0;
 api.StreamAllMeshes(m,mesh=>{
  const id=mesh.expressID,c=owner.get(id),line=c?api.GetLine(m,id):null;
  const kind=line?api.GetNameFromTypeCode(line.type).toLowerCase():'';
  for(let i=0;i<mesh.geometries.size();i++){
   const ref=mesh.geometries.get(i),t=ref.flatTransformation,g=api.GetGeometry(m,ref.geometryExpressID);
   try{
    const v=api.GetVertexArray(g.GetVertexData(),g.GetVertexDataSize()),xyz=new Float32Array(v.length/2);
    const idx=api.GetIndexArray(g.GetIndexData(),g.GetIndexDataSize()).slice();
    if(!idx.length)continue;
    bytes+=xyz.byteLength+idx.byteLength;
    if(bytes>380e6)throw Error('3D-model te groot voor de viewer');
    for(let j=0,k=0;j<v.length;j+=6)for(let a=0;a<3;a++)xyz[k++]=t[a]*v[j]+t[a+4]*v[j+1]+t[a+8]*v[j+2]+t[a+12];
    const part={id,xyz,idx,guid:c?.guid,member:kind==='ifcmember',fill:/ifc(plate|window|door)/.test(kind)&&id!==c?.expressId,name:line?.Name?.value||'',op:line?.OperationType?.value||''};
    if(c){
     if(part.fill)part.tag=line?.Tag?.value||"";
     const namedGlass=/glas|glazing|glass/i.test(part.name);
     part.role=part.member?'frame':(ref.color?.w<.8||namedGlass&&mesh.geometries.size()===1)?'glass':
       part.fill?'sash':'frame';
    }
    parts.push(part);
    if(c){if(!byId.has(id))byId.set(id,[]);byId.get(id).push(part)}
   }finally{g.delete()}
  }
 });
 const groups=linkLoose(rows,byId);
 const sourceById=new Map(rows.map(c=>[c.expressId,c]));
 const included=new Set([...groups.values()].flatMap(g=>g.componentIds));
 rows=rows.map(c=>groups.has(c.expressId)?{...c,children:groups.get(c.expressId).componentIds}:c);
 for(const c of rows){
  if(included.has(c.expressId)||isDirection(c))continue;
  const subset=[c.expressId,...c.children].flatMap(id=>byId.get(id)||[]);
  const measure=analyse(c,subset.map(p=>p.id===c.expressId?{...p,fill:false}:p));
  if(measure){
   const group=groups.get(c.expressId);
   if(group){
    const note=c.interior&&/exterieur/i.test(c.name)?"Controleer binnen/buiten · IFC IsExternal is onwaar, familienaam noemt exterieur":"";
    Object.assign(measure,group,{layout:null,rows:[],note});
    measure.signature+=JSON.stringify([group.panels,group.columnWidths]);
   }
   if(c.kind==="Vliesgevel"&&measure.panels.filter(code=>code.startsWith("door:")).length===1){
    const symbols=c.children.map(id=>sourceById.get(id)).filter(v=>v&&!byId.has(v.expressId));
    const i=measure.panels.findIndex(code=>code.startsWith("door:"));
    const [,side,motion]=measure.panels[i].split(":");
    if(side&&symbols.some(v=>panel(v.name,v.operation).startsWith("door:"+(side==="left"?"right":"left")))){
     measure.panels[i]="door:"+(motion?":"+motion:"");
     measure.note="Scharnierzijde controleren · kozijn en deursymbool vermelden tegengestelde zijden";
    }
   }
   measures[c.guid]=measure;
  }
 }
 // If an entire facade is too large to import, keep its individual windows selectable.
 const eligible=assemblyOwners(rows.filter(c=>measures[c.guid]&&!unsupported(c)&&
   measures[c.guid].width<=12000&&measures[c.guid].height<=12000));
 const direct=new Map(rows.map(c=>[c.expressId,c]));
 for(const part of parts)if(part.guid)part.guid=(eligible.get(part.id)||direct.get(part.id)||owner.get(part.id)).guid;
 return {parts,measures};
}