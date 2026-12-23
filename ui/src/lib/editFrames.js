import {get,writable} from "svelte/store";
import {currentKozijn,refreshGeometry} from "../stores/kozijn.js";
import {projectSaveToken,refreshProject,markDirty} from "../stores/project.js";
import {pushSnapshot} from "../stores/history.js";
import {invoke} from "./tauri.js";
import {toast} from "../stores/toast.js";
import {cellToVulling} from "./layout.js";
import {resolveProfileSnapshot} from "./profileSnapshot.js";
export const FALLBACK_PRESETS = [
    { type: "Enkel", thickness: 6, ug: 5.8, panes: [{ thicknessMm: 6, paneType: "float" }], spacer: "aluminium" },
    { type: "Dubbel", thickness: 20, ug: 2.8, panes: [{ thicknessMm: 4, paneType: "float" }, { thicknessMm: 4, paneType: "float" }], spacer: "aluminium" },
    { type: "HR++", thickness: 24, ug: 1.0, panes: [{ thicknessMm: 4, paneType: "float" }, { thicknessMm: 4, paneType: "low-e" }], spacer: "warm-edge" },
    { type: "HR+++", thickness: 30, ug: 0.7, panes: [{ thicknessMm: 4, paneType: "float" }, { thicknessMm: 4, paneType: "low-e" }, { thicknessMm: 4, paneType: "low-e" }], spacer: "super-spacer" },
    { type: "Triple", thickness: 36, ug: 0.5, panes: [{ thicknessMm: 4, paneType: "low-e" }, { thicknessMm: 4, paneType: "float" }, { thicknessMm: 4, paneType: "low-e" }], spacer: "super-spacer" },
  ];


export const picked=writable([]),menu=writable(null);
export const clone=x=>JSON.parse(JSON.stringify(x));
export function choose(kind,key,e){
 const ctrl=e.ctrlKey||e.metaKey;
 if(kind==="cell"){
   const old=get(picked);
   const ids=ctrl?(old.includes(key)?old.filter(i=>i!==key):[...old,key]):[key];
   picked.set(ids);
   if(!ids.length){menu.set(null);return}
 }else picked.set([]);
 menu.set({kind,key,x:e.clientX||260,y:e.clientY||230});
}
let busy=false;
export async function commit(frames){
 if(busy){toast.error("Vorige bewerking wordt nog opgeslagen");return false}
 const current=get(currentKozijn), epoch=projectSaveToken().epoch;
 busy=true;
 try{
   await invoke("edit_frames",{data:JSON.stringify(frames)});
   if(projectSaveToken().epoch!==epoch)return false;
   if(current?.id===get(currentKozijn)?.id&&frames.some(k=>k.id===current?.id))pushSnapshot();
   markDirty();
   const p=await refreshProject();
   const k=p?.kozijnen?.find(x=>x.id===get(currentKozijn)?.id);
   if(k&&frames.some(x=>x.id===k.id)){currentKozijn.set(k);await refreshGeometry(k.id)}
   return true
 }catch(e){toast.error(String(e));return false}finally{busy=false}
}
export function leaves(node){
 if(!node)return [];
 return node.kind==="leaf"?[node]:node.children.flatMap(c=>leaves(c.node));
}
export function fields(k){
 return k.layout?leaves(k.layout):k.cells.map((c,i)=>({id:i}));
}
const types={glas:"fixed_glass",deur:"door",paneel:"panel",rooster:"ventilation",raam:"turn"};
const motion={draai:"turn",draaikiep:"turn_tilt",valraam:"tilt",schuif:"sliding",uitzet:"top_hung",tuimel:"bottom_hung",hefschuif:"lift_slide",taats:"pivot",verticaalschuif:"sash_window"};
export function align(k){
 if(!k.layout)return;
 const list=fields(k);
 k.cells=list.map(({vulling:v},i)=>{
   const type=motion[v.openType]||types[v.type]||"fixed_glass";
   const cell=clone(k.cells[i]||k.cells[0]);
   if(cell.panelType!==type)changeType(cell,type);
   if(v.filling)cell.panelFilling=v.filling;
   if(v.opensOutward)cell.openingDirection="outward";
   else if(v.hingeSide)cell.openingDirection=v.hingeSide==="links"?"left":"right";
   return cell
 });
}
export function changeType(cell,type){
 if(cell.panelType===type)return;
 Object.assign(cell,{panelType:type,openingDirection:null,hardware:[],hardwareSet:null,sashProfile:null,sashProfileSnapshot:null,sashWidth:null,sashDepth:null,panelFilling:null,isEscape:false});
}
export function ref(p){return {id:p.id,name:p.name}}
export function fitSash(c,p){
 if(!p||["fixed_glass","ventilation","panel"].includes(c.panelType))return;
 Object.assign(c,{sashProfile:ref(p),sashWidth:p.width,sashDepth:p.depth,sashProfileSnapshot:resolveProfileSnapshot(p)});
}
export function applySet(k,set,profiles,only){
 const f=k.frame;
 if(set.interior!==!!k.interior||set.material!==(f.material?.wood?"wood":f.material))throw Error("Profielset past niet bij materiaal of toepassing");
 const parts={};
 for(const [role,id] of Object.entries(set.ids)){
   if(!id)continue;
   const p=profiles.find(x=>x.id===id);
   if(!p)throw Error("Ontbrekend profiel "+id);
   parts[role]=p;
 }
 if(!only){
   for(const role of ["left","right","top","bottom"])if(parts[role])f[role+"Profile"]=ref(parts[role]);
   if(parts.bottom)f.sillProfile=ref(parts.bottom);
   if(parts.left)Object.assign(f,{profile:ref(parts.left),frameWidth:parts.left.width,frameDepth:parts.left.depth,profileSnapshot:resolveProfileSnapshot(parts.left)});
   if(set.details)k.studio={...k.studio,details:clone(set.details)};
   if(set.edges)f.edges=set.edges.map((e,i)=>({...f.edges?.[i],...clone(e),latten:undefined,spouwlat:undefined}));
   if(set.wall)f.aansluiting={...f.aansluiting,wall:clone(set.wall)};
 }
 k.cells.forEach((cell,i)=>{
   if(!only||only.includes(i))fitSash(cell,parts[cell.panelType==="door"?"door":"sash"])
 });
}
export function syncLeaf(k,i){
 if(!k.layout)return;
 const n=fields(k)[i],c=k.cells[i],v=cellToVulling(c);
 const prev=n.vulling;
 const same=prev.type===v.type;
 n.vulling={...(same?prev:{}),...v};
 if(v.type==="deur"||v.type==="raam"){
   if(same&&prev.doorKind)n.vulling.doorKind=prev.doorKind;
   n.vulling.hingeSide=k.studio?.cells?.[i]?.hinge==="right"?"rechts":k.studio?.cells?.[i]?.hinge==="left"?"links":v.hingeSide||prev.hingeSide||"links";
   n.vulling.opensOutward=c.openingDirection==="outward";
 }
}
export const readLibrary=key=>{try{return JSON.parse(localStorage.getItem("ofs."+key)||"[]")}catch{return []}};
export function saveLibrary(key,item){
 const all=[...readLibrary(key).filter(x=>x.name!==item.name),clone(item)];
 localStorage.setItem("ofs."+key,JSON.stringify(all));return all;
}
export {finish} from "./finish.js";
