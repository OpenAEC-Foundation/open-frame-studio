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
 const layers=new Map(),hosts=new Set(walls.values());
 if(types.IFCSIUNIT&&types.IFCRELASSOCIATESMATERIAL){
  const u=list(types.IFCSIUNIT).map(id=>api.GetLine(model,id)).find(v=>v?.UnitType?.value==="LENGTHUNIT"&&v.Name?.value==="METRE");
  const scale=u?({MILLI:1,CENTI:10,DECI:100,NONE:1000})[u.Prefix?.value??"NONE"]:null;
  if(scale)for(const id of list(types.IFCRELASSOCIATESMATERIAL)){
   const rel=api.GetLine(model,id),ids=rel?.RelatedObjects?.map(o=>o.value).filter(i=>hosts.has(i));
   if(!ids?.length||!rel.RelatingMaterial?.value)continue;
   let material=api.GetLine(model,rel.RelatingMaterial.value);
   if(material?.ForLayerSet)material=api.GetLine(model,material.ForLayerSet.value);
   if(!material?.MaterialLayers?.length)continue;
   const data=material.MaterialLayers.map(r=>{
    const item=api.GetLine(model,r.value);
    const name=item?.Name?.value||(item?.Material?.value&&api.GetLine(model,item.Material.value)?.Name?.value)||"Onbenoemd";
    return {name,mm:Math.round(Number(item?.LayerThickness?.value)*scale*100)/100}
   });
   if(data.every(v=>Number.isFinite(v.mm)&&v.mm>0))for(const host of ids)layers.set(host,data)
  }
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
  if(points.length){
   const wall=walls.get(id);
   const name=wall?api.GetLine(model,wall)?.Name?.value:null;
   result.push({id,guid:fills.get(id),wall,layers:layers.get(wall),wallName:typeof name==="string"?name:"",points});
  }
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
  const overlap=Math.max(0,Math.min(max,d)-Math.max(min,0));
  candidates.push({id:hole.id,wall:hole.wall,wallName:hole.wallName,layers:hole.layers,linked,overlap:Math.round(overlap),start:min,end:max,gaps:gaps.map(v=>Math.round(v)||0),depth:Math.round(max-min),front:Math.round(-min),back:Math.round(max-d)});
 }
 const explicit=candidates.filter(r=>r.linked);
 const possible=explicit.length?explicit:candidates;
 if(possible.length>1&&possible.every(o=>o.gaps.every((g,i)=>g===possible[0].gaps[i])))
  return {gaps:possible[0].gaps,options:possible,shared:true};
 // Only combine distinct walls that tile the whole frame depth.
 // Oversized overlapping void solids are insufficient evidence of separate layers.
 if(!explicit.length&&possible.length>1&&d>0){
  const layers=possible.filter(o=>o.end>0.01&&o.start<d-0.01).sort((a,b)=>a.start-b.start);
  const complete=layers.length&&layers[0].start<=0.01&&layers.at(-1).end>=d-0.01;
  if(complete&&layers.every((o,i)=>o.wall&&o.end>o.start&&(!i||Math.abs(o.start-layers[i-1].end)<=0.01))
     &&new Set(layers.map(o=>o.wall)).size===layers.length){
   return {layered:true,options:possible,active:layers.map(o=>o.id),
    gaps:layers[0].gaps.map((_,j)=>Math.min(...layers.map(o=>o.gaps[j])))};
  }
 }
 return possible.length===1?possible[0]:{options:possible,issue:possible.length?"Meerdere mogelijke sparingen":"Geen eenduidige sparing"};
}