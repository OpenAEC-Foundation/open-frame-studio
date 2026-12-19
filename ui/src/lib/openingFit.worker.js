import {IFCSIUNIT,IFCRELASSOCIATESMATERIAL,IfcAPI,IFCOPENINGELEMENT,IFCRELFILLSELEMENT,IFCRELVOIDSELEMENT} from "web-ifc";
import wasm from "web-ifc/web-ifc.wasm?url";
import {openings,fitOpening,geometryKey} from "./openingFit.js";
self.onmessage=async({data:{bytes,items}})=>{
 const api=new IfcAPI();let model;
 try{
  await api.Init(()=>new URL(wasm,self.location.href).href,true);
  model=api.OpenModel(bytes,{COORDINATE_TO_ORIGIN:false});
  if(model<0)throw Error("Geen leesbaar IFC-model");
  const holes=openings(api,model,{IFCSIUNIT,IFCRELASSOCIATESMATERIAL,IFCOPENINGELEMENT,IFCRELFILLSELEMENT,IFCRELVOIDSELEMENT});
  const result=Object.fromEntries(items.map(i=>[i.key,{geometry:geometryKey(i),...fitOpening({placement:i.placement,guid:i.key},{outerWidth:i.width,outerHeight:i.height,frameDepth:i.depth},holes)}]));
  self.postMessage({result});
 }catch(e){self.postMessage({error:String(e)})}
 finally{if(model>=0)api.CloseModel(model)}
};