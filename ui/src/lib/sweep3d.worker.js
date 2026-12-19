import * as W from "web-ifc";
import wasm from "web-ifc/web-ifc.wasm?url";
import {sweepBatch} from "./sweepBatch.js";
self.onmessage=async({data:{bytes,spec,specs}})=>{
 const api=new W.IfcAPI();let model;
 try{
  await api.Init(()=>new URL(wasm,self.location.href).href,true);
  model=api.OpenModel(bytes,{COORDINATE_TO_ORIGIN:false});
  if(model<0)throw Error("IFC onleesbaar");
  const results=sweepBatch(W,api,model,specs??[spec]);
  self.postMessage(specs?{results}:results[0])
 }catch(e){self.postMessage({error:String(e)})}
 finally{if(model>=0)api.CloseModel(model)}
}
