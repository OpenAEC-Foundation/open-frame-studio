import init from "replicad-opencascadejs";
import url from "replicad-opencascadejs/wasm?url";
import {partStep,sillStep} from "./partStep.js";
self.onmessage=async({data})=>{
  try{
    const oc=await init({locateFile:()=>url,print:()=>{},printErr:()=>{}});
    const result=data.cad?[sillStep(oc,data.cad,data.length)]:data.map(part=>partStep(oc,part));
    self.postMessage({result});
  }catch(e){self.postMessage({error:e.message||"STEP-export mislukt."})}
};