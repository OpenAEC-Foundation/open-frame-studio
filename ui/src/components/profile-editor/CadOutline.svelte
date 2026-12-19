<script>
 import {onDestroy} from "svelte";
 import {profileEditor} from "../../stores/profileEditor.js";
 import {rebate} from "../../lib/designRun.js";
 import {cadOutline,cadRooms} from "../../lib/profileCad.js";
 let include=false,rows=[],index=0,scale=null,worker=null,name="",error="",active=false,replace=false,skipped=0;
 onDestroy(()=>worker?.terminate());
 function read(file){
  if(!file)return;
  worker?.terminate();worker=null;rows=[];include=false;index=0;error="";replace=false;
  const ext=file.name.split(".").pop().toLowerCase();
  if(!["dwg","dxf"].includes(ext)||file.size>32*1024*1024){error="Kies DWG of DXF tot 32 MB";return}
  name=file.name.replace(/\.[^.]+$/,"");
  const task=new Worker(new URL("../../lib/hsCad.worker.js",import.meta.url),{type:"module"});
  worker=task;
  function end(msg){
   task.terminate();
   if(worker===task){worker=null;error=msg}
  }
  task.onerror=()=>end("CAD-lezer kon dit bestand niet openen");
  task.onmessage=({data})=>{
   if(worker!==task)return;
   if(data.error)return end(data.error);
   rows=data.doc.rows.filter(r=>r.kind==="POLYGON");
   scale=data.doc.scale;skipped=data.doc.skipped+data.doc.rows.length-rows.length;
   end(rows.length?"":"Geen gesloten polylijnen zonder bogen gevonden.");
  };
  file.arrayBuffer().then(buffer=>task.postMessage({ext,bytes:new Uint8Array(buffer)},[buffer])).catch(()=>end("Leesfout"));
 }
 function validate(row,unit){try{return cadOutline(row,unit)}catch(e){return {error:e.message}}}
 $: candidate=validate(rows[index],scale);
 function readRooms(rows,index,scale){
  try{return cadRooms(rows,index,scale)}catch{return []}
 }
 $: rooms=include?readRooms(rows,index,scale):[];
 function apply(){
  if(!candidate.crossSection||($profileEditor.isDirty&&!replace))return;
  profileEditor.loadProfile({id:null,name,manufacturer:"",series:"",applicableAs:["frame"],material:"wood",ufValue:0,...candidate,innerWalls:rooms,...(rebate(candidate)?{sponning:rebate(candidate)}:{})});
  profileEditor.updateProfile({});active=false;replace=false
 }
</script>
<button type="button" on:click={()=>active=!active}>Profiel uit DXF / DWG</button>
{#if active}
 <input aria-label="CAD-bestand" type="file" accept=".dwg,.dxf" on:change={e=>read(e.currentTarget.files[0])}/>
 {#if worker}Lezen…{/if}
 {#if error}<span role="alert">{error}</span>{/if}
 {#if rows.length}
  <label>Laag en contour <select bind:value={index}>{#each rows as row,i}<option value={i}>{row.layer} · #{i+1} ({row.pts.length})</option>{/each}</select></label>
  <label>mm per tekeneenheid <input type="number" step="any" min="0" bind:value={scale}/></label>
  {#if candidate.error}{candidate.error}{:else}
  <label><input type="checkbox" bind:checked={include}/>Binnencontouren als tekenlaag ({rooms.length}) · controleer lagen</label>
  <svg viewBox={[-2,-2,candidate.width+4,candidate.depth+4].join(" ")}><polygon fill="#c69d69" points={candidate.crossSection.map(q=>q.join(",")).join(" ")}/>{#each rooms as room}<polygon points={room.map(q=>q.join(",")).join(" ")} fill="#283640"/>{/each}</svg>
  {#if rebate(candidate)}Sponning {rebate(candidate).position} · {rebate(candidate).width} × {rebate(candidate).depth} mm{:else}Sponning handmatig controleren{/if}
  <strong>{candidate.width} × {candidate.depth} mm</strong>
  <small>Alleen de gekozen buitenlijn. {skipped} overige objecten overgeslagen. Controleer materiaal, sponning en Uf vóór gebruik.</small>
  {#if $profileEditor.isDirty}<label><input type="checkbox" bind:checked={replace}/> Huidige onopgeslagen bewerkingen vervangen</label>{/if}
  <button disabled={$profileEditor.isDirty&&!replace} on:click={apply}>Als nieuw houtprofiel laden</button>
  {/if}
 {/if}
{/if}
<style>
 button,input,select{max-width:100%;color:var(--text-primary);background:var(--bg-surface);border:1px solid var(--border-color);border-radius:4px;padding:6px;box-sizing:border-box;text-align:left}
 button{cursor:pointer}button:disabled{opacity:.5}svg{width:100%;height:100px}label{min-width:0}
</style>