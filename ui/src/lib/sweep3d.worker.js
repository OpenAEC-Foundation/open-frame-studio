import * as W from "web-ifc";
import wasm from "web-ifc/web-ifc.wasm?url";
import {Vector3} from "three";
import {checker} from "./sweep3d.js";
self.onmessage=async({data:{bytes,spec}})=>{
 const api=new W.IfcAPI();let model;
 try{
  await api.Init(()=>new URL(wasm,self.location.href).href,true);
  model=api.OpenModel(bytes,{COORDINATE_TO_ORIGIN:false});
  if(model<0)throw Error("IFC onleesbaar");
  const check=checker(spec),hits=[];
  let tested=0,total=0;
  // Exclude the replaced IFC assembly by GUID, including curtain wall panels
  // and mullions. Express IDs are local to the file and cannot be reused.
  const excluded=new Set(),children=new Map();
  for(const type of [W.IFCRELAGGREGATES,W.IFCRELNESTS]){
   const ids=api.GetLineIDsWithType(model,type);
   for(let j=0;j<ids.size();j++){
    const rel=api.GetLine(model,ids.get(j)),parent=rel.RelatingObject?.value;
    if(!parent)continue;
    children.set(parent,[...(children.get(parent)??[]),...rel.RelatedObjects.map(v=>v.value)])
   }
  }
  function skip(id){if(excluded.has(id))return;excluded.add(id);for(const n of children.get(id)??[])skip(n)}
  for(const type of [W.IFCWINDOW,W.IFCDOOR,W.IFCCURTAINWALL,W.IFCELEMENTASSEMBLY]){
   const ids=api.GetLineIDsWithType(model,type);
   for(let j=0;j<ids.size();j++){
    const id=ids.get(j);
    const guid=api.GetLine(model,id)?.GlobalId?.value;
    if(guid&&(guid===spec.guid||spec.componentGuids.includes(guid)))skip(id)
   }
  }
  const types=[W.IFCWINDOW,W.IFCDOOR,W.IFCWALL,W.IFCWALLSTANDARDCASE,W.IFCSLAB,W.IFCCOLUMN,W.IFCBEAM,W.IFCPLATE,W.IFCFURNISHINGELEMENT,W.IFCFURNITURE,W.IFCBUILDINGELEMENTPROXY,W.IFCRAILING,W.IFCMEMBER,W.IFCCOVERING,W.IFCSTAIRFLIGHT].filter(Number.isInteger);
  const seen=new Set();
  for(const type of types){
   const ids=api.GetLineIDsWithType(model,type);
   for(let j=0;j<ids.size();j++){
    const id=ids.get(j);if(seen.has(id)||excluded.has(id))continue;seen.add(id);
    const mesh=api.GetFlatMesh(model,id);
    let earliest=181;
    try{
     if(mesh.geometries.size())tested++;
     for(let q=0;q<mesh.geometries.size();q++){
      const part=mesh.geometries.get(q),t=part.flatTransformation,g=api.GetGeometry(model,part.geometryExpressID);
      try{
       const idx=api.GetIndexArray(g.GetIndexData(),g.GetIndexDataSize()).slice(),v=api.GetVertexArray(g.GetVertexData(),g.GetVertexDataSize());
       total+=idx.length/3;if(total>4500000)throw Error("Splits het model voor de draaiproef");
       const tri=[new Vector3(),new Vector3(),new Vector3()];
       for(let n=0;n<idx.length&&earliest>0;n+=3){
        for(let l=0;l<3;l++){
         const i=idx[n+l]*6;
         const at=b=>1000*(t[b]*v[i]+t[b+4]*v[i+1]+t[b+8]*v[i+2]+t[b+12]);
         tri[l].set(at(0),-at(2),at(1))
        }
        earliest=check(tri,earliest)??earliest
       }
      }finally{g.delete()}
     }
    }finally{mesh.delete?.()}
    if(earliest<=180){
     const obj=api.GetLine(model,id);
     hits.push({id,guid:obj.GlobalId?.value,name:obj.Name?.value,angle:earliest})
    }
   }
  }
  if(!tested||!total)throw Error("Geen bruikbare gebouwvlakken");
  self.postMessage({excluded:excluded.size,tested,total,hits:hits.sort((a,b)=>a.angle-b.angle)})
 }catch(e){self.postMessage({error:String(e)})}
 finally{if(model>=0)api.CloseModel(model)}
}
