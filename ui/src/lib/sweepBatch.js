import {Vector3,Box3} from "three";
import {checker} from "./sweep3d.js";

// Decode building meshes once, keeping the exclusions local to each leaf.
export function sweepBatch(W,api,model,specs){
 if(!specs.length||specs.length>500)throw Error("Kies 1 tot 500 vleugels");
 const children=new Map(),roots=new Map();
  for(const type of [W.IFCRELAGGREGATES,W.IFCRELNESTS]){
   const ids=api.GetLineIDsWithType(model,type);
   for(let j=0;j<ids.size();j++){
    const rel=api.GetLine(model,ids.get(j)),parent=rel.RelatingObject?.value;
    if(!parent)continue;
    children.set(parent,[...(children.get(parent)??[]),...rel.RelatedObjects.map(v=>v.value)])
   }
  }
  for(const type of [W.IFCWINDOW,W.IFCDOOR,W.IFCCURTAINWALL,W.IFCELEMENTASSEMBLY]){
   const ids=api.GetLineIDsWithType(model,type);
   for(let j=0;j<ids.size();j++){
    const id=ids.get(j);
    const guid=api.GetLine(model,id)?.GlobalId?.value;
    if(guid)roots.set(guid,id)
   }
  }
 const jobs=specs.map(spec=>{
  const excluded=new Set();
  function skip(id){if(!id||excluded.has(id))return;excluded.add(id);for(const n of children.get(id)??[])skip(n)}
  for(const guid of [spec.guid,...spec.componentGuids])skip(roots.get(guid));
  const trials=[spec.inward,!spec.inward].map(inward=>({inward,check:checker({...spec,inward}),hits:[]}));
  return {excluded,matched:roots.has(spec.guid),trials,tested:0}
 });
 let total=0;
 const bounds=new Box3(),point=new Vector3();
  const types=[W.IFCWINDOW,W.IFCDOOR,W.IFCWALL,W.IFCWALLSTANDARDCASE,W.IFCSLAB,W.IFCCOLUMN,W.IFCBEAM,W.IFCPLATE,W.IFCFURNISHINGELEMENT,W.IFCFURNITURE,W.IFCBUILDINGELEMENTPROXY,W.IFCRAILING,W.IFCMEMBER,W.IFCCOVERING,W.IFCSTAIRFLIGHT].filter(Number.isInteger);
  const seen=new Set();
  for(const type of types){
   const ids=api.GetLineIDsWithType(model,type);
   for(let j=0;j<ids.size();j++){
    const id=ids.get(j);if(seen.has(id))continue;seen.add(id);
    const active=jobs.filter(job=>!job.excluded.has(id));
    if(!active.length)continue;
    const mesh=api.GetFlatMesh(model,id);
    try{
     for(const job of active){job.earliest=[181,181];if(mesh.geometries.size())job.tested++}
     for(let q=0;q<mesh.geometries.size();q++){
      const part=mesh.geometries.get(q),t=part.flatTransformation,g=api.GetGeometry(model,part.geometryExpressID);
      try{
       const idx=api.GetIndexArray(g.GetIndexData(),g.GetIndexDataSize()).slice(),v=api.GetVertexArray(g.GetVertexData(),g.GetVertexDataSize());
       total+=idx.length/3;if(total>4500000)throw Error("Splits het model voor de draaiproef");
       const tri=[new Vector3(),new Vector3(),new Vector3()];
       function transform(i,out){
         const at=b=>1000*(t[b]*v[i]+t[b+4]*v[i+1]+t[b+8]*v[i+2]+t[b+12]);
         return out.set(at(0),-at(2),at(1))
       }
       bounds.makeEmpty();
       for(let i=0;i<v.length;i+=6)bounds.expandByPoint(transform(i,point));
       const nearby=active.filter(job=>job.trials[0].check.range.intersectsBox(bounds));
       if(!nearby.length)continue;
       for(let n=0;n<idx.length;n+=3){
        for(let l=0;l<3;l++)transform(idx[n+l]*6,tri[l]);
        for(const {earliest,trials} of nearby){
         for(let side=0;side<2;side++)if(earliest[side]>0){
          earliest[side]=trials[side].check(tri,earliest[side])??earliest[side]
         }
        }
       }
      }finally{g.delete()}
     }
    }finally{mesh.delete?.()}
    for(const {earliest,trials} of active)if(earliest.some(v=>v<=180)){
     const obj=api.GetLine(model,id);
     earliest.forEach((angle,i)=>{
      if(angle<=180)trials[i].hits.push({id,guid:obj.GlobalId?.value,name:obj.Name?.value,angle})
     })
    }
   }
  }
 if(!total)throw Error("Geen bruikbare gebouwvlakken");
 return jobs.map(({matched,excluded,tested,trials})=>({matched,excluded:excluded.size,tested,total,trials:trials.map(({inward,hits})=>({inward,hits:hits.sort((a,b)=>a.angle-b.angle)}))}))
}
