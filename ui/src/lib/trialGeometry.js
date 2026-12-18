import {hsBlanks} from "./hsBlanks.js";

const pos=n=>Number.isFinite(n)&&n>0;
const same=(a,b)=>Number.isFinite(a)&&Number.isFinite(b)&&Math.abs(a-b)<.001;
const sides={left:"SL",right:"SR",bottom:"DO",top:"DB"};
export function frameSection(f){
  if(!f||f.shape?.shapeType!=="rectangular"||f.sill||
    f.sillProfile&&f.sillProfile.id!==f.profile?.id||
    Object.keys(sides).some(k=>f[k+"Profile"]||f[k+"Material"]))return null;
  const customCorners=f.jointsConfigured===true||!!f.cornerJoints?.some(j=>
    j.jointType!=="pen_slis"||j.throughMember!=="stijl"||j.angle!==90||j.penLength!==20);
  return {face:f.frameWidth,depth:f.frameDepth,wood:!!f.material?.wood,customCorners};
}

// The cut-list length is the short side of a mitred part. Reconstruct the
// long side from the assembly and reject inconsistent lengths or hand.
export function trialPart(plan,cut,hs,moving){
  if(cut.arc||cut.archJoints?.length)return null;
  const {installed:m}=hs??{};
  const [family,side]=cut.memberType?.split("_")??[],suffix=sides[side];
  const mitre=cut.miterLeftDeg===45;
  if(!suffix||![45,90].includes(cut.miterLeftDeg)||cut.miterRightDeg!==cut.miterLeftDeg)return null;
  const id=cut.pieceId;
  let part,role;
  if(family==="sash"&&moving&&!mitre&&!moving.outline&&!m?.member){
    if(moving.suffix!==suffix||!same(moving.net,cut.netLengthMm))return null;
    part=moving;role="schuivend";
  }else if(family==="frame"){
    const {face:s,depth:t}=plan.section??{};
    const [w,h]=plan.outer??[];
    if(![w,h,s,t].every(pos)||Math.min(w,h)<=2*s||id!==plan.mark+"-"+suffix)return null;
    role="kozijn";
    const vertical=side==="left"||side==="right";
    if(mitre)part=hsBlanks(w,h,s,t,true).find(b=>b.suffix===suffix);
    else{
      const net=cut.netLengthMm,span=vertical?h:w;
      if(!same(net,span)&&!same(net,span-2*s))return null;
      part={size:vertical?[s,net,t]:[net,s,t],net,suffix};
    }
  }else if(family==="sash"&&m?.member&&m.fixed&&m.moving&&!hs.issue){
    const match=m.member.match(/^(.*-V\d+-)(L|R)-RS[LR]$/);
    if(!match||match[2]!== (m.left?"L":"R"))return null;
    role=moving?"schuivend":"vast";
    const hand=moving?match[2]:(m.left?"R":"L");
    if(id!==match[1]+hand+"-R"+suffix)return null;
    const {width:w,height:h}=moving?m.moving:m.fixed;
    if(![w,h,m.stile,m.depth].every(pos)||Math.min(w,h)<=2*m.stile)return null;
    part=hsBlanks(w,h,m.stile,m.depth,mitre).find(b=>b.suffix===suffix);
    if(moving&&(!part.size.every((v,i)=>same(v,moving.size[i]))||
      JSON.stringify(part.outline)!==JSON.stringify(moving.outline)))return null;
  }else return null;
  if(!same(part.net,cut.netLengthMm)||!pos(cut.grossLengthMm)||cut.grossLengthMm<Math.max(...part.size.slice(0,2)))return null;
  return {...part,id,role,mitre,ops:moving?.ops??[]};
}

// Intersect a rectangular groove with the convex blank in outside elevation.
// Retain the actual contact polygon instead of treating the mitre as solid stock.
export function grooveFootprint(outline,x0,x1,y0,y1){
  let poly=outline;
  for(const [k,bound,sign] of [[0,x0,1],[0,x1,-1],[1,y0,1],[1,y1,-1]]){
    const next=[];
    poly.forEach((p,i)=>{
      const q=poly[(i+1)%poly.length],a=sign*(p[k]-bound),b=sign*(q[k]-bound);
      if(a>=0)next.push(p);
      if(a*b<0)next.push(p.map((v,j)=>v+(q[j]-v)*a/(a-b)));
    });
    poly=next;
  }
  return poly;
}

// Free intervals in U with a full-width bearing surface on the finished part.
export function clampProposal(length,inset,steps,pad,margin){
  if(!pos(pad)||!Number.isFinite(margin)||margin<0||!pos(length)||!(inset>=0))return null;
  const spans=steps.map(s=>s.interval).sort((a,b)=>a[0]-b[0]);
  const end=length-inset-margin;
  let start=inset+margin;
  const slots=[];
  for(const [lo,hi] of spans){
    const stop=Math.min(end,lo-margin-1);
    if(stop-start>=pad)slots.push([start,stop]);
    start=Math.max(start,hi+margin+1);
  }
  if(end-start>=pad)slots.push([start,end]);
  if(!slots.length)return null;
  const a=Math.ceil(slots[0][0]),b=Math.floor(slots.at(-1)[1]-pad);
  if(a+pad>slots[0][1]||b<slots.at(-1)[0]||a+pad+2*margin>b)return null;
  return [a,b];
}
