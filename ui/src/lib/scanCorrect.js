// Project a rectangular grid onto four measured page corners (clockwise from top left).
export function rectify(image,{points,width,height}){
 const {width:w,height:h,data}=image;
 if(![width,height].every(n=>Number.isSafeInteger(n)&&n>=200&&n<=12000))
  throw Error("Vul beide buitenmaten in hele mm in (200–12000).");
 if(points.length!==4||!points.every(([x,y])=>x>=0&&y>=0&&x<=w&&y<=h))
  throw Error("Wijs vier hoeken op de onderlegger aan.");
 const edge=points.map(([x,y],i)=>[points[(i+1)%4][0]-x,points[(i+1)%4][1]-y]);
 const lengths=edge.map(([x,y])=>Math.hypot(x,y));
 if(edge.some(([x,y],i)=>{
  const j=(i+1)%4,[u,v]=edge[j];
  return lengths[i]<24||x*v-y*u<.25*lengths[i]*lengths[j]
 }))throw Error("Kies vanaf linksboven vier duidelijke hoeken met de klok mee.");
 const [[x0,y0],[x1,y1],[x2,y2],[x3,y3]]=points;
 const a=x1-x2,b=x3-x2,c=x0-x1+x2-x3,d=y1-y2,e=y3-y2,f=y0-y1+y2-y3;
 const det=a*e-b*d,g=(c*e-b*f)/det,k=(a*f-c*d)/det;
 const scale=Math.max(Math.max(width,height)/2400,Math.min(width/(lengths[0]+lengths[2]),height/(lengths[1]+lengths[3])));
 const W=Math.round(width/scale),H=Math.round(height/scale);
 if(Math.min(W,H)<30)throw Error("Te weinig beeldpunten voor deze uitsnede.");
 const output=new Uint8ClampedArray(W*H*4).fill(255);
 function grey(i){
  return 255-(255-(data[i]*.3+data[i+1]*.6+data[i+2]*.1))*data[i+3]/255
 }
 for(let y=0;y<H;y++)for(let x=0;x<W;x++){
  const u=(x+.5)/W,v=(y+.5)/H,z=1+u*g+v*k;
  const px=Math.max(0,Math.min(w-1.001,((x1*(1+g)-x0)*u+(x3*(1+k)-x0)*v+x0)/z-.5));
  const py=Math.max(0,Math.min(h-1.001,((y1*(1+g)-y0)*u+(y3*(1+k)-y0)*v+y0)/z-.5));
  const i=4*(Math.floor(py)*w+Math.floor(px)),dx=px%1,dy=py%1;
  const val=(1-dy)*((1-dx)*grey(i)+dx*grey(i+4))+dy*((1-dx)*grey(i+4*w)+dx*grey(i+4*w+4));
  const n=4*(y*W+x);
  output[n]=output[n+1]=output[n+2]=val;
 }
 return {image:{data:output,width:W,height:H},scale}
}

// Remove isolated ink and bridge one-pixel dropouts along straight strokes.
export function cleanMask(mask,w){
 const source=mask.slice();
 for(let i=w+1;i<mask.length-w-1;i++){
  if(i%w===0||i%w===w-1)continue;
  if(!source[i]){
   if(source[i-1]&&source[i+1]||source[i-w]&&source[i+w])mask[i]=1;
  }else if(!source[i-1]&&!source[i+1]&&!source[i-w]&&!source[i+w]&&
   !source[i-w-1]&&!source[i-w+1]&&!source[i+w-1]&&!source[i+w+1])mask[i]=0
 }
}
