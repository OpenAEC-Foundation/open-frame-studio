// Rebuild the same rectangular HS test members as machineMember using analytic solids.
export function partStep(oc,part){
  const vec=(...a)=>new oc.gp_Pnt(...a);
  const box=(x,y,z,a,b,c)=>new oc.BRepPrimAPI_MakeBox(vec(x,y,z),a,b,c).Shape();
  const cylinder=(x,y,z,r,d,axis)=>new oc.BRepPrimAPI_MakeCylinder(
    new oc.gp_Ax2(vec(x,y,z),new oc.gp_Dir(...axis)),r,d).Shape();
  const X=[1,0,0],Y=[0,1,0],Z=[0,0,1];
  function prism(pts,axis){
    const wire=new oc.BRepBuilderAPI_MakeWire();
    pts.forEach((p,i)=>wire.Add(new oc.BRepBuilderAPI_MakeEdge(p,pts[(i+1)%pts.length]).Edge()));
    const face=new oc.BRepBuilderAPI_MakeFace(wire.Wire(),true).Face();
    return new oc.BRepPrimAPI_MakePrism(face,new oc.gp_Vec(...axis)).Shape();
  }
  let body=part.outline?prism(part.outline.map(([x,y])=>vec(x,y,0)),[0,0,part.size[2]]):box(0,0,0,...part.size);
  function cut(shape){
    const op=new oc.BRepAlgoAPI_Cut(body,shape);
    if(!op.IsDone())throw Error("Uitsparing mislukt.");
    body=op.Shape();
  }
  for(const op of part.ops){
    const [x,y,z]=op.origin,{width:w,length:l,depth:d}=op,r=w/2;
    switch(op.kind){
      case "pz":cut(cylinder(x,y,z-d,10,d+1,Z));cut(cylinder(x,y-op.pitch,z-d,10,d+1,Z));break;
      case "handle":cut(cylinder(x,y,z-d,op.diameter/2,d+1,Z));break;
      case "pilot":cut(cylinder(x,-1,z,op.diameter/2,d+1,Y));break;
      case "groove":{
        const a=op.openStart?x-1:x+r,b=op.openEnd?x+l+1:x+l-r;
        if(b>a)cut(box(a,-1,z-r,b-a,d+1,w));
        if(!op.openStart)cut(cylinder(a,-1,z,r,d+1,Y));
        if(!op.openEnd&&b!==a)cut(cylinder(b,-1,z,r,d+1,Y));
        break;
      }
      case "cup":
      case "lock":{
        const a=y-l/2+r,b=y+l/2-r;
        const u=op.side===1?-1:x-d;
        if(op.kind==="cup"){
          if(b>a)cut(box(x-r,a,-1,w,b-a,d+1));
          for(const j of new Set([a,b]))cut(cylinder(x,j,-1,r,d+1,Z));
        }else{
          if(b>a)cut(box(u,a,z-r,d+1,b-a,w));
          for(const j of new Set([a,b]))cut(cylinder(u,j,z,r,d+1,X));
        }
        break;
      }
      case "disc":{
        const center=x+op.side*(d-100);
        cut(box(op.side===1?-1:x-d,y-l/2,z-r,d+1,l,w));
        for(const j of [y-l/2,y+l/2])cut(cylinder(center,j,z-r,100,w,Z));
        break;
      }
      case "polygon":{
        cut(prism(op.points.map(([u,,v])=>vec(u,-1,v)),[0,d+1,0]));
        break;
      }
      default:throw Error("Onbekende bewerking.");
    }
  }
  return writeSolid(oc,body);
}

export function sectionArea(rings){
  return rings.reduce((net,ring,index)=>{
    const signed=ring.reduce((sum,[x,y,b],i)=>{
      const [u,v]=ring[(i+1)%ring.length],angle=4*Math.atan(b);
      const radius=b?Math.hypot(u-x,v-y)*(1+b*b)/(4*b):0;
      return sum+(x*v-y*u+radius**2*(angle-Math.sin(angle)))/2;
    },0);
    return net+(index?-1:1)*Math.abs(signed);
  },0);
}

export function sillStep(oc,{rings,area},length){
  if(!Number.isFinite(length)||length<=0||!rings?.length||!(area>0))throw Error("Geen geldige dorpel.");
  function extrude(ring){
    const wire=new oc.BRepBuilderAPI_MakeWire();
    const point=(z,h)=>new oc.gp_Pnt(0,h,z);
    for(const [i,[z,h,b]] of ring.entries()){
      const [u,v]=ring[(i+1)%ring.length];
      // DXF bulge = tan(included angle/4). Signed sagitta is half the chord times bulge.
      const a=point(z,h),c=point(u,v);
      const mid=point((z+u+b*(v-h))/2,(h+v-b*(u-z))/2);
      const edge=b?new oc.BRepBuilderAPI_MakeEdge(new oc.GC_MakeArcOfCircle(a,mid,c).Value()):
        new oc.BRepBuilderAPI_MakeEdge(a,c);
      wire.Add(edge.Edge());
      if(!wire.IsDone())throw Error("Open profielcontour.");
    }
    const face=new oc.BRepBuilderAPI_MakeFace(wire.Wire(),true).Face();
    return new oc.BRepPrimAPI_MakePrism(face,new oc.gp_Vec(length,0,0)).Shape();
  }
  let body=extrude(rings[0]);
  for(const chamber of rings.slice(1)){
    const cut=new oc.BRepAlgoAPI_Cut(body,extrude(chamber));
    if(!cut.IsDone())throw Error("Profielkamer mislukt.");
    body=cut.Shape();
  }
  const props=new oc.GProp_GProps();
  oc.BRepGProp.VolumeProperties(body,props,true,false,false);
  const measured=props.Mass()/length;
  const exact=sectionArea(rings);
  // Catalog area uses tessellated arcs (same guard as dts/cad.rs).
  if(!Number.isFinite(measured+exact+area)||Math.abs(measured-exact)>.001||Math.abs(exact-area)>=.8)
    throw Error("Netto doorsnede wijkt af van CAD ("+measured+" / "+exact+" / "+area+" mm²).");
  return writeSolid(oc,body);
}

function writeSolid(oc,body){
  const solids=new oc.TopExp_Explorer(body,oc.TopAbs_ShapeEnum.TopAbs_SOLID);
  if(!solids.More()||!new oc.BRepCheck_Analyzer(body).IsValid())throw Error("Ongeldig STEP-onderdeel.");
  solids.Next();
  if(solids.More())throw Error("Onderdeel valt uiteen.");
  const writer=new oc.STEPControl_Writer();
  writer.Transfer(body,oc.STEPControl_StepModelType.STEPControl_AsIs,true,new oc.Message_ProgressRange());
  const file=crypto.randomUUID()+".step";
  writer.Write(file);
  return oc.FS.readFile(file);
}
