// Distances are measured from the outside of the frame stock (u=0),
// independent of the facade setback along the depth axis v.
export const finishNames={trim:"Aftimmerlat",lining:"Dagkantbekleding",sill:"Vensterbank",apron:"Neuslijst"};
export function finishDefault(kind,wall,depth,innerGap=0){
  const back=(wall.outerLeafMm||0)+(wall.cavityMm||0)+(wall.innerLeafMm||0)-(wall.neggeMm||0);
  const end=Math.max(depth+40,back);
  const u=-innerGap;
  const [offset,start,thickness,width]={
    trim:[u-35,end,55,12],
    lining:[u,depth,12,end-depth],
    sill:[u,depth,22,end-depth+35],
    apron:[u-30,end+20,30,15],
  }[kind];
  return {kind,offset,start,thickness,width};
}
export function finishRects(detail,side){
  return (detail?.finishes||[]).flatMap((f,index)=>{
    if(!Object.hasOwn(finishNames,f.kind)||side!==3&&f.kind==="sill"||
       ![f.offset,f.start,f.thickness,f.width].every(Number.isFinite)||f.thickness<=0||f.width<=0)return [];
    return [{...f,index,x:f.offset,z:f.start,t:f.thickness,d:f.width}];
  });
}
export function gapOf(detail,kind,automatic){
  const value=detail?.gaps?.[kind];
  return Number.isFinite(value)&&value>=0?value:Math.max(0,automatic);
}
// Sweep depth boundaries. Each band of insulation ends at the first piece
// of stock it meets, rather than losing the full length of a partial notch.
export function wallBands(z,d,gap,blocks=[]){
  const cuts=[...new Set([z,z+d,...blocks.flatMap(b=>[b.z,b.z+b.d]).filter(v=>v>z&&v<z+d)])].sort((a,b)=>a-b);
  const result=[];
  for(let i=1;i<cuts.length;i++){
    const a=cuts[i-1],b=cuts[i];
    const g=Math.max(gap,...blocks.filter(r=>r.z<b&&r.z+r.d>a&&r.t>0&&r.d>0).map(r=>-r.x));
    if(result.at(-1)?.gap===g)result.at(-1).end=b;
    else result.push({start:a,end:b,gap:g});
  }
  return result;
}
export function bandContour(bands,far){
  return [[-far,bands[0].start],...bands.flatMap(({start,end,gap})=>[[-gap,start],[-gap,end]]),[-far,bands.at(-1).end]];
}
// Subdivide a wall ring at every change of reveal on any of its four sides.
export function wallStrips(outer,edges,start,end){
  const cuts=[...new Set([start,end,...edges.flatMap(b=>b.flatMap(v=>[v.start,v.end])).filter(z=>z>start&&z<end)])].sort((a,b)=>a-b);
  return cuts.slice(1).flatMap((z1,i)=>{
    const z=cuts[i],d=z1-z;
    const [l,r,t,b]=edges.map(bands=>bands.find(v=>v.start<=z&&v.end>=z1)?.gap||0);
    const {x,y,width:w,height:h}=outer;
    const left=Math.max(l+50,300),right=Math.max(r+50,300);
    return [
      {x:x-left,y:y-Math.max(200,t+50),width:w+left+right,height:Math.max(200-t,50)},
      {x:x-left,y:y+h+b,width:w+left+right,height:Math.max(200-b,50)},
      {x:x-left,y:y-t,width:left-l,height:h+t+b},
      {x:x+w+r,y:y-t,width:right-r,height:h+t+b}
    ].map(rect=>({rect,z,d}));
  });
}
