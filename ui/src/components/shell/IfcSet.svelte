<script>
 import {onMount} from "svelte";
 import {project,markDirty,refreshProject,projectSaveToken} from "../../stores/project.js";
 import {currentKozijn,selectKozijn} from "../../stores/kozijn.js";
 import {clearVliesgevelSelection,selectVliesgevel} from "../../stores/vliesgevel.js";
 import {activeWorkspaceView} from "../../stores/ui.js";
 import {invoke} from "../../lib/tauri.js";
 import {toast} from "../../stores/toast.js";
 import {importIfcFile,importIfcxFiles,exportIfcPartsProject} from "../../lib/export.js";
 import {makeScene,ifcScene,occurrences,amount} from "../../lib/ifcSession.js";
 import {unsupported,selectionRows} from "../../lib/ifcScene.js";
 import {frameMeasures,sceneParts,curtainRows} from "../../lib/ifcxOpenings.js";
 import {shapeName} from "../../lib/ifcxShape.js";
 import IfcModel from "./IfcModel.svelte";
 export let close,mode="import";
 let dialog,tab=mode,query="",ids=[],order=0,busy=false,error="",chosen="",newMark="",request=new AbortController(),gap=5,reveal=0;
 const epoch=projectSaveToken().epoch;
 const valid=c=>c.curtain||!unsupported(c)&&!!(c.guid&&c.placement&&c.width>=200&&c.width<=12000&&c.height>=200&&c.height<=12000);
 const guid=k=>occurrences(k).map(i=>i.guid);
 $: frames=$project?.kozijnen||[];
 $: source=$ifcScene?.projectId===$project?.id?$ifcScene:null;
 $: rows=tab==="import"?source?.rows||[]:frames;
 $: visible=rows.filter(c=>[c.name,c.kind,c.label,...(c.tags||[]),c.interior?"binnenkozijn":"",c.operation,c.typeName,c.tag,c.mark,c.material,c.level,...occurrences(c).map(i=>i.tag)].join(" ").toLowerCase().includes(query.toLowerCase()));
 $: picked=frames.filter(k=>ids.includes(k.id));
 $: marks=tab==="import"?ids:tab==="marks"?guid($currentKozijn):picked.flatMap(guid);
 $: allowed=tab==="import"?visible.filter(valid).map(c=>c.guid):frames.flatMap(guid);
 onMount(()=>{dialog.showModal();return ()=>request.abort()});
 function switchTo(t){tab=t;ids=[];query="";chosen="";error=""}
 async function run(fn){
  if(busy)return;
  busy=true;error="";
  try{await fn()}catch(e){error=String(e)}finally{busy=false}
 }
 async function load(){
  const parsed=await importIfcFile();if(!parsed)return;
  let scene={parts:[],measures:{}};
  try{scene=await makeScene(parsed,request.signal)}catch(e){error="Geen geometrie. Alleen bronmaten beschikbaar. "+e}
  if(request.signal.aborted||epoch!==projectSaveToken().epoch)return;
  const rows=parsed.candidates.map(c=>{
    const m=scene.measures[c.guid];
    return {...c,width:Math.round(m?.width??c.width),height:Math.round(m?.height??c.height),m}
  });
  ifcScene.set({...scene,projectId:$project.id,path:parsed.filePath,rows:selectionRows(rows,valid,scene.parts)});
  ids=[];query="";
 }
 const asRows=(candidates,measures,parts)=>selectionRows(candidates.map(c=>({...c,width:measures[c.guid].width,height:measures[c.guid].height,m:measures[c.guid]})),valid,parts);
 async function loadIfcx(){
  const found=await importIfcxFiles();if(!found||request.signal.aborted||epoch!==projectSaveToken().epoch)return;
  const {candidates,fits,filePaths,notes,schemaVersion,curtainWalls}=found,parts=sceneParts(found.parts),measures=frameMeasures(candidates,fits,{gap,reveal});
  ifcScene.set({projectId:$project.id,parts,measures,rows:[...asRows(candidates,measures,parts),...curtainRows(curtainWalls)],ifcx:{candidates,fits,filePaths,notes,schemaVersion,curtainWalls}});
  ids=[];query="";
  if(!candidates.length&&!curtainWalls?.length)error="Geen sparingen, ramen, deuren of vliesgevels met een maat gevonden.";
 }
 function remeasure(){
  gap=Math.min(100,Math.max(0,Number(gap)||0));reveal=Math.min(500,Math.max(0,Number(reveal)||0));
  const {candidates,fits,curtainWalls}=source.ifcx,measures=frameMeasures(candidates,fits,{gap,reveal});
  const rows=[...asRows(candidates,measures,source.parts),...curtainRows(curtainWalls)];
  ids=ids.filter(id=>rows.some(c=>c.guid===id&&valid(c)));
  ifcScene.set({...source,measures,rows});
 }
 function toggle(id){ids=ids.includes(id)?ids.filter(i=>i!==id):[...ids,id]}
 async function select(k,ref=""){
  clearVliesgevelSelection();await selectKozijn(k.id);chosen=ref;newMark="";
 }
 function choose(g){
  if(busy)return;
  if(tab==="import"){toggle(g);return}
  const k=frames.find(f=>guid(f).includes(g));if(!k)return;
  if(tab==="marks")run(()=>select(k,occurrences(k).find(i=>i.guid===g).id));else toggle(k.id)
 }
 async function add(){
  const of=list=>Object.fromEntries(list.filter(id=>source.measures[id]).map(id=>[id,source.measures[id]]));
  let first;
  if(source.ifcx){
   const curtainWalls=ids.filter(id=>source.rows.some(c=>c.guid===id&&c.curtain)),frames=ids.filter(id=>!curtainWalls.includes(id));
   const added=await invoke("add_ifcx_frames",{filePaths:source.ifcx.filePaths,selection:frames.map(id=>[id,order]),measures:of(frames),curtainWalls});
   for(const note of added.notes)toast.warning(note);
   if(added.combinations)toast.success("Kozijncombinaties overgenomen: "+added.combinations);
   first=added.frame;
   if(!first){
    markDirty();await refreshProject();await selectVliesgevel(added.curtainWall);activeWorkspaceView.set("editor");close();return
   }
  }else first=await invoke("add_ifc_frames",{filePath:source.path,selection:ids.map(id=>[id,order]),measures:of(ids)});
  markDirty();await refreshProject();await select({id:first});activeWorkspaceView.set("editor");switchTo("marks");
 }
 async function detach(){
  const id=await invoke("detach_ifc_frame",{id:$currentKozijn.id,which:chosen,mark:newMark});
  markDirty();await refreshProject();await select({id})
 }
 function leaves(n){return n.kind==='leaf'?1:n.children.reduce((s,c)=>s+leaves(c.node),0)}
 const phases=[["import","1  Overnemen"],["marks","2  Merken"],["export","3  Kozijnmodel"]];
