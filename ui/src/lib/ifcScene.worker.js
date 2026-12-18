import {IfcAPI} from 'web-ifc';
import wasm from 'web-ifc/web-ifc.wasm?url';
import {readScene} from './ifcScene.js';
self.onmessage=async({data:{bytes,rows}})=>{
 const api=new IfcAPI();
 let m;
 try{
  await api.Init(()=>new URL(wasm,self.location.href).href,true);
  m=api.OpenModel(bytes,{COORDINATE_TO_ORIGIN:false});
  if(m<0)throw Error('IFC-geometrie niet leesbaar');
  const scene=readScene(api,m,rows);
  self.postMessage(scene,scene.parts.flatMap(p=>[p.xyz.buffer,p.idx.buffer]));
 }catch(e){self.postMessage({error:String(e)})}
 finally{if(m>=0)api.CloseModel(m)}
};