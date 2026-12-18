// Proposed outside rebate and paired rectangular tenons. Dimensions in mm.
// KVT 15.3.1 applies to the frame only. No tooling or joint certification.
export const sampleJoint={tongue:25,tenonFace:26,tenonThick:12,edge:8,firstZ:18,secondZ:50,
  fitGap:.05,bottomGap:1,rebateH:17,rebateW:36};
const round=x=>+x.toFixed(5);
const corners={SL:["LO","LB"],SR:["RO","RB"],DO:["LO","RO"],DB:["LB","RB"]};
const position={SL:"L",SR:"R",DO:"O",DB:"B"};
export function woodTrial(p,plan,m){
  const [a,b,t]=p.size,vertical=p.suffix.startsWith("S"),L=vertical?b:a,H=vertical?a:b;
  const frame=p.role==="kozijn",host=frame?!vertical:vertical;
  const fail=issue=>({issue});
  if(!["kozijn","vast"].includes(p.role)||!plan.section?.wood||p.mitre)return fail("Geen haaks houten proefdeel.");
  if(frame&&(plan.section.customCorners||!plan.outer||L!==plan.outer[vertical?1:0]-(host?0:2*H)))
    return fail("Afwijkende hoekconfiguratie of dagmaat.");
  const params=Object.fromEntries(Object.keys(sampleJoint).map(k=>[k,m[k]]));
  const {tongue:d,tenonFace:w,tenonThick:q,edge:e,firstZ:z1,secondZ:z2,
    fitGap:g,bottomGap:r,rebateH:h,rebateW:s}=params;
  if(!Object.values(params).every(Number.isFinite)||d<25||w<25||q<12||q>20||g<0||g>.1||r<0)
    return fail("Controleer pendikte 12–20, lengte en breedte ≥ 25, passing 0–0,1 en bodemruimte.");
  const half=(q+g)/2;
  if(!(e>0&&h>0&&s>0&&s<t&&z1>half&&z1+half<s&&z2-half>s&&z2+half<t&&
    e+w<H-h&&d+r<H&&L>2*H))return fail("Onvoldoende hout rond pen, gat of sponning.");
  const innerHigh=["SR","DO"].includes(p.suffix);
  const reverse=m.stop==="einde",flip=m.orientation==="buiten boven";
  // A coordinate is measured from the outside edge towards the opening.
  const transform=([u,v,z])=>[reverse?L-u:u,(innerHigh!==(reverse!==flip))?v:H-v,flip?t-z:z].map(round);
  const ops=[];
  function box(kind,corner,from,to,axis,high,depth,phase){
    const c=transform(from),end=transform(to);
    const lo=c.map((n,i)=>Math.min(n,end[i])),hi=c.map((n,i)=>Math.max(n,end[i]));
    const face="UVW"[axis]+((c[axis]<end[axis])===high?"+":"−");
    ops.push({kind,corner,phase,face,coords:[lo,hi],depth:round(depth),
      interval:phase==="langs"?[0,L]:[Math.max(0,lo[0]),Math.min(L,hi[0])],contact:[]});
  }
  const inset=host?H:0;
  box("buitensponning",null,[inset,H-h,0],[L-inset,H,s],2,false,s,"langs");
  corners[p.suffix].forEach((corner,i)=>{
    for(const [j,z] of [z1,z2].entries()){
      const key=p.role+"-"+corner+"-"+(j+1);
      if(host){
        const x=i?L-e-w:e;
        box("pengat",key,[x,H-d-r,z-half],[x+w,H,z+half],1,true,d+r,"kop");
      }else{
        const x=i?L:-d;
        box("pen behouden",key,[x,e,z-q/2],[x+d,e+w,z+q/2],0,!!i,d,"kop");
      }
    }
  });
  return {params,host,role:p.role,side:position[p.suffix],ends:host?[0,0]:[d,d],ops,
    basis:frame?"KVT 15.3.1 · maatstudie type A":"Vaste vleugel · eigen proefmaat",release:false};
}

// A rounded rectangular mortise is convex. Testing the eight vertices
// of the chamfered tenon suffices to check geometric containment.
export function cornerFit(width,thickness,gap,radius,bevel){
  if(![width,thickness,gap,radius,bevel].every(Number.isFinite)||gap<0||radius<=0||bevel<0||
    2*bevel>=Math.min(width,thickness)||2*radius>Math.min(width,thickness+gap))return null;
  const x=width/2,y=thickness/2;
  const corners=[[x-bevel,y],[x,y-bevel]];
  const reach=Math.max(...corners.map(([u,v])=>Math.hypot(Math.max(0,u-x+radius),Math.max(0,v-y-gap/2+radius))));
  return {radius,bevel,interference:round(Math.max(0,reach-radius)),fits:reach<=radius+1e-8,
    areaRemoved:round(2*bevel*bevel),areaLeft:round(width*thickness-2*bevel*bevel)};
}
export function pairedJoints(billets){
  const pairs=new Map();
  for(const item of billets){
    for(const op of item.joinery?.ops??[]){
      if(!op.corner)continue;
      if(!pairs.has(op.corner))pairs.set(op.corner,[]);
      pairs.get(op.corner).push({item,op});
    }
  }
  return [...pairs].map(([corner,list])=>{
    const pen=list.find(v=>v.op.kind==="pen behouden"),hole=list.find(v=>v.op.kind==="pengat");
    const width=v=>round(v.op.coords[1][2]-v.op.coords[0][2]);
    const gap=pen&&hole?round(width(hole)-width(pen)):null;
    const valid=list.length===2&&!!pen&&!!hole&&!!pen.item.setup&&!!hole.item.setup&&
      pen.item.quantity===hole.item.quantity&&pen.item.material===hole.item.material&&
      pen.item.setup.size[2]===hole.item.setup.size[2]&&
      round(pen.op.coords[1][1]-pen.op.coords[0][1])===round(hole.op.coords[1][0]-hole.op.coords[0][0])&&
      round(pen.op.coords[0][2]+pen.op.coords[1][2])===round(hole.op.coords[0][2]+hole.op.coords[1][2])&&
      gap>=0&&gap<=.1&&pen.op.depth<=hole.op.depth;
    const profile=valid&&pen.item.mill?.motion&&hole.item.mill?.motion?
      cornerFit(pen.item.joinery.params.tenonFace,width(pen),gap,hole.item.mill.tool.diameter/2,pen.item.mill.motion.cornerBevel):null;
    return {corner,pen:pen?.item.id,hole:hole?.item.id,gap,valid,profile,release:false};
  });
}
