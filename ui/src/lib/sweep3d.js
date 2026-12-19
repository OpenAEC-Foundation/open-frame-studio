import {Box3,Vector3,Triangle} from "three";
export function handing(k,index){
 const ix=k.cells.map((c,j)=>["door","turn","tilt","turn_tilt","top_hung","bottom_hung","sliding","lift_slide","pivot"].includes(c.panelType)?j:-1).filter(j=>j>=0)[index];
 const c=k.cells[ix],direction=c?.openingDirection,hinge=k.studio?.cells?.[ix]?.hinge??direction;
 return {right:hinge==="right",inward:direction==="inward",tilt:c?.panelType==="tilt",supported:["door","turn","tilt","turn_tilt"].includes(c?.panelType),
 unknown:!["inward","outward"].includes(direction)||c?.panelType!=="tilt"&&!["left","right"].includes(hinge)}
}
export function sweepSpec(i,p,right,angle,inward,tilt=false){
 if(tilt)right=false;
 const xs=p.path.map(v=>v[0]),ys=p.path.map(v=>v[1]);
 const x=right?Math.max(...xs):Math.min(...xs),y=p.offset+p.depth/2;
 const a=i.placement.orientation*Math.PI/180,c=Math.cos(a),s=Math.sin(a);
 const ox=i.placement.x+x*c-y*s,oy=i.placement.y+x*s+y*c;
 const bottom=i.placement.z+i.height-Math.max(...ys),top=i.placement.z+i.height-Math.min(...ys);
 const w=Math.max(...xs)-Math.min(...xs),t=p.depth/2;
 if(![ox,oy,bottom,top,w,t,angle].every(Number.isFinite)||w<=0||t<=0||angle<0||angle>180)throw Error("Controleer vleugelgeometrie");
 return {ox,oy,bottom,top,w,t,a,angle,right,inward,tilt,guid:i.key,componentGuids:i.componentGuids??[]}
}
export function checker({ox,oy,bottom,top,w,t,a,angle,right,inward,tilt}){
 const limit=Math.hypot(w,t,tilt?top-bottom:0),m=new Vector3(ox,oy,bottom);
 const range=new Box3(new Vector3(ox-limit,oy-limit,bottom-(tilt?limit:0)),new Vector3(ox+limit,oy+limit,top+(tilt?t:0)));
 const local=new Box3(new Vector3(0,-t,0),new Vector3(w,t,top-bottom));
 const tri=new Triangle(),box=new Box3();
 // Enclose every intermediate pose with a padded local box. Maximum
 // displacement to the nearest sample is 2 R sin(step/4).
 const steps=Math.max(1,Math.ceil(angle/.5));
 const radius=Math.hypot(tilt?top-bottom:w,t);
 const padding=2*radius*Math.sin(angle*Math.PI/720/steps);
 local.expandByVector(tilt?new Vector3(0,padding,padding):new Vector3(padding,padding,0));
 range.expandByScalar(padding);
 const rotations=Array.from({length:steps+1},(_,n)=>{
  const deg=n/steps*angle,r=a+(right?Math.PI:0)+(inward?1:-1)*(right?-1:1)*deg*Math.PI/180;
  return {deg,c:Math.cos(tilt?a:r),s:Math.sin(tilt?a:r),u:Math.cos(r-a),v:Math.sin(r-a)}
 });
 return (triangle,until=181)=>{
  if(!range.intersectsBox(box.setFromPoints(triangle)))return null;
  for(const {deg,c,s,u,v:sin} of rotations){
   if(deg>=until)break;
   for(const [j,v] of [tri.a,tri.b,tri.c].entries()){
    v.copy(triangle[j]).sub(m);v.set(c*v.x+s*v.y,-s*v.x+c*v.y,v.z);
    if(tilt)v.set(v.x,u*v.y-sin*v.z,sin*v.y+u*v.z);
   }
   if(local.intersectsTriangle(tri))return Math.max(0,deg-angle/steps/2)
  }
  return null
 }
}
