// CAD kernels are loaded only in a disposable worker. STEP uses exact surfaces.
import DxfParser from 'dxf-parser';

const units={1:25.4,2:304.8,4:1,5:10,6:1000,7:1000000,9:.0254,13:.001,14:100,21:1200/3937*1000};
const near=(x,y)=>Math.abs(x-y)<1e-6;
const clean=v=>Math.round(v*1e7)/1e7;
function bounded(rows,row){
  if(rows.length>=30000)throw Error("Te veel objecten. Exporteer alleen het beslagdetail.");
  rows.push(row);
}
// Join only unambiguous closed loops on a single layer in the same block.
function joinSlots(segments,emit){
  const edges=new Map();
  const key=(layer,p)=>JSON.stringify([layer,...p.map(clean)]);
  for(const seg of segments){
    for(const p of [seg.a,seg.b]){
      const k=key(seg.layer,p);
      if(!edges.has(k))edges.set(k,[]);
      edges.get(k).push(seg);
    }
  }
  let used=0;
  for(const start of segments){
    if(!start.arc||start.used)continue;
    const {layer}=start,loop=[start],pts=[start.a],arcs=[0];
    let last=start.b;
    while(loop.length<4){
      const links=edges.get(key(layer,last));
      if(links.length!==2)break;
      const next=links.find(e=>!loop.includes(e));
      if(!next||next.used)break;
      pts.push(last);
      if(next.arc)arcs.push(loop.length);
      loop.push(next);
      last=key(layer,last)===key(layer,next.a)?next.b:next.a;
    }
    if(loop.length!==4||key(layer,last)!==key(layer,start.a)||edges.get(key(layer,last)).length!==2||
       arcs.length>2||arcs[1]!==undefined&&arcs[1]!==2)continue;
    const ds=pts.map(([x,y],i)=>[pts[(i+1)%4][0]-x,pts[(i+1)%4][1]-y]);
    if(ds.some(([x,y],i)=>!near(x,-ds[(i+2)%4][0])||!near(y,-ds[(i+2)%4][1])||
      !near(x*ds[(i+1)%4][0]+y*ds[(i+1)%4][1],0)||Math.hypot(x,y)<1e-6))continue;
    if(arcs.some(i=>loop[i].bulge[0]*ds[i+1][0]+loop[i].bulge[1]*ds[i+1][1]>=0))continue;
    emit({layer,kind:"SLOT",pts,arcs});
    loop.forEach(e=>e.used=true);
    used+=4;
  }
  return segments.length-used;
}
export function planar(bytes){
  const doc=new DxfParser().parseSync(new TextDecoder().decode(bytes));
  if(!doc?.entities)throw Error("Geen leesbaar DXF-model.");
  const rows=[];let skipped=0,visited=0;
  function walk(entities,point,scale,parent,depth){
    if(depth>12)throw Error("Te veel geneste blokken.");
    const segments=[];
    for(const e of entities){
      if(++visited>200000)throw Error("Te veel blokobjecten.");
      if(e.inPaperSpace||e.visible===false)continue;
      if(e.extrusionDirectionZ<0||e.extrusionDirection?.z<0||e.extrusionDirection?.x||e.extrusionDirection?.y||e.extrusionDirectionX||e.extrusionDirectionY){skipped++;continue}
      const layer=e.layer==="0"&&parent?parent:e.layer||"0";
      if(e.type==="INSERT"){
        const b=doc.blocks?.[e.name],sx=e.xScale??1,sy=e.yScale??1;
        if(!b?.entities||!near(Math.abs(sx),Math.abs(sy))||!sx||e.rowCount>1||e.columnCount>1){skipped++;continue}
        const a=(e.rotation||0)*Math.PI/180,c=Math.cos(a),s=Math.sin(a);
        walk(b.entities,v=>{
          const x=(v.x-(b.position?.x||0))*sx,y=(v.y-(b.position?.y||0))*sy;
          return point({x:e.position.x+c*x-s*y,y:e.position.y+s*x+c*y});
        },scale*Math.abs(sx),layer,depth+1);
      }else if(e.type==="LINE"&&e.vertices.length===2){
        segments.push({layer,a:point(e.vertices[0]),b:point(e.vertices[1])});
      }else if(e.type==="ARC"&&near(Math.abs(e.endAngle-e.startAngle),Math.PI)){
        const at=t=>point({x:e.center.x+e.radius*Math.cos(t),y:e.center.y+e.radius*Math.sin(t)});
        const mid=at(e.startAngle+Math.PI/2),c=point(e.center);
        segments.push({layer,arc:true,a:at(e.startAngle),b:at(e.endAngle),bulge:mid.map((v,i)=>v-c[i])});
      }else if(e.type==="CIRCLE"||e.type==="POINT"){
        const [x,y]=point(e.center||e.position);
        bounded(rows,{layer,kind:e.type,x,y,d:(e.radius||0)*2*scale});
      }else if(["LWPOLYLINE","POLYLINE"].includes(e.type)&&e.shape&&e.vertices.length>=3&&e.vertices.length<=129&&
        e.vertices.every(v=>!v.bulge&&!v.startWidth&&!v.endWidth)&&!e.width&&!e.includesCurveFitVertices&&!e.includesSplineFitVertices&&!e.is3dPolyline){
        const pts=e.vertices.map(point);
        if(near(pts[0][0],pts.at(-1)[0])&&near(pts[0][1],pts.at(-1)[1]))pts.pop();
        bounded(rows,{layer,kind:"POLYGON",pts});
      }else if(["LWPOLYLINE","POLYLINE"].includes(e.type)&&e.shape&&e.vertices.length===4){
        const pts=e.vertices.map(point);
        const bulges=e.vertices.map(v=>v.bulge||0);
        const vs=pts.map(([x,y],i)=>[pts[(i+1)%4][0]-x,pts[(i+1)%4][1]-y]);
        const arcs=bulges.map((v,i)=>v?i:-1).filter(i=>i>=0);
        if(!arcs.length||arcs.some(i=>!near(Math.abs(bulges[i]),1))||arcs.length>2||
          arcs.length===2&&(arcs[1]-arcs[0]!==2||bulges[arcs[0]]!==bulges[arcs[1]])||
          vs.some(([x,y],i)=>!near(x,-vs[(i+2)%4][0])||!near(y,-vs[(i+2)%4][1])||!near(x*vs[(i+1)%4][0]+y*vs[(i+1)%4][1],0))){skipped++;continue}
        const sign=Math.sign(e.vertices.reduce((v,p,i)=>v+p.x*e.vertices[(i+1)%4].y-p.y*e.vertices[(i+1)%4].x,0));
        if(arcs.some(i=>Math.sign(bulges[i])!==sign)){skipped++;continue}
        bounded(rows,{layer,kind:"SLOT",pts,arcs});
      }else skipped++;
    }
    skipped+=joinSlots(segments,row=>bounded(rows,row));
  }
  walk(doc.entities,v=>[v.x,v.y],1,"",0);
  return {rows,skipped,scale:units[doc.header?.$INSUNITS]??null};
}

