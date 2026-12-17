<script>
 import {onMount} from "svelte";
 import {_} from "svelte-i18n";
 import {currentKozijn} from "../../stores/kozijn.js";
 import {allProfiles} from "../../stores/profiles.js";
 import {profileEditor} from "../../stores/profileEditor.js";
 import {invoke} from "../../lib/tauri.js";
 import {clone,commit,readLibrary,saveLibrary,applySet,changeType,FALLBACK_PRESETS} from "../../lib/editFrames.js";
 import {aansluitDoorsnede,edgeFields,FILL} from "../../lib/aansluitDoorsnede.js";
 import {defaultCarrier,FOLIE_TYPES,carrierOf,overigOf,defaultLat} from "../../lib/edgeLatten.js";
 export let close;
 const labels=["Linkerstijl","Rechterstijl","Bovendorpel","Onderdorpel","Raamhout","Deurhout"];
 const keys=["left","right","top","bottom","sash","door"];
 const base=$currentKozijn;
 const draft={...profileEditor.getExportData(),id:"@draft",name:"Bewerkt profiel (voorbeeld)"};
 const material=base?.frame.material?.wood?"wood":base?.frame.material;
 const library=[draft,...($allProfiles||[])].filter(p=>p.material===material);
 const f=base?.frame;
 const ids=Object.fromEntries(keys.map((key,i)=>[key,i<4?(f?.[key+"Profile"]||f?.profile)?.id:base?.cells.find(c=>(key==="door")===(c.panelType==="door"))?.sashProfile?.id||""]));
 let scheme={name:"",ids,material,interior:!!base?.interior,edges:Array.from({length:4},(_,i)=>{
 const e=f?.edges?.[i];return clone({carrier:carrierOf(e)||null,overig:overigOf(e),folieBinnen:e?.folieBinnen||"geen",folieBuiten:e?.folieBuiten||"geen"})
 }),wall:clone(f?.aansluiting?.wall||{})};
 let sets=readLibrary("profileSets"),dialog,side=0,sample="",glass="",message="",issue="",section=null,viewBox="",revision=0,fieldIndex=0,fieldCount=0;
 let air=Math.max(0,(scheme.wall.cavityMm||0)-(scheme.wall.insulationMm||0));
 onMount(()=>dialog.showModal());
 $: edge=scheme.edges[side];
 $: wall=scheme.wall;
 $: dirty=Object.values(scheme.ids).includes("@draft");
 function load(s){scheme=clone(s);air=Math.max(0,(s.wall.cavityMm||0)-(s.wall.insulationMm||0));message=""}
 function build(s,gap){
   const n=clone(base),model=clone(s);
   model.wall.cavityMm=(model.wall.insulationMm||0)+gap;
   model.edges=model.edges.map((e,i)=>({...n.frame.edges?.[i],...e,latten:undefined,spouwlat:undefined}));
   applySet(n,model,library);
   return n
 }
 function local([u,v],i){return [[u,-v],[-u,-v],[v,-u],[-v,-u]][i]}
 async function preview(s,i,gap,mode,preset,index){
   const rev=++revision;
   if(!base)return;
   try{
    const n=build(s,gap);
    if(mode&&!n.layout)n.cells.forEach(c=>changeType(c,mode));
    if(preset!==""){const p=FALLBACK_PRESETS[preset];n.cells.forEach(c=>c.glazing={glassType:p.type,thicknessMm:p.thickness,ugValue:p.ug,panes:p.panes,spacerType:p.spacer})}
    if(mode)applySet(n,{...s,edges:null,wall:null},library);
    const geo=await invoke("preview_frame",{data:JSON.stringify(n)});
    if(rev!==revision)return;
    const fields=edgeFields(n.frame,geo.cellRects,i,geo.dts);
    fieldCount=fields.length;
    const e=n.frame.edges[i];
    const d=aansluitDoorsnede(n,i,{profiles:library,field:fields[index]||fields[0],dts:geo.dts,carrier:carrierOf(e),overig:overigOf(e)});
    const shapes=d.shapes.map(sh=>({...sh,points:sh.points.map(p=>local(p,i))}));
    const pts=shapes.flatMap(sh=>sh.points),xs=pts.map(p=>p[0]),ys=pts.map(p=>p[1]),x=Math.min(...xs),y=Math.min(...ys);
    viewBox=[x-10,y-10,Math.max(...xs)-x+20,Math.max(...ys)-y+20].join(" ");
    section={...d,shapes};issue="";
   }catch(e){if(rev===revision){issue=String(e);section=null}}
 }
 $: preview(scheme,side,air,sample,glass,fieldIndex);
 async function apply(){
   try{if(await commit([build(scheme,air)]))close()}catch(e){issue=String(e)}
 }
 function save(){
   const item=clone(scheme);item.wall.cavityMm=(item.wall.insulationMm||0)+air;
   sets=saveLibrary("profileSets",item);message="Set bewaard op dit apparaat"
 }
