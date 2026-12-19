<script>
 import {allProfiles} from "../../stores/profiles.js";
 import {commit,changeType,syncLeaf,clone} from "../../lib/editFrames.js";
 import {updateEdgeConfig} from "../../stores/kozijn.js";
 import {junctions,planWork,sillAdvice,partNotes,beadAdvice,lockPlan} from "../../lib/orderEngineering.js";
 export let k,production,g,run,save,cfg,download,check;
 let vent=false,index=0,system="",source="",label="",flow=0;
 $: details=junctions(k,g,$allProfiles);
 $: work=planWork(k,production,g);
 $: beads=beadAdvice(k,g,vent);
 $: sill=sillAdvice(k);
 $: eligible=k.frame.material?.wood&&!k.interior&&!k.layout;
 function template(i){
  const field=g?.cellRects?.find(r=>r.cellIndex===i);
  const c=k.cells[i],blank={width:null,length:null,depth:null,offset:null};
  const data={drills:[],article:"",revision:"",direction:c.openingDirection,hinge:k.studio?.cells?.[i]?.hinge??null,referenceHeight:(field?.openingBounds??field?.rect)?.height,
    points:Array.from({length:Math.min(20,c.hardwareSet.locking.lockingPoints)},()=>({z:null,slot:blank,kom:blank}))};
  download(k.mark+"-vak-"+(i+1)+"-mal.json",JSON.stringify(data,null,2),"application/json")
 }
 async function loadTemplate(i,file){
  if(!file)return;
  if(file.size>50000)throw Error("Ordermal te groot");
  const source=k,raw=JSON.parse(await file.text());
  check();if(k!==source)return;
  lockPlan(k,g,i,raw);
  const a=clone(k);a.studio??={};(a.studio.lockTemplates??={})[i]=raw;
  if(confirm("Ordermal aan vak "+(i+1)+" koppelen?"))await commit([a])
 }
 async function apply(action){
  check();
  const a=clone(k);a.studio??={};
  if(action==="hardware")a.studio.resolveHardware=true;
  if(action==="seats"){
   if(beads.length!==4)throw Error("Geen passende combinatie");
   a.studio.details??={};
   for(const b of beads)(a.studio.details[b.side]??={}).bead=b.bead;
  }
  if(action==="bead"){
   if(!eligible)throw Error("Kies een houten buitenkozijn met raster");
   for(const c of a.cells)if(c.panelType==="fixed_glass"&&!c.glaslat&&c.glazing?.thicknessMm===24)
    c.glaslat={position:"binnen",widthMm:15,heightMm:17,material:a.frame.material.wood,mitered:true}
  }
  if(action==="vent"){
   const c=a.cells[index];
   if(!c||!label.trim()||!(flow>0&&Number.isFinite(flow)))throw Error("Artikel en opgegeven capaciteit ontbreken");
   if(c.panelType!=="fixed_glass"&&c.panelType!=="ventilation")throw Error("Kies een vast glasvak of rooster");
   changeType(c,"ventilation");c.glaslat=null;syncLeaf(a,index);
   (a.studio.vents??={})[index]={article:label.trim(),flow}
  }
  if(action==="system"){
   const s=cfg.systems?.find(s=>s.name===system);
   if(!s||s.interior!==!!k.interior||s.material!==JSON.stringify(k.frame.material)||s.types!==k.cells.map(c=>c.panelType).join()||s.width!==k.frame.frameWidth||s.depth!==k.frame.frameDepth||k.layout)throw Error("Controleer materiaal, vaktypen, raster en houtmaat van het systeem");
   Object.assign(a.frame,clone(s.profiles));
   if(s.beads){a.studio.details??={};s.beads.forEach((v,i)=>{if(v)(a.studio.details[i]??={}).bead=v})}
   a.cells.forEach((c,i)=>Object.assign(c,clone(s.cells[i])));
   a.studio.system={name:s.name,source:s.source};a.studio.resolveHardware=true
  }
  if(action==="bead"&&JSON.stringify(k.cells)===JSON.stringify(a.cells))throw Error("Geen ontbrekende glaslatten voor dit glastype");
  if(!confirm("Wijzig "+k.mark+" voor alle posities? Controleer de aansluitdetails na toepassing."))return;
  if(!await commit([a]))throw Error("Wijziging niet verwerkt")
 }
 async function store(){
  if(!system.trim()||!source.trim()||k.layout)throw Error("Vul systeemnaam en bronrevisie in bij een rasterkozijn");
  const pick=(o,names)=>Object.fromEntries(names.map(n=>[n,o[n]??null]));
  const s={name:system.trim(),source:source.trim(),interior:!!k.interior,material:JSON.stringify(k.frame.material),types:k.cells.map(c=>c.panelType).join(),width:k.frame.frameWidth,depth:k.frame.frameDepth,
   beads:[0,1,2,3].map(i=>k.studio?.details?.[i]?.bead??null),
   profiles:pick(k.frame,["profile","profileSnapshot","topProfile","bottomProfile","leftProfile","rightProfile","sillProfile"]),
   cells:k.cells.map(c=>pick(c,["sashProfile","sashWidth","sashDepth","sashProfileSnapshot","glaslat"]))};
  await save(c=>{if(c.systems?.some(r=>r.name===s.name))throw Error("Gebruik een nieuwe systeemnaam");(c.systems??=[]).push(clone(s))})
 }
