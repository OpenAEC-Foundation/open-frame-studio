import {writable,get} from "svelte/store";
import {isDirty,project,hostFileRef,projectSaveToken,isProjectTokenCurrent} from "../stores/project.js";
import {invoke,isPlatformBuild} from "./tauri.js";
import {projectWarnings} from "./orderControl.js";

export const recoveryMessage=writable("");

// Older IndexedDB entries contain plain project JSON. Convert those in isolation.
export async function downloadRecovery(copy, download) {
 try {
  const text = await invoke("convert_project_ifcx", {json:copy.json});
  if (!text) throw new Error("Geen projectgegevens");
  download("herstel-"+copy.key+".ifcx",text,"application/json");
 } catch (error) {
  recoveryMessage.set("Herstelkopie niet geschreven: "+String(error));
 }
}
export const inspection=writable([]);
let open;
function db(){
 if(!open)open=new Promise((resolve,reject)=>{
  const req=indexedDB.open("ofs-local-recovery",1);
  req.onupgradeneeded=()=>req.result.createObjectStore("copies",{keyPath:"key"});
  req.onsuccess=()=>resolve(req.result);
  req.onerror=()=>reject(req.error);
 });
 return open
}
export async function snapshots(){
 const database=await db();
 return new Promise((resolve,reject)=>{
  const req=database.transaction("copies").objectStore("copies").getAll();
  req.onsuccess=()=>resolve(req.result.reverse());req.onerror=()=>reject(req.error)
 })
}
export async function removeCopy(key){
 const database=await db();
 return new Promise((resolve,reject)=>{
  const tx=database.transaction("copies","readwrite");
  tx.objectStore("copies").delete(key);tx.oncomplete=resolve;tx.onabort=()=>reject(tx.error)
 })
}
async function remember(){
 if(!get(isDirty)||get(hostFileRef)||isPlatformBuild||!get(project))return;
 const token=projectSaveToken();
 try{
  const p=await invoke("get_project");
  if(!isProjectTokenCurrent(token)||!p?.id||get(project)?.id!==p.id)return;
  const json=await invoke("save_project_ifcx");
  if(!isProjectTokenCurrent(token)||typeof json!=="string")return;
  const database=await db();
  const key=Date.now();
  await new Promise((resolve,reject)=>{
   const tx=database.transaction("copies","readwrite"),store=tx.objectStore("copies");
   store.put({key,name:p.projectInfo?.name,frames:p.kozijnen.length,json});
   const req=store.getAllKeys();
   req.onsuccess=()=>req.result.slice(0,-5).forEach(id=>store.delete(id));
   tx.oncomplete=resolve;tx.onabort=()=>reject(tx.error)
  });
  recoveryMessage.set("Herstelkopie "+new Date(key).toLocaleTimeString("nl-NL"))
 }catch{recoveryMessage.set("Automatisch herstelbestand kon niet worden opgeslagen")}
}
export function protect(){
 let timer;
 const plan=()=>{clearTimeout(timer);if(get(isDirty))timer=setTimeout(remember,2500)};
 const a=project.subscribe(p=>{inspection.set(projectWarnings(p?.kozijnen??[]));plan()});
 const b=isDirty.subscribe(dirty=>{if(!dirty)inspection.set(projectWarnings(get(project)?.kozijnen??[]));plan()});
 return ()=>{a();b();clearTimeout(timer)}
}