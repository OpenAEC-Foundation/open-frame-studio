// IFC mesh coordinates in metres (Y up), OFS coordinates in mm (Z up).
export function openings(api,model,types){
 const list=type=>{const ids=api.GetLineIDsWithType(model,type);return Array.from({length:ids.size()},(_,i)=>ids.get(i))};
 const fills=new Map(),walls=new Map();
 for(const id of list(types.IFCRELFILLSELEMENT)){
  const rel=api.GetLine(model,id);
  const guid=api.GetLine(model,rel.RelatedBuildingElement.value)?.GlobalId?.value;
  if(guid)fills.set(rel.RelatingOpeningElement.value,guid);
 }
 for(const id of list(types.IFCRELVOIDSELEMENT)){
  const rel=api.GetLine(model,id);
  walls.set(rel.RelatedOpeningElement.value,rel.RelatingBuildingElement.value);
 }
 const result=[];
 let total=0;
 for(const id of list(types.IFCOPENINGELEMENT)){
  const mesh=api.GetFlatMesh(model,id),points=[];
  try{
   for(let j=0;j<mesh.geometries.size();j++){
    const ref=mesh.geometries.get(j),t=ref.flatTransformation,g=api.GetGeometry(model,ref.geometryExpressID);
    try{
     const v=api.GetVertexArray(g.GetVertexData(),g.GetVertexDataSize());
     for(let i=0;i<v.length;i+=6){
      if(++total>1500000)throw Error("Te veel sparingspunten. Splits het IFC-model.");
      const at=a=>1000*(t[a]*v[i]+t[a+4]*v[i+1]+t[a+8]*v[i+2]+t[a+12]);
      points.push([at(0),-at(2),at(1)]);
     }
    }finally{g.delete()}
   }
  }finally{mesh.delete?.()}
  if(points.length)result.push({id,guid:fills.get(id),wall:walls.get(id),points});
 }
 return result;
}
export function geometryKey(i){return JSON.stringify([i.width,i.height,i.depth,i.placement.x,i.placement.y,i.placement.z,i.placement.orientation])}
export function fitOpening(instance,frame,holes){
 const {x,y,z,orientation}=instance.placement;
 const s=Math.sin(orientation*Math.PI/180),c=Math.cos(orientation*Math.PI/180);
 const w=frame.outerWidth,h=frame.outerHeight,d=frame.frameDepth;
 const candidates=[];
 for(const hole of holes){
  if(hole.guid&&hole.guid!==instance.guid)continue;
  const linked=!!hole.guid&&hole.guid===instance.guid;
  let l=Infinity,r=-Infinity,b=Infinity,t=-Infinity,min=Infinity,max=-Infinity;
  for(const [a,e,f] of hole.points){
   const u=(a-x)*c+(e-y)*s,v=(e-y)*c-(a-x)*s;
   l=Math.min(l,u);r=Math.max(r,u);b=Math.min(b,f-z);t=Math.max(t,f-z);min=Math.min(min,v);max=Math.max(max,v);
  }
  const gaps=[-l,r-w,t-h,-b];
  if(!gaps.every(Number.isFinite)||r-l<1||t-b<1)continue;
  if(!linked&&(Math.max(...gaps.map(Math.abs))>250||min>d+100||max< -100))continue;
  candidates.push({id:hole.id,wall:hole.wall,linked,gaps:gaps.map(v=>Math.round(v)),depth:Math.round(max-min),front:Math.round(-min),back:Math.round(max-d)});
 }
 const explicit=candidates.filter(r=>r.linked);
 const possible=explicit.length?explicit:candidates;
 if(possible.length>1&&possible.every(o=>o.gaps.every((g,i)=>g===possible[0].gaps[i])))
  return {gaps:possible[0].gaps,options:possible,shared:true};
 return possible.length===1?possible[0]:{options:possible,issue:possible.length?"Meerdere mogelijke sparingen":"Geen eenduidige sparing"};
}