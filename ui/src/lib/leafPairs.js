import {Matrix3,Vector3} from "three";
import {OBB} from "three/examples/jsm/math/OBB.js";
import {hung,pose} from "./sweep3d.js";

// Leaves that move at the same time: every pair whose reach overlaps, at every
// combination of their angles in steps of 2 degrees.
export const STEP=2;
const SLACK=1; // mm off every side, so leaves that only touch are free

function solids(spec){
 const {ox,oy,solids:list}=hung(spec);
 const bodies=list.map(b=>({
  mid:new Vector3((b.x[0]+b.x[1])/2,(b.y[0]+b.y[1])/2,(b.z[0]+b.z[1])/2),
  half:new Vector3(...[b.x,b.y,b.z].map(([p,q])=>Math.max(.1,(q-p)/2-SLACK)))
 }));
 const n=Math.max(1,Math.round(spec.angle/STEP));
 return Array.from({length:n+1},(_,i)=>{
  const deg=i/n*spec.angle,{plan,lean}=pose(spec,deg);
  const c=Math.cos(plan),s=Math.sin(plan),u=Math.cos(lean),v=Math.sin(lean);
  // the inverse of the turn a triangle gets in the check against the building
  const m=new Matrix3().set(c,-s*u,-s*v, s,c*u,c*v, 0,-v,u);
  return {deg,obbs:bodies.map(b=>new OBB(b.mid.clone().applyMatrix3(m).add(new Vector3(ox,oy,spec.bottom)),b.half,m))};
 });
}
const touch=(p,q)=>p.obbs.some(a=>q.obbs.some(b=>a.intersectsOBB(b)));
const reach=s=>Math.hypot(s.w,2*s.t+80,s.tilt?s.top-s.bottom:0)+60;
function near(a,b){
 const lean=s=>s.tilt?s.w:0;
 return Math.hypot(a.ox-b.ox,a.oy-b.oy)<=reach(a)+reach(b)+lean(a)+lean(b)&&a.bottom-60<b.top&&b.bottom-60<a.top;
}

/** One pair: null when the leaves pass each other freely. */
export function pairContact(a,b,A=solids(a),B=solids(b)){
 const closed=touch(A[0],B[0]);
 let first=null;
 // leaves over each other when closed (a rebated pair) open one after the
 // other; from 10 degrees on they count as well
 const skip=(p,q)=>closed&&(p.deg<=10||q.deg<=10);
 for(let sum=0;!first&&sum<=A.length+B.length-2;sum++)
  for(let i=Math.max(0,sum-B.length+1);i<=Math.min(sum,A.length-1);i++){
   const p=A[i],q=B[sum-i];
   if(!skip(p,q)&&touch(p,q)){first=[p.deg,q.deg];break;}
  }
 if(!first)return null;
 const openA=A.at(-1),openB=B.at(-1);
 return {first,both:touch(openA,openB),
  whenAOpen:B.find(q=>touch(openA,q))?.deg??null,whenBOpen:A.find(p=>touch(p,openB))?.deg??null};
}

/** The pairs of a project. Frames without a place in the building are only
 * tested within themselves. */
export function leafPairs(rows){
 // anySide: the hinge side is known, inward or outward not yet
 const usable=rows.filter(r=>r.spec&&(!r.unknown||r.anySide));
 const sides=r=>r.unknown?[true,false]:[r.spec.inward];
 if(usable.length>500)throw Error("Kies ten hoogste 500 vleugels");
 const cache=new Map(),turned=(r,inward)=>({...r.spec,inward});
 const of=(r,inward)=>{const key=usable.indexOf(r)+(inward?"i":"o");if(!cache.has(key))cache.set(key,solids(turned(r,inward)));return cache.get(key)};
 const found=[];let tested=0;
 for(let i=0;i<usable.length;i++)for(let j=i+1;j<usable.length;j++){
  const a=usable[i],b=usable[j];
  if(a.key===b.key?a.index===b.index:a.key===a.id||b.key===b.id)continue;
  if(!near(a.spec,b.spec))continue;
  if(++tested>2000)throw Error("Te veel vleugels bij elkaar voor deze proef. Splits het project.");
  for(const p of sides(a))for(const q of sides(b)){
   // leaves of one frame that are both undecided turn to the same side
   if(a.key===b.key&&a.unknown&&b.unknown&&p!==q)continue;
   const contact=pairContact(turned(a,p),turned(b,q),of(a,p),of(b,q));
   if(contact)found.push({a,b,inward:[p,q],assumed:!!(a.unknown||b.unknown),...contact});
  }
 }
 return {tested,skipped:rows.length-usable.length,found};
}
