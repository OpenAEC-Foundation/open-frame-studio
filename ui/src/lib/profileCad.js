// The CAD worker returns drawing coordinates (Y up). The profile editor uses Y down.
export function cadOutline(row,scale){
 if(row?.kind!=="POLYGON"||!Number.isFinite(scale)||scale<=0)throw Error("Kies een gesloten polylijn en de juiste eenheid.");
 const pts=row.pts;
 if(pts.length<3||pts.length>129||!pts.every(([x,y])=>Number.isFinite(x)&&Number.isFinite(y)))throw Error("Ongeldige hoekpunten");
 const minX=Math.min(...pts.map(p=>p[0])),maxY=Math.max(...pts.map(p=>p[1]));
 const points=pts.map(([x,y])=>[+(scale*(x-minX)).toFixed(5),+(scale*(maxY-y)).toFixed(5)]);
 const w=Math.max(...points.map(p=>p[0])),h=Math.max(...points.map(p=>p[1]));
 if(Math.min(w,h)<1||Math.max(w,h)>2000)throw Error("Controleer de schaal van de doorsnede (1–2000 mm).");
 const cross=([x,y],[a,b],[u,v])=>(a-x)*(v-y)-(b-y)*(u-x);
 const n=points.length;
 let twiceArea=0;
 for(let i=0;i<n;i++){
  const a=points[i],b=points[(i+1)%n],prev=points[(i+n-1)%n];
  if(Math.hypot(b[0]-a[0],b[1]-a[1])<.001)throw Error("Dubbel hoekpunt");
  if(Math.abs(cross(prev,a,b))<1e-8&&(prev[0]-a[0])*(b[0]-a[0])+(prev[1]-a[1])*(b[1]-a[1])>0)throw Error("Teruglopende rand");
  twiceArea+=a[0]*b[1]-b[0]*a[1];
  for(let j=i+2;j<n;j++){
   if(!i&&j===n-1)continue;
   const c=points[j],d=points[(j+1)%n];
   if([0,1].some(k=>Math.max(a[k],b[k])<Math.min(c[k],d[k])||Math.min(a[k],b[k])>Math.max(c[k],d[k])))continue;
   if(cross(a,b,c)*cross(a,b,d)<=0&&cross(c,d,a)*cross(c,d,b)<=0)throw Error("De contour snijdt zichzelf.");
  }
 }
 if(Math.abs(twiceArea)<.01)throw Error("Geen bruikbaar profielvlak");
 return {width:w,depth:h,crossSection:twiceArea<0?points.reverse():points};
}
// Import only closed inner contours strictly contained by the chosen outline.
export function cadRooms(rows,index,scale){
 const base=rows[index],outer=cadOutline(base,scale).crossSection;
 const ox=Math.min(...base.pts.map(p=>p[0])),oy=Math.max(...base.pts.map(p=>p[1]));
 function inside([x,y]){
  let odd=false;
  for(let i=0;i<outer.length;i++){
   const [a,b]=outer[i],[c,d]=outer[(i+1)%outer.length];
   if((b>y)!==(d>y)&&x<(c-a)*(y-b)/(d-b)+a)odd=!odd;
  }
  return odd
 }
 const side=([a,b],[c,d],[x,y])=>(c-a)*(y-b)-(d-b)*(x-a);
 function crosses(a,b,c,d){
  if([0,1].some(i=>Math.max(a[i],b[i])<Math.min(c[i],d[i])||Math.min(a[i],b[i])>Math.max(c[i],d[i])))return false;
  return side(a,b,c)*side(a,b,d)<=0&&side(c,d,a)*side(c,d,b)<=0
 }
 const result=[];
 if(rows.length>1500)throw Error("Selecteer een bestand met minder polylijnen");
 for(const [j,row] of rows.entries()){
  if(j===index)continue;
  try{cadOutline(row,scale)}catch{continue}
  const p=row.pts.map(([x,y])=>[(x-ox)*scale,(oy-y)*scale]);
  if(!p.every(inside)||p.some((a,i)=>outer.some((c,n)=>crosses(a,p[(i+1)%p.length],c,outer[(n+1)%outer.length]))))continue;
  result.push([...p,p[0]])
 }
 return result
}