</script>
<dialog bind:this={dialog} onclose={close} oncancel={e=>{if(busy)e.preventDefault()}}>
 <header><strong>IFC-selectie</strong>{#each phases as phase}<button class:on={tab===phase[0]} disabled={busy} onclick={()=>switchTo(phase[0])}>{phase[1]}</button>{/each}
 <button style="margin-left:auto" disabled={busy} onclick={close}>Sluiten</button></header>
 <main>
 <section>
 {#if source?.parts.length}
  {#key source.parts}<IfcModel parts={source.parts} highlighted={marks} selectable={allowed} {choose}/>{/key}
 {:else}<div class="empty"><strong>Gebouwmodel</strong><p>Open het bronbestand om kozijnen in 3D aan te wijzen.</p><button disabled={busy} onclick={()=>run(load)}>IFC openen</button><button disabled={busy} onclick={()=>run(loadIfcx)}>IFCX openen</button></div>{/if}
 </section>
 <fieldset disabled={busy}>
 {#if tab==="import"}
  <div><button onclick={()=>run(load)}>IFC openen</button><button title="Kies alle bestanden van het model tegelijk" onclick={()=>run(loadIfcx)}>IFCX openen</button></div>
  {#if source?.ifcx}
   <p>IFCX · schema {source.ifcx.schemaVersion||"niet vermeld"}</p>
   {#each source.ifcx.notes as note}<small>{note}</small>{/each}
   <div>
    <span class="size">Ruimte rondom in een sparing (mm) <input class="mm" type="number" min="0" max="100" aria-label="Ruimte rondom in een sparing (mm)" bind:value={gap} onchange={remeasure}/></span>
    <span class="size">Achter de buitenkant van de wand (mm) <input class="mm" type="number" min="0" max="500" aria-label="Achter de buitenkant van de wand (mm)" bind:value={reveal} onchange={remeasure}/></span>
   </div>
  {/if}
  <select bind:value={order} aria-label="Wandlagen"><option value={0}>Geen wandlagen overnemen</option><option value={1}>Eerste laag buitenblad</option><option value={-1}>Laatste laag buitenblad</option></select>
  <p>Selecteer het hele kozijn inclusief ramen en deuren. Controleer vakken, scharnierzijde en laagvolgorde.</p>
 {:else if tab==="marks"}
  <p>Alle exemplaren van het gekozen merk lichten op in het bronmodel. Bewerk het merk in de 2D-editor.</p>
 {:else}
  <p>Alleen kozijnen en hun onderdelen op de oorspronkelijke positie. Elk exemplaar krijgt zijn eigen IFC-identiteit.</p>
 {/if}
 <input aria-label="Filter" placeholder="Type, naam, merk, laag of materiaal" bind:value={query}/>
 {#if tab!=="marks"}
 <div><button onclick={()=>ids=visible.filter(c=>tab==="export"||valid(c)).map(c=>tab==="import"?c.guid:c.id)}>Selecteer gefilterde lijst</button><button onclick={()=>ids=[]}>Wis selectie</button></div>
 {/if}
 <div class="rows">{#each visible as c}
 {#if tab==="marks"}
 <button class="mark" class:on={$currentKozijn?.id===c.id} onclick={()=>run(()=>select(c))}>{c.mark} · {amount(c)}× · {Math.round(c.frame.outerWidth)} × {Math.round(c.frame.outerHeight)} mm</button>
 {:else}
 {@const id=tab==="import"?c.guid:c.id}
 <label class:on={ids.includes(id)}><input type="checkbox" disabled={tab==="import"&&!valid(c)} checked={ids.includes(id)} onchange={()=>toggle(id)}/>
 {#if tab==="import"}
 <b>{c.tag||c.name} · {c.label}</b> {c.interior?"binnen":""} · {c.width||"?"} × {c.height||"?"} mm
 {#if c.movements.length}<small>{c.movements.join(" · ")}</small>{/if}
 {#if c.tags.length}<small>Inbegrepen in dit merk · {c.tags.join(", ")}</small>{/if}
 <small>{c.level} · {c.typeName||c.name} · {c.operation}</small>
 <small>{c.curtain?c.panels+" panelen":c.m?"Geometrie · "+(shapeName(c.m.shape)?shapeName(c.m.shape)+" · ":"")+(c.m.layout?leaves(c.m.layout):c.m.panels.length||1)+" vak(ken)":unsupported(c)||"Alleen bronmaat"} {c.m?.note||""}</small>
 {#if c.layers.length}<small>{c.layers.map(([n,d])=>n+" "+Math.round(d)+" mm").join(" / ")}</small>{/if}
 {:else}{c.mark} · {amount(c)}× · {c.name}{/if}</label>
 {/if}
 {/each}</div>
 {#if tab==="marks"&&$currentKozijn}
  {#if $currentKozijn.studio?.ifcReview}<small>{$currentKozijn.studio.ifcReview}</small>{/if}
  {#if amount($currentKozijn)>1}
   <select aria-label="Exemplaar" bind:value={chosen}><option value="">Kies exemplaar in lijst of model</option>{#each occurrences($currentKozijn) as i}<option value={i.id}>{i.tag||i.guid} · {i.level}</option>{/each}</select>
   <input placeholder="Nieuw merk" bind:value={newMark}/><button disabled={!chosen||!newMark.trim()} onclick={()=>run(detach)}>Loskoppelen</button>
  {/if}
  <button onclick={()=>{activeWorkspaceView.set("editor");close()}}>Merk bewerken</button>
 {:else if tab!=="marks"}
  <button class="primary" disabled={!ids.length} onclick={()=>run(tab==="import"?add:()=>exportIfcPartsProject(ids))}>{tab==="import"?"Toevoegen ("+ids.length+")":"Onderdelen IFC ("+picked.reduce((n,k)=>n+amount(k),0)+")"}</button>
 {/if}
 {#if busy}<p role="status">IFC verwerken…</p>{/if}
 {#if error}<p role="alert">{error}</p>{/if}
 </fieldset>
 </main>
</dialog>
<style>
 dialog{margin:auto;background:#202733;color:#f5f7fa;border:1px solid #596879;width:94vw;max-width:1550px;padding:14px;border-radius:8px}dialog::backdrop{background:#0009}
 header{display:flex;align-items:center;gap:8px;margin-bottom:12px}strong{font-size:16px;margin-right:12px}
 main{display:grid;grid-template-columns:1.55fr 1fr;height:76vh;gap:16px}section,fieldset{display:flex;flex-direction:column;min-width:0;min-height:0;gap:7px}fieldset{border:0;overflow:auto;padding:0 6px}
 .empty{margin:auto;text-align:center}.rows{overflow:auto;flex:1;min-height:100px}
 label,.mark{display:block;width:100%;text-align:left;padding:9px;border-bottom:1px solid #465260;overflow-wrap:anywhere}
 .size{display:flex;align-items:center;justify-content:space-between;max-width:380px}.mm{width:75px}
 small{display:block;color:#ffdc95;margin-top:3px}input,button,select{background:#303c4d;border:1px solid #586578;color:white;border-radius:4px;padding:7px;margin:2px;max-width:100%}input[type=checkbox]{accent-color:#ffb42c}button:disabled{opacity:.55}.primary,.on{background:#704407;border-color:#ffc44f}button:hover{border-color:#ffc44f}p{line-height:1.4;margin:4px 0}[role=alert]{color:#ffb5a4}
 @media(max-width:850px){main{grid-template-columns:1fr;grid-template-rows:42% 58%}.empty{margin:0}header{flex-wrap:wrap}}
</style>