</script>
<dialog bind:this={dialog} onclose={close}>
 <header><strong>Profielset · {base?.mark||"geen selectie"}</strong><button onclick={close}>Sluiten</button></header>
 {#if !base}Selecteer eerst een kozijn in de projectverkenner.
 {:else}
 <main><div class="controls">
 <select aria-label="Opgeslagen profielset" onchange={e=>load(sets[e.target.value])}><option disabled selected>Kies een profielset</option>{#each sets as t,i}<option value={i}>{t.name}</option>{/each}</select>
 <input placeholder="Naam profielset" value={scheme.name} oninput={e=>scheme.name=e.target.value}/><button onclick={save} disabled={!scheme.name.trim()||dirty||!!issue}>Bewaar set</button>
 <p>{message}</p>
 {#each keys as key,i}
 <label>{labels[i]}<select value={scheme.ids[key]} onchange={e=>scheme.ids[key]=e.target.value}><option value="">Ongewijzigd</option>
 {#each library.filter(p=>p.id==="@draft"||p.id===scheme.ids[key]||p.applicableAs?.some(a=>(i<4?["frame","kozijn_stijl",...(i===3?["sill","onderdorpel"]:i===2?["bovendorpel"]:[])]:["sash","sliding_sash","deur_stijl","raam_stijl"]).includes(a))) as p}
 <option value={p.id}>{p.name} · {p.width}×{p.depth}</option>{/each}</select></label>
 {/each}
 <h3>Wand · mm</h3>
 {#each [["innerLeafMm","Binnenblad"],["insulationMm","Isolatie"],["outerLeafMm","Buitenblad"],["neggeMm","Negge"]] as [key,title]}
 <label>{title}<input type="number" min={key==="neggeMm"?-2000:0} max="2000" value={scheme.wall[key]} onchange={e=>scheme.wall[key]=e.target.valueAsNumber}/></label>
 {/each}
 <label>Luchtspouw<input type="number" min="0" bind:value={air}/></label>
 <p>Totaal {(wall.innerLeafMm||0)+(wall.insulationMm||0)+air+(wall.outerLeafMm||0)} mm</p>
 <h3>{labels[side]} · aansluiting</h3>
 <button onclick={()=>scheme.edges[side].carrier=edge.carrier?null:defaultCarrier()}>{edge.carrier?"Drager verwijderen":"+ Spouwlat"}</button>
 {#if edge.carrier}
 {#each [["width","Breedte"],["height","Dikte"],["offsetMm","Dieptepositie"]] as [key,label]}
 <label>{label}<input type="number" value={scheme.edges[side].carrier[key]} onchange={e=>scheme.edges[side].carrier[key]=e.target.value}/></label>{/each}
 <button onclick={()=>scheme.edges[side].carrier.width=Math.max(1,(wall.outerLeafMm||0)+air+(wall.insulationMm||0)-(wall.neggeMm||0)-(edge.carrier.offsetMm||0))}>Tot binnenblad</button>
 {/if}
 {#each edge.overig as lat,j}
 <p>Extra lat · breedte, dikte, positie</p>
 {#each ["width","height","offsetMm"] as key}<input type="number" aria-label={key} value={scheme.edges[side].overig[j][key]} onchange={e=>scheme.edges[side].overig[j][key]=e.target.valueAsNumber}/>{/each}
 <button onclick={()=>scheme.edges[side].overig=edge.overig.filter((_,idx)=>idx!==j)}>Wis lat</button>
 {/each}
 <button onclick={()=>scheme.edges[side].overig=[...edge.overig,defaultLat()]}>+ Extra lat</button>
 {#each ["folieBinnen","folieBuiten"] as key}<label>{$_("edge."+key)}<select value={scheme.edges[side][key]} onchange={e=>scheme.edges[side][key]=e.target.value}>{#each FOLIE_TYPES as type}<option value={type}>{$_("edge.folie."+type)}</option>{/each}</select></label>{/each}
 </div>
 <div class="preview">
 <div>{#each labels.slice(0,4) as label,i}<button class:on={side===i} onclick={()=>{side=i;fieldIndex=0}}>{label}</button>{/each}</div>
 <div>Proefvak <select aria-label="Proefvak" disabled={!!base.layout} bind:value={sample}><option value="">Project</option><option value="fixed_glass">Vast glas</option><option value="turn_tilt">Draaikiep</option><option value="door">Deur</option></select>
 <select aria-label="Proefglas" bind:value={glass}><option value="">Projectglas</option>{#each FALLBACK_PRESETS as p,i}<option value={i}>{p.type} {p.thickness}</option>{/each}</select>
 {#if fieldCount>1}<select bind:value={fieldIndex}>{#each Array(fieldCount) as _,i}<option value={i}>Vak {i+1}</option>{/each}</select>{/if}</div>
 {#if section}
 <strong>Binnen</strong>
 <svg {viewBox} aria-label="Samengestelde profieldoorsnede">
 {#each section.shapes as sh}
 <path d={"M"+sh.points.map(p=>p.join(",")).join("L")+(sh.line?"":"Z")} stroke={sh.kind==="folie"?"#c0392b":"#283744"} stroke-width={sh.line?1.6:.55} fill={sh.line?"none":FILL[sh.kind]||"#eee"} stroke-dasharray={sh.dash}/>
 {/each}
 </svg>
 <strong>Buiten · {section.width} × {section.depth} mm</strong>
 <div>{section.legend.map(x=>x.detail).filter(Boolean).join(" · ")}</div>
 {#each section.notes as note}<div>{$_("edge.sectionNote."+note)}</div>{/each}
 {/if}
 <p>{issue} {dirty?"Bewaar het bewerkte profiel eerst in de bibliotheek.":""}</p>
 <button disabled={!section||dirty||!!issue} onclick={apply}>Profielen, randen en wand toepassen op {base.mark}</button>
 <small>Proefvak en proefglas gelden alleen voor het voorbeeld.</small>
 </div></main>
 {/if}
</dialog>
<style>
dialog{margin:auto;padding:16px;width:min(1100px,94vw);background:var(--bg-surface);color:var(--text-primary);border:1px solid var(--border-color);border-radius:10px;font-size:12px}dialog::backdrop{background:#0007}
header,label{display:flex;align-items:center;justify-content:space-between;gap:8px}main{display:grid;grid-template-columns: minmax(265px,32%) 1fr;gap:12px}.controls,.preview{overflow:auto;max-height:76vh;padding:8px}.preview{text-align:center}.preview div{margin:6px 0}
svg{display:block;width:100%;height:40vh;background:#f8f6ef;margin:6px 0}button,input,select{padding:5px;color:var(--text-primary);background:var(--oa-docbar);border:1px solid var(--border-color);border-radius:4px;margin:2px;max-width:100%}button{cursor:pointer}button.on,button:hover{border-color:var(--amber)}label select{width:63%}input[type=number]{width:75px}small{display:block;margin:6px}button:disabled{opacity:.55}
</style>