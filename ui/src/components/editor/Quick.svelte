<script context="module">
 let clipboard=null;
</script>
<script>
 import {onDestroy} from "svelte";
 import {_} from "svelte-i18n";
 import {currentKozijn,currentGeometry,updateMemberProfile,updateCornerJoints,updateFreeCorner,selectedCellIndex,selectedLayoutLeafId} from "../../stores/kozijn.js";
 import {allProfiles} from "../../stores/profiles.js";
 import {toast} from "../../stores/toast.js";
 import {projectSaveToken,hostFileRef} from "../../stores/project.js";
 import {picked,menu,fields,clone,align,changeType,commit,syncLeaf,applySet,readLibrary,FALLBACK_PRESETS} from "../../lib/editFrames.js";
 import {gridToLayout,ensureIds,splitLeaf,mergeAt,melkmeisje1,melkmeisje2,deurMetBovenlicht,freeGrid} from "../../lib/layout.js";
 import {RAL_COLORS} from "../../lib/ral-colors.js";
 const types={fixed_glass:"Vast glas",turn_tilt:"Draaikiep",turn:"Draai",tilt:"Kiep",door:"Deur",panel:"Paneel",ventilation:"Rooster",sliding:"Schuif",lift_slide:"Hefschuif",top_hung:"Uitzet",bottom_hung:"Valraam",pivot:"Taats",sash_window:"Verticaal schuif"};
 const layouts=[["Melkmeisje links",melkmeisje1],["Melkmeisje dubbel",melkmeisje2],["Deur + bovenlicht",deurMetBovenlicht],["Raster 3 × 2",()=>freeGrid(3,2)],["Raster 9 × 4",()=>freeGrid(9,4)]];
 let previous,all=false,side="outside",role="sash",ready=!!clipboard;
 $: k=$currentKozijn;
 $: if(k?.id!==previous){previous=k?.id;reset()}
 $: list=k?fields(k):[];
 $: indexes=$picked.map(id=>list.findIndex(n=>n.id===id)).filter(i=>i>=0);
 $: sets=$menu?readLibrary("profileSets"):[];
 $: paints=$menu?readLibrary("finishes"):[];
 function reset(){picked.set([]);menu.set(null)}
 onDestroy(reset);
 function copy(){
   if(indexes.length!==1)return;
   const tmp=clone(k);align(tmp);
   const i=indexes[0];
   clipboard=clone({door:tmp.interior&&tmp.cells[i].panelType==="door"?{doorFit:tmp.studio?.doorFit,hingeCount:tmp.studio?.hingeCount,gap:tmp.studio?.gap}:null,epoch:projectSaveToken().epoch,cell:tmp.cells[i],extra:tmp.studio?.cells?.[i]||{},v:fields(tmp)[i].vulling,material:k.frame.material,interior:k.interior});
   ready=true;toast.success("Vak gekopieerd");
 }
 async function edit(fn){
   if(!indexes.length||$hostFileRef?.readOnly)return;
   if(indexes.some(i=>list[i].vulling?.type==="buiten"))return toast.error("Kies eerst een vak binnen het kozijn");
   const next=clone(k);align(next);
   next.studio??={};next.studio.cells??={};
   try{
    for(const i of indexes){
     fn(next.cells[i],next.studio.cells[i]??={},next,i);
     syncLeaf(next,i);
    }
    next.studio.resolveHardware=true;
    await commit([next]);
   }catch(e){toast.error(String(e))}
 }
 function paste(){
   if(!clipboard||clipboard.epoch!==projectSaveToken().epoch)return toast.error("Kopieer eerst een vak in dit project");
   if(JSON.stringify(clipboard.material)!==JSON.stringify(k.frame.material)||!!clipboard.interior!==!!k.interior)return toast.error("Ander materiaal of binnen-/buitentoepassing");
   edit((c,x,n,i)=>{
    n.cells[i]=clone(clipboard.cell);n.studio.cells[i]=clone(clipboard.extra);
    if(clipboard.door&&n.cells.length===1)Object.assign(n.studio,clipboard.door);
    if(n.layout&&clipboard.v)fields(n)[i].vulling=clone(clipboard.v);
   })
 }
 function key(e){
   if(!k||e.target.closest?.("input,textarea,select,[contenteditable=true]")||document.querySelector("dialog[open]"))return;
   if(e.key==="Escape"){reset();selectedCellIndex.set(null);selectedLayoutLeafId.set(null);return}
   if(!e.ctrlKey&&!e.metaKey)return;
   const v=e.key.toLowerCase();
   if(v==="a"){e.preventDefault();picked.set(list.filter(n=>n.vulling?.type!=="buiten").map(n=>n.id));menu.set({kind:"cell",x:240,y:240})}
   if(v==="c"&&indexes.length===1){e.preventDefault();copy()}
   if(v==="v"&&indexes.length){e.preventDefault();paste()}
 }
 async function structure(action){
   const next=clone(k);align(next);
   const src=ensureIds(next.layout||gridToLayout(next,$currentGeometry));
   const ids=fields({...next,layout:src}).map(n=>n.id);
   const i=indexes[0]??0;
   next.layout=typeof action==="function"?action():action==="merge"?mergeAt(src,ids[i]):splitLeaf(src,ids[i],action);
   const origin=fields(next).map(n=>ids.indexOf(n.id));
   const old=next.studio?.cells||{};
   next.cells=origin.map(j=>clone(k.cells[j]||k.cells[i]||k.cells[0]));
   next.studio={...next.studio,cells:Object.fromEntries(origin.map((j,i)=>[i,clone(old[j]||{})]))};
   align(next);next.studio.resolveHardware=true;
   if(await commit([next])){reset();selectedCellIndex.set(null);selectedLayoutLeafId.set(null)}
 }
 function direction(c,x,hinge,out){
   if(["fixed_glass","ventilation","panel"].includes(c.panelType))return;
   x.hinge=hinge||(x.hinge??(c.openingDirection==="right"?"right":"left"));
   c.openingDirection=(out??(c.openingDirection==="outward"))?"outward":x.hinge;
   if(c.hardwareSet?.hinges)c.hardwareSet.hinges.side=x.hinge;
   if(c.hardwareSet?.handle)c.hardwareSet.handle.side=x.hinge==="left"?"right":"left";
 }
 function joint(type){
  const joints=k.frame.cornerJoints.map((j,i)=>i!==$menu.key&&!all?j:{...j,jointType:type,angle:type==="verstek"?45:90,penLength:type==="pen_slis"?20:0});
  updateCornerJoints(joints);reset()
 }
 function member(p){const m=$menu.key;updateMemberProfile(m.type,m.index,p.id,p.name,p.width,p.depth);reset()}
