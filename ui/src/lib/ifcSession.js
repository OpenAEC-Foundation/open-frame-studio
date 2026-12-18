import {writable} from 'svelte/store';
export const ifcScene=writable(null);
export const occurrences=k=>k?.studio?.ifcInstances||[];
export const amount=k=>occurrences(k).length||1;
export async function makeScene(parsed,signal){
 const {readFile}=await import('@tauri-apps/plugin-fs');
 const bytes=await readFile(parsed.filePath);
 if(signal.aborted)throw Error('Geannuleerd');
 const worker=new Worker(new URL('./ifcScene.worker.js',import.meta.url),{type:'module'});
 try{
  return await new Promise((resolve,reject)=>{
   worker.onmessage=({data})=>data.error?reject(Error(data.error)):resolve(data);
   worker.onerror=e=>reject(Error(e.message||'3D-model kon niet worden geladen'));
   signal.addEventListener('abort',()=>reject(Error('Geannuleerd')),{once:true});
   worker.postMessage({bytes,rows:parsed.candidates},[bytes.buffer])
  })
 }finally{worker.terminate()}
}