export function stepFaces(oc,bytes){
  oc.FS.writeFile("order.step",bytes);
  const rd=new oc.STEPControl_Reader();
  if(rd.ReadFile("order.step")!=="IFSelect_RetDone"||!rd.TransferRoots())throw Error("STEP bevat geen leesbare geometrie.");
  const xyz=p=>[p.X(),p.Y(),p.Z()].map(clean);
  const bounds=s=>{
    const b=new oc.Bnd_Box();oc.BRepBndLib.AddOptimal(s,b,false,false);
    return [xyz(b.CornerMin()),xyz(b.CornerMax())];
  };
  const solids=new oc.TopExp_Explorer(rd.OneShape(),oc.TopAbs_ShapeEnum.TopAbs_SOLID);
  const rows=[],bodies=[],planes=[];
  let visited=0,skipped=0;
  for(;solids.More();solids.Next()){
    const solid=solids.Current(),id=bodies.length;
    bodies.push(bounds(solid));
    const faces=new oc.TopExp_Explorer(solid,oc.TopAbs_ShapeEnum.TopAbs_FACE);
    const groups=new Map();
    for(;faces.More();faces.Next()){
      if(++visited>80000)throw Error("Selecteer alleen het relevante deel van de STEP-assemblage.");
      const f=oc.TopoDS.Face(faces.Current()),s=new oc.BRepAdaptor_Surface(f,true);
      if(s.GetType()==="GeomAbs_Plane"){
        const [min,max]=bounds(f);
        planes.push({id,min,max});
      }
      if(s.GetType()!=="GeomAbs_Cylinder"){s.delete();f.delete();continue}
      const c=s.Cylinder(),a=xyz(c.Axis().Direction()),axis=a.findIndex(v=>near(Math.abs(v),1));
      if(axis===-1||a.some((v,i)=>i!==axis&&Math.abs(v)>1e-6)){skipped++;continue}
      const p=xyz(c.Location()),[min,max]=bounds(f),r=clean(c.Radius());
      p[axis]=0;
      const inner=f.Orientation()==="TopAbs_REVERSED";
      const key=[axis,p,min[axis],max[axis],inner,r].join("/");
      const row=groups.get(key)??{id,p,axis,min,max,inner,r,angle:0};
      row.angle+=s.LastUParameter()-s.FirstUParameter();
      row.min=min.map((v,i)=>Math.min(v,row.min[i]));row.max=max.map((v,i)=>Math.max(v,row.max[i]));
      groups.set(key,row);s.delete();f.delete();
    }
    for(const row of groups.values())bounded(rows,row);
  }
  if(!bodies.length)throw Error("Geen STEP-solids. Gebruik een solidmodel met analytische cilindervlakken.");
  return {rows,bodies,planes,skipped,scale:1};
}