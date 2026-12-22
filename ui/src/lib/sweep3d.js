import {Box3,Vector3,Triangle} from "three";
import {leafData,movingIndices} from "./leafData.js";
export function handing(k,index,cells=leafData(k)){
 const ix=movingIndices(cells)[index];
 const c=cells[ix],direction=c?.openingDirection,hinge=c?.hinge??k.studio?.cells?.[ix]?.hinge??direction;
 return {right:hinge==="right",inward:direction==="inward",tilt:c?.panelType==="tilt",supported:["door","turn","tilt","turn_tilt"].includes(c?.panelType),
 unknown:!["inward","outward"].includes(direction)||c?.panelType!=="tilt"&&!["left","right"].includes(hinge)}
}
export function sweepSpec(i,p,right,angle,inward,tilt=false,boxes=[]){
 if(tilt)right=false;
 const xs=p.path.map(v=>v[0]),ys=p.path.map(v=>v[1]);
 const x=right?Math.max(...xs):Math.min(...xs),y=p.offset+p.depth/2;
 const a=i.placement.orientation*Math.PI/180,c=Math.cos(a),s=Math.sin(a);
 const ox=i.placement.x+x*c-y*s,oy=i.placement.y+x*s+y*c;
 const bottom=i.placement.z+i.height-Math.max(...ys),top=i.placement.z+i.height-Math.min(...ys);
 const w=Math.max(...xs)-Math.min(...xs),t=p.depth/2;
 if(![ox,oy,bottom,top,w,t,angle].every(Number.isFinite)||w<=0||t<=0||angle<0||angle>180)throw Error("Controleer vleugelgeometrie");
 return {ox,oy,bottom,top,w,t,a,angle,right,inward,tilt,boxes,guid:i.key,componentGuids:i.componentGuids??[]}
}
/** The turn of a leaf at an angle: its direction in plan and its lean. */
export function pose({a,right,inward,tilt},deg){
 const turn=(inward?1:-1)*(right?-1:1)*deg*Math.PI/180;
 return tilt?{plan:a,lean:turn}:{plan:a+(right?Math.PI:0)+turn,lean:0};
}
/** The leaf on its hinges: the axis lies on the face at the side it opens to,
 * so an open leaf stands clear of the post. The solids are in its own axes. */
export function hung({ox,oy,bottom,top,w,t,a,right,inward,boxes=[]}){
 const d=inward?t:-t,shift=right?d:-d;
 return {ox:ox-Math.sin(a)*d,oy:oy+Math.cos(a)*d,
  solids:[{x:[0,w],y:[-t,t],z:[0,top-bottom]},...boxes].map(b=>({x:b.x,y:b.y.map(v=>v+shift),z:b.z}))};
}
export function checker(spec){
 const {bottom,top,a,angle,right,inward,tilt}=spec,{ox,oy,solids}=hung(spec);
 // how far the leaf and what is on it reach from the hinge axis
 const deep=Math.max(...solids.flatMap(b=>b.y.map(Math.abs)));
 const wide=Math.max(...solids.map(b=>b.x[1])),high=Math.max(...solids.map(b=>b.z[1]));
 const limit=Math.hypot(wide,deep,tilt?high:0),m=new Vector3(ox,oy,bottom);
 const range=new Box3(new Vector3(ox-limit,oy-limit,bottom-(tilt?limit:0)),new Vector3(ox+limit,oy+limit,Math.max(top,bottom+high)+(tilt?deep:0)));
 const locals=solids.map(b=>new Box3(new Vector3(b.x[0],b.y[0],b.z[0]),new Vector3(b.x[1],b.y[1],b.z[1])));
 const tri=new Triangle(),box=new Box3();
 // Enclose every intermediate pose with a padded local box. Maximum
 // displacement to the nearest sample is 2 R sin(step/4).
 const steps=Math.max(1,Math.ceil(angle/.5));
 const radius=Math.hypot(tilt?high:wide,deep);
 const padding=2*radius*Math.sin(angle*Math.PI/720/steps);
 for(const local of locals)local.expandByVector(tilt?new Vector3(0,padding,padding):new Vector3(padding,padding,0));
 range.expandByScalar(padding);
 const rotations=Array.from({length:steps+1},(_,n)=>{
  const deg=n/steps*angle,r=a+(right?Math.PI:0)+(inward?1:-1)*(right?-1:1)*deg*Math.PI/180;
  return {deg,c:Math.cos(tilt?a:r),s:Math.sin(tilt?a:r),u:Math.cos(r-a),v:Math.sin(r-a)}
 });
 const check=(triangle,until=181)=>{
  if(!range.intersectsBox(box.setFromPoints(triangle)))return null;
  for(const {deg,c,s,u,v:sin} of rotations){
   if(deg>=until)break;
   for(const [j,v] of [tri.a,tri.b,tri.c].entries()){
    v.copy(triangle[j]).sub(m);v.set(c*v.x+s*v.y,-s*v.x+c*v.y,v.z);
    if(tilt)v.set(v.x,u*v.y-sin*v.z,sin*v.y+u*v.z);
   }
   if(locals.some(local=>local.intersectsTriangle(tri)))return Math.max(0,deg-angle/steps/2)
  }
  return null
 };
 check.range=range;
 return check
}