</script>
<svelte:window onkeydown={key}/>
{#if k && $menu && !$hostFileRef?.readOnly}
 <aside class="quick" style:left={Math.max(4,Math.min(innerWidth-293,$menu.x+16))+"px"} style:top={Math.max(4,Math.min(innerHeight-442,$menu.y+10))+"px"}>
 <button style="float:right" onclick={()=>menu.set(null)}>Sluiten</button>
 {#if $menu.kind==="corner" && $currentGeometry?.freeCorners?.length}
 {@const corner=$currentGeometry.freeCorners[$menu.key]}
 <strong>{$_("freeJoint.corner",{values:{n:$menu.key+1}})}</strong>
 {#each [["pen_slis","free_tenon"],["loose_tongue","loose_tongue"],["finger_scarf","finger_scarf"]] as [kind,name]}
 {#if kind!=="pen_slis"||corner?.tenonPossible}<button class:chosen={corner?.kind===kind} onclick={()=>{updateFreeCorner($menu.key,kind);reset()}}>{$_("freeJoint."+name)}</button>{/if}
 {/each}
 {:else if $menu.kind==="corner"}
 <strong>Hoekverbinding</strong><p><label><input type="checkbox" bind:checked={all}/> Alle hoeken</label></p>
 {#each Object.entries({contramal:"Contramal + deuvels",pen_slis:"Pen/slis",verstek:"Verstek",stomp:"Stomp"}) as [id,title]}
 {#if k.frame.material?.wood||["verstek","stomp"].includes(id)}<button onclick={()=>joint(id)}>{title}</button>{/if}
 {/each}
 {:else if $menu.kind==="member"}
 <strong>Profiel kiezen</strong>
 {@const filter=$menu.key.type.startsWith("divider")?"divider":$menu.key.type==="frame_bottom"?"sill":"frame"}
 <p>Huidige maat {k.frame.frameWidth} × {k.frame.frameDepth} mm</p>
 {#each ($allProfiles||[]).filter(p=>p.material===(k.frame.material?.wood?"wood":k.frame.material)&&p.applicableAs?.includes(filter)) as p}
 <button onclick={()=>member(p)}>{p.name} · {p.width} × {p.depth}</button>
 {/each}
 {:else}
 <strong>{indexes.length} vak(ken)</strong>
 <div>{#each Object.entries(types) as [id,title]}<button class:chosen={indexes.every(i=>k.cells[i]?.panelType===id)} onclick={()=>edit((c,x)=>{changeType(c,id);if(!["fixed_glass","ventilation","panel"].includes(id))direction(c,x)})}>{title}</button>{/each}</div>
 {#if indexes.some(i=>!["panel","fixed_glass","ventilation"].includes(k.cells[i]?.panelType))}
 <div>Scharnierzijde in aanzicht<br/>
 {#each ["left","right"] as h}<button class:chosen={indexes.every(i=>(k.studio?.cells?.[i]?.hinge||k.cells[i]?.openingDirection)===h)} onclick={()=>edit((c,x)=>direction(c,x,h))}>{h==="left"?"◁ Links":"Rechts ▷"}</button>{/each}
 <br/>{#each [false,true] as out}<button class:chosen={indexes.every(i=>(k.cells[i]?.openingDirection==="outward")===out)} onclick={()=>edit((c,x)=>direction(c,x,null,out))}>{out?"Naar buiten":"Naar binnen"}</button>{/each}</div>
 {/if}
 <select aria-label="Glaspakket" onchange={e=>{const p=FALLBACK_PRESETS[e.target.value];edit(c=>c.glazing={glassType:p.type,thicknessMm:p.thickness,ugValue:p.ug,panes:p.panes,spacerType:p.spacer});e.target.value=""}}><option value="">Glaspakket…</option>{#each FALLBACK_PRESETS as p,i}<option value={i}>{p.type} · {p.thickness} mm</option>{/each}</select>
 <select aria-label="Profielset vak" onchange={e=>{const s=sets[e.target.value];edit((c,x,n,i)=>applySet(n,s,$allProfiles,[i]));e.target.value=""}}><option value="">Profielset · raam/deur</option>{#each sets as s,i}<option value={i}>{s.name}</option>{/each}</select>
 <details><summary>Kleuren</summary>
 <select bind:value={role}><option value="sash">Raamhout</option><option value="door">Deur</option><option value="bead">Glaslat</option><option value="panel">Paneel</option><option value="bars">Roeden</option></select>
 <select bind:value={side}><option value="outside">Buiten</option><option value="inside">Binnen</option></select>
 <select onchange={e=>{const code=e.target.value;edit((c,x)=>{x.colors??={};x.colors[role]??={};x.colors[role][side]=code})}}><option value="">Erven van kozijn</option>{#each RAL_COLORS as r}<option value={r.code}>{r.code} {r.name}</option>{/each}</select>
 {#each paints as p}<button onclick={()=>edit((c,x)=>x.colors=clone(p.colors))}>{p.name}</button>{/each}
 </details>
 <div><button disabled={indexes.length!==1} onclick={copy}>Kopieer</button><button disabled={!ready} onclick={paste}>Plak</button> Ctrl + klik voor meer</div>
 <details><summary>Vrije indeling</summary>
 {#if indexes.length===1}<button onclick={()=>structure("row")}>+ Stijl</button><button onclick={()=>structure("column")}>+ Dorpel</button>{#if k.layout}<button onclick={()=>structure("merge")}>Samenvoegen</button>{/if}{/if}
 <p>Vervang indeling</p>{#each layouts as [label,fn]}<button onclick={()=>structure(fn)}>{label}</button>{/each}
 </details>
 {/if}
 </aside>
{/if}
<style>
.quick{position:fixed;z-index:80;box-sizing:border-box;width:285px;max-height:min(432px,90vh);overflow:auto;padding:12px;background:var(--bg-surface);border:1px solid var(--border-color);border-radius:8px;box-shadow:0 6px 25px #0005;font-size:12px;color:var(--text-primary)}
.quick div,.quick details{margin-top:8px;clear:both;border-top:1px solid var(--border-color);padding:6px 0}
.quick button,.quick select{margin:2px;padding:5px;border:1px solid var(--border-color);border-radius:4px;background:var(--oa-docbar);color:var(--text-primary);cursor:pointer}
.quick select{width:98%}.quick button.chosen,.quick button:hover{border-color:var(--amber);box-shadow:inset 0 -2px var(--amber)}summary{cursor:pointer}
</style>