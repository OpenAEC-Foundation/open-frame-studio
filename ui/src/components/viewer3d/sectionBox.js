import {sectionPlane} from "./systemSection.js";

export const faces=["Links","Rechts","Onder","Boven","Buiten","Binnen"];
export const edges=Array.from({length:8},(_,a)=>[1,2,4].filter(i=>!(a&i)).map(i=>[a,a+i])).flat();
export const frameBounds=f=>[0,f.outerWidth,-f.outerHeight,0,-f.frameDepth/2,f.frameDepth/2];
export const faceOffset=(bounds,reference,i)=>(bounds[i]-reference[i])*(i%2?-1:1);
export const spans=b=>[b[1]-b[0],b[3]-b[2],b[5]-b[4]];
export function moveFace(bounds,i,delta,translate=false){
  const next=[...bounds];
  if(!Number.isFinite(delta))return next;
  if(translate){
    next[i]+=delta;
    next[i^1]+=delta;
  }else next[i]=i%2?Math.max(next[i-1]+1,next[i]+delta):Math.min(next[i+1]-1,next[i]+delta);
  return next;
}
export function boxPlanes(T,group,bounds){
  return bounds.map((value,i)=>sectionPlane(T,group,"xyz"[i>>1],value,(i%2===0)!==(i>=4)));
}

// Project in CSS pixels. The frame group is mirrored in X for the exterior view.
export function projectBox(T,group,camera,bounds,w,h){
  group.updateWorldMatrix(true,false);
  camera.updateMatrixWorld();
  const matrix=new T.Matrix4().multiplyMatrices(camera.projectionMatrix,camera.matrixWorldInverse).multiply(group.matrixWorld);
  const inverse=matrix.clone().invert();
  const center=spans(bounds).map((v,i)=>bounds[i*2]+v/2);
  const clip=point=>new T.Vector4(...point,1).applyMatrix4(matrix);
  const screen=q=>[(1+q.x/q.w)*w/2,(1-q.y/q.w)*h/2];
  const corners=Array.from({length:8},(_,bits)=>screen(clip(center.map((_,j)=>bounds[2*j+((bits>>j)&1)]))));
  const c=clip(center);
  const mid=screen(c);
  const unit=Math.max(0.001,Math.hypot(matrix.elements[0]*w,matrix.elements[4]*w,matrix.elements[8]*w)/(2*Math.abs(c.w)));
  const free=(dx,dy)=>{
    const p=new T.Vector4(c.x+dx*2*c.w/w,c.y-dy*2*c.w/h,c.z,c.w).applyMatrix4(inverse);
    return [p.x,p.y,p.z].map((v,j)=>v/p.w-center[j]);
  };
  const handles=faces.map((label,i)=>{
    const axis=i>>1, sign=i%2?1:-1;
    const pos=center.slice();
    pos[axis]=bounds[i];
    const q=clip(pos);
    const anchor=screen(q);
    const column=new T.Vector4().fromArray(matrix.elements,axis*4);
    let dx=(column.x-column.w*q.x/q.w)*w/(2*q.w);
    let dy=-(column.y-column.w*q.y/q.w)*h/(2*q.w);
    let length=Math.hypot(dx,dy);
    // When looking straight down an axis its two grips coincide. Separate
    // them diagonally and give them a stable screen-space drag direction.
    const endOn=length<unit*0.2;
    if(endOn){dx=unit*Math.SQRT1_2;dy=-dx;length=unit}
    const ux=dx/length,uy=dy/length;
    const distance=Math.max(18,44-sign*((anchor[0]-mid[0])*ux+(anchor[1]-mid[1])*uy));
    const at=[anchor[0]+sign*ux*distance,anchor[1]+sign*uy*distance];
    const delta=(x,y)=>{
      const pixels=x*ux+y*uy;
      const divisor=endOn?length:Math.max(length*.15,length-pixels*column.w/q.w);
      return pixels/divisor;
    };
    return {label,anchor,at,delta,angle:Math.atan2(sign*uy,sign*ux)*180/Math.PI};
  });
  // Keep the grips accessible on small models, parallel faces and high zoom.
  const occupied=[];
  function place(p){
    const limit=(v,d)=>Math.min(d-18,Math.max(18,v));
    const x=limit(p[0],w),y=limit(p[1],h);
    for(let n=0;n<64;n++){
      const a=n*Math.PI/4,r=Math.ceil(n/8)*35;
      const xy=[limit(x+r*Math.cos(a),w),limit(y+r*Math.sin(a),h)];
      if(!occupied.some(([u,v])=>Math.hypot(u-xy[0],v-xy[1])<32)){occupied.push(xy);return xy}
    }
    return [x,y];
  }
  const grip=place(mid);
  for(const handle of handles)handle.at=place(handle.at);
  return {corners,handles,grip,free};
}
