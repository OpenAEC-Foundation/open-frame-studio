import {fittingDrawing} from "./hardwareDrawing.js";

// What sticks out of a leaf, as boxes beside its rectangular volume, in mm:
// x from the hinge side along the leaf, y across it from the middle of its
// thickness, z up from its underside. Only parts on a face of the leaf count;
// parts in the rebate stay within the leaf and the frame.
const face=(t,sign,offset,height)=>sign>0?[t+offset,t+offset+height]:[-t-offset-height,-t-offset];

/** The usual lever handle, for a leaf the core places no fittings on (timber). */
export function assumedHandle(leaf,door){
 const {w,t,h}=leaf;
 if(w<250||h<300)return [];
 const z=door&&h>1500?1050:h/2,x1=w-45,x0=Math.max(20,x1-130);
 return (door?[1,-1]:[1]).map(sign=>({name:"kruk (aangenomen)",x:[x0,x1],y:face(t,sign,0,55),z:[z-12,z+12]}));
}

/** The fittings of one leaf where the core placed them. */
export function placedHardware(leaf,fittings){
 const {left,right,bottom,t,hingeRight,h}=leaf;
 return (fittings.components??[]).flatMap(part=>{
  if(part.mount==="frame")return [];
  const drawing=fittingDrawing(part,fittings.set);
  if(!drawing||drawing.face==="rebate")return [];
  const [px,py]=part.position,[tx,ty]=part.tangent;
  const signs=drawing.bothFaces?[1,-1]:[drawing.face==="opening"&&fittings.opensOutward?-1:1];
  return signs.flatMap(sign=>drawing.boxes.map(([along,inward,offset,length,width,height])=>{
   const cx=px+along*tx-inward*ty,cy=py+along*ty+inward*tx;
   const rx=(Math.abs(tx)*length+Math.abs(ty)*width)/2,ry=(Math.abs(ty)*length+Math.abs(tx)*width)/2;
   const x=hingeRight?[right-cx-rx,right-cx+rx]:[cx-rx-left,cx+rx-left];
   return {name:"beslag",x,y:face(t,sign,offset,height),z:[Math.max(-50,bottom-cy-ry),Math.min(h+50,bottom-cy+ry)]};
  }));
 });
}

/** The boxes of a leaf part of the preview in one frame. */
export function leafBoxes(part,cell,geometry,hingeRight,door){
 const xs=part.path.map(v=>v[0]),ys=part.path.map(v=>v[1]);
 const left=Math.min(...xs),right=Math.max(...xs),top=Math.min(...ys),bottom=Math.max(...ys);
 const leaf={left,right,bottom,w:right-left,h:bottom-top,t:part.depth/2,hingeRight};
 const list=geometry?.cellRects?.find(c=>c.cellIndex===cell)?.hardwareLeaves??[];
 const own=list.filter(f=>!f.issue&&f.components?.length&&(list.length===1||f.components.some(c=>c.mount!=="frame"&&c.position[0]>=left-5&&c.position[0]<=right+5)));
 const boxes=own.length?own.flatMap(f=>placedHardware(leaf,{...f,components:f.components.filter(c=>c.position[0]>=left-30&&c.position[0]<=right+30)})):assumedHandle(leaf,door);
 // the axes of a right hung leaf run the other way round, across as well
 return hingeRight?boxes.map(b=>({...b,y:[-b.y[1],-b.y[0]]})):boxes;
}
