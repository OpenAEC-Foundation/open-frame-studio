<script>
 import {onMount} from "svelte";
 import {project,markDirty,refreshProject} from "../../stores/project.js";
 import {selectKozijn} from "../../stores/kozijn.js";
 import {invoke} from "../../lib/tauri.js";
 import {returnIfcModel,importIfcFile,exportIfcProjectWithLod} from "../../lib/export.js";
 export let close,lod;
 let dialog, parsed, outgoing=false, query="", checked=[], order=0, busy=false,error="";
 onMount(()=>dialog.showModal());
 $: rows=outgoing?($project?.kozijnen||[]):(parsed?.candidates||[]);
 $: visible=rows.filter(c=>[c.name,c.kind,c.interior?"binnenkozijn":"",c.operation,c.typeName,c.tag,c.mark,c.material,c.level].join(" ").toLowerCase().includes(query.toLowerCase()));
 const valid=c=>outgoing||!!(c.guid&&c.placement&&c.width>=200&&c.width<=12000&&c.height>=200&&c.height<=12000);
 async function run(fn){
  if(busy)return;
  busy=true;error="";
  try{await fn()}catch(e){error=String(e)}finally{busy=false}
 }
 async function add(){
  const first=await invoke("add_ifc_frames",{filePath:parsed.filePath,selection:checked.map(c=>[c.guid,order])});
  markDirty();await refreshProject();await selectKozijn(first);close();
 }
</script>
<dialog bind:this={dialog} onclose={close}>
 <button style="float:right" onclick={close}>Sluiten</button>
 <h2>IFC · {outgoing?"Klantbestand":"Bewerkbare kozijnen"}</h2>
 <fieldset disabled={busy}>
 <button onclick={()=>{outgoing=!outgoing;checked=[];query=""}}>{outgoing?"Naar import":"Naar export"} →</button>
 {#if !outgoing}
 <button onclick={()=>run(async()=>{parsed=await importIfcFile();checked=[]})}>IFC openen</button>
 <p>Rechthoekige basismodellen op IFC-positie. Controleer materiaal, vakken en negge. Grijs betekent ontbrekende positie, ID of ongeschikte maat.</p>
 <select bind:value={order} aria-label="Wandlagen">
 <option value={0}>Geen wandlagen overnemen</option>
 <option value={1}>Eerste laag buitenblad</option>
 <option value={-1}>Laatste laag buitenblad</option>
 </select>
 <p>Vanaf drie lagen geldt het midden als spouw inclusief isolatie. Controleer de laagvolgorde per selectie.</p>
 {:else}
 <button onclick={()=>run(()=>exportIfcProjectWithLod(lod))}>Alle projectkozijnen · zonder brongebouw</button>
 {/if}
 <input placeholder="Type, naam, merk, laag of materiaal" bind:value={query}/>
 <button onclick={()=>checked=visible.filter(valid)}>Selecteer gefilterde lijst</button>
 <button onclick={()=>checked=[]}>Wis selectie</button>
 <div>{#each visible as c}
 <label><input type="checkbox" disabled={!valid(c)} bind:group={checked} value={c}/>
 {[c.kind,c.interior?"Binnenkozijn":"",c.operation,c.typeName,c.level,c.tag||c.mark,c.name,c.material].filter(Boolean).join(" · ")} — {c.width??c.frame?.outerWidth??"?"} × {c.height??c.frame?.outerHeight??"?"} mm
 {#if c.layers?.length}<small>Wand · {c.layers.map(([n,d])=>n+" "+d+" mm").join(" / ")}</small>{/if}</label>
 {/each}</div>
 <button disabled={!checked.length} onclick={()=>run(outgoing?()=>exportIfcProjectWithLod(lod,checked.map(c=>c.id)):add)}>{outgoing?"Exporteer selectie":"Toevoegen"} ({checked.length})</button>
 {#if outgoing}
 <hr/>
 <strong>Volledig gebouw met IFC-typekoppelingen</strong>
 <p>Selecteer geïmporteerde kozijnen en kies het oorspronkelijke Revit-IFC. Bewaar de gebouwkopie onder een nieuwe naam. Alleen unieke, ongedraaide Brep-typemodellen in mm. Controleer bestaande typegegevens en hoeveelheden na maatwijzigingen.</p>
 <button disabled={!checked.length} onclick={()=>run(()=>returnIfcModel(checked.map(c=>c.id)))}>Terugplaatsen in gebouwkopie ({checked.length})</button>
 {/if}
 </fieldset>
 {#if busy}<p role="status">IFC verwerken…</p>{/if}
 {#if error}<p role="alert">{error}</p>{/if}
</dialog>
<style>dialog{margin:auto;background:#292c35;color:white;border:1px solid #676970;width:min(760px,90vw);padding:18px}fieldset{border:0}div{max-height:38vh;overflow:auto}label,small{display:block;padding:6px;border-bottom:1px solid #555}small{color:#ffd17a}button,input,select{padding:6px;margin:4px}input:not([type=checkbox]){width:260px}dialog::backdrop{background:#0008}</style>
