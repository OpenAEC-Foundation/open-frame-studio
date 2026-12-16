// Closed cubic Hermite interpolation with per-vertex corner flags.
// Coordinates are relative to the reference image until explicitly fitted.
export function tracedPath(nodes){
  const n=nodes.length;
  if(n<3)return nodes.map(p=>[p.x,p.y]);
  const points=[];
  for(let i=0;i<n;i++){
    const a=nodes[(i+n-1)%n],b=nodes[i],c=nodes[(i+1)%n],d=nodes[(i+2)%n];
    const steps=b.smooth||c.smooth?Math.floor(100/n):1;
    for(let j=0;j<steps;j++){
      const t=j/steps,u=1-t;
      points.push(["x","y"].map(key=>{
        const p=b[key]+(b.smooth?(c[key]-a[key])/6:0);
        const q=c[key]-(c.smooth?(d[key]-b[key])/6:0);
        return u**3*b[key]+3*t*u*u*p+3*t*t*u*q+t**3*c[key];
      }));
    }
  }
  return points;
}

export function fitTrace(nodes,w,h){
  if(nodes.length<3||nodes.length>32||!(w>0&&h>0))throw Error("Kies 3 tot 32 punten.");
  const pts=tracedPath(nodes);
  const ranges=[0,1].map(i=>{
    const v=pts.map(p=>p[i]);
    return [Math.min(...v),Math.max(...v)];
  });
  const result=pts.map(p=>p.map((v,i)=>{
    const [lo,hi]=ranges[i];
    if(!(hi-lo>1e-6))throw Error("Geef de contour breedte en hoogte.");
    return Math.round((v-lo)/(hi-lo)*(i?h:w)*10)/10;
  }));
  const turn=([x,y],[a,b],[c,d])=>(a-x)*(d-y)-(b-y)*(c-x);
  const n=result.length;
  let area=0;
  for(let i=0;i<n;i++){
    const a=result[i],b=result[(i+1)%n];
    if(Math.hypot(a[0]-b[0],a[1]-b[1])<.1)throw Error("Verplaats samenvallende punten.");
    area+=a[0]*b[1]-a[1]*b[0];
    for(let j=i+2;j<n;j++){
      if(!i&&j===n-1)continue;
      const c=result[j],d=result[(j+1)%n];
      if(turn(a,b,c)*turn(a,b,d)<=0&&turn(c,d,a)*turn(c,d,b)<=0&&
        [0,1].every(k=>Math.min(a[k],b[k])<=Math.max(c[k],d[k])&&Math.min(c[k],d[k])<=Math.max(a[k],b[k])))
        throw Error("De contour kruist zichzelf.");
    }
  }
  if(Math.abs(area)<1)throw Error("De contour heeft geen oppervlak.");
  return area>0?result.reverse():result;
}