</script>
<article>
<h3>Profielen en bewerkingen · {k.mark}</h3>
<p>Voorstellen gelden voor alle posities. Toets artikel, draagvermogen en freesmal vóór productie.</p>
<button on:click={()=>run(()=>apply("hardware"))}>Automatisch beslag bepalen</button>
{#if eligible}<button on:click={()=>run(()=>apply("bead"))}>Ontbrekende binnenlatten 15 × 17 bij vast glas 24 mm invullen</button>{/if}
{#if beads.length}
<p>{beads.map((b,i)=>["Links","Rechts","Boven","Onder"][i]+" · "+b.label+" ("+b.available+" mm ruimte)").join(" / ")}</p>
<label><input type="checkbox" bind:checked={vent}/>Ventilatielat onder bij buitenbeglazing</label>
<button on:click={()=>run(()=>apply("seats"))}>Latmodellen per rand toepassen</button>
{:else if vent}<button on:click={()=>vent=false}>Ventilatielat past niet · herstel voorstel</button>{/if}
{#if sill}<button on:click={()=>run(async()=>{check();if(confirm("Dorpel en neuten toepassen op alle posities?"))await updateEdgeConfig(3,{dtsArticle:sill.id},k.id)})}>{sill.label} toepassen</button>{/if}
{#if g?.dts}<p>{g.dts.article} · {g.dts.blocks.map(b=>b.article).join(" / ")} {g.dts.issue||""}</p>{/if}
{#each work as a,i}
<p>Vak {a.vak} · {a.width} × {a.height} · {a.steps.join(" → ")} · {a.hardware.join(", ")||"Geen beslagregels"}</p>
{#if a.lock}
<p>Meerpuntsluiting · {a.lock.issue??a.lock.article+" · "+a.lock.revision}</p>
{#if k.cells[i].hardwareSet?.locking?.lockType==="multi_point"}
<button on:click={()=>template(i)}>Malformaat vak {i+1}</button>
<label>Ordermal JSON <input type="file" accept=".json" on:change={e=>{const f=e.target.files[0];run(()=>loadTemplate(i,f))}}/></label>
<p>z vanaf onderzijde vakopening, offset per kast en kom omhoog positief, alle maten in mm. Optionele drills per slot of kom met part, z, y vanaf buitenvlak, diameter en depth. Controleer de profielpassing afzonderlijk.</p>
{/if}
{#each a.lock.operations??[] as op}<p>{op.part} {op.side} · hart {op.z} · {op.from}–{op.to} · breed {op.width} · diep {op.depth} mm</p>{/each}
{#each a.lock.drills??[] as d}<p>Boring {d.part} · z {d.z} · y {d.y} · Ø{d.diameter} × {d.depth} mm</p>{/each}
{#if a.lock.operations}<button on:click={()=>download("bewerkingen-vak-"+(i+1)+".json",JSON.stringify(a.lock,null,2),"application/json")}>Bewerkingsstudie downloaden</button>{/if}
{#if k.studio?.lockTemplates?.[i]}<button on:click={()=>run(async()=>{check();const a=clone(k);delete a.studio.lockTemplates[i];if(confirm("Ordermal ontkoppelen?"))await commit([a])})}>Mal ontkoppelen</button>{/if}
{/if}
{/each}
<button on:click={()=>download(k.mark+"-werkplan.json",JSON.stringify(work,null,2),"application/json")}>Bewerkingsvoorstel downloaden</button>
<h3>Ventilatierooster in vast vak</h3>
<select bind:value={index} aria-label="Roostervak">{#each work as a,i}<option value={i}>Vak {a.vak} · {a.kind}</option>{/each}</select>
<input placeholder="Roosterartikel" bind:value={label}/><label>dm³/s<input type="number" bind:value={flow}/></label>
<button on:click={()=>run(()=>apply("vent"))}>Vak vervangen door rooster</button>
{#each Object.entries(k.studio?.vents??{}) as [i,v]}{#if k.cells[i]?.panelType==="ventilation"}<p>Vak {Number(i)+1} · {v.article} · {v.flow} dm³/s opgegeven</p>{/if}{/each}
<h3>Leverancierssystemen in dit project</h3>
<input placeholder="Systeemnaam" bind:value={system}/><input placeholder="Leverancier en revisie" bind:value={source}/>
<button on:click={()=>run(store)}>Profielen en glaslatten vastleggen</button>
{#each cfg.systems??[] as s}<button on:click={()=>{system=s.name;run(()=>apply("system"))}}>{s.name} · {s.source} toepassen</button>{/each}
<h3>Automatische randdetails · {details.length}</h3>
<div class="details">{#each details as d,i}
<section><b>{d.title}</b><img alt={d.title} src={"data:image/svg+xml;charset=utf-8,"+encodeURIComponent(d.svg)}/>
<p>{d.notes.map(n=>partNotes[n]||n).join(" · ")}</p>
<button on:click={()=>download(k.mark+"-detail-"+(i+1)+".svg",d.svg,"image/svg+xml")}>Detail SVG</button></section>
{/each}</div></article>
<style>article{padding:14px;background:var(--bg-surface)}.details{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,290px),1fr));gap:10px}img{display:block;width:100%;height:280px;background:white;margin:8px 0}button,input,select{background:var(--bg-surface);color:inherit;border:1px solid var(--border-color);border-radius:4px;padding:7px;margin:4px;max-width:100%}button{cursor:pointer}button:hover{border-color:var(--amber)}</style>