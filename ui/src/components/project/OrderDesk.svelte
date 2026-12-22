<script>
 import {snapshotLayer} from "../../lib/projectLayer.js";
 import {holesOf,partPath} from "../../lib/partPaths.js";
 import {snapshots,removeCopy,recoveryMessage} from "../../lib/recovery.js";
 import {visuals,undo,redo,canUndo,canRedo} from "../../stores/history.js";
 let backups=[];
 async function listCopies(){backups=await snapshots()}
 import {allProfiles} from "../../stores/profiles.js";
 import {control,profileSources,readPrices,drawingPages} from "../../lib/engineering.js";
 import {approvalKey,ironmongery,defaults,standard,schedule,budget,products,positions,elevation,pathData,validateRelease,projectWarnings} from "../../lib/orderControl.js";
 import {scan,count,mm} from "../../lib/contourDesk.js";
 import {commit,applySet,readLibrary} from "../../lib/editFrames.js";
 import {printBook} from "../../lib/detailBook.js";
 import {ledger} from "../../lib/orderFlow.js";
 import {optimise} from "../../lib/projectOps.js";
 import {exportIfcPartsProject,exportIfcProjectWithLod} from "../../lib/export.js";
 import {project} from "../../stores/project.js";
 import {activeWorkspaceView} from "../../stores/ui.js";
 import {invoke,isTauri} from "../../lib/tauri.js";
 import MaterialScene from "./MaterialScene.svelte";
 import {assemblyParts} from "../../lib/orderEngineering.js";
 import Workbench from "./Workbench.svelte";
 import {coupling,book} from "../../lib/workStudy.js";
 import OrderFlow from "./OrderFlow.svelte";
 import OrderEngineering from "./OrderEngineering.svelte";
 import TraceSheet from "./TraceSheet.svelte";
 import {issueArchive} from "../../lib/issueArchive.js";
 export let frames,k,unit,items,cfg,cache,rows,totals,plan,transport,save,run,csv,download,check,money,picked,key;
 const clone=x=>JSON.parse(JSON.stringify(x));
 const tabs=["Vrijgave","Tekeningen","Bedrijf","Kosten","Voorraad","Werkvloer","Onderlegger","Levering","Herstel","Techniek","Orderverloop","Projectaanpak"];
 const presets=["Werkvoorbereider","Tekenaar","Calculator","Productie"];
 let mode=0,role=presets[0];
 try{role=localStorage.getItem("ofs-workspace")||presets[0]}catch{}
 function workspace(){mode=[0,1,3,5][presets.indexOf(role)]??0;try{localStorage.setItem("ofs-workspace",role)}catch{}}
 workspace();
 let rules=clone({...defaults,...cfg.company}),selected=[],color="",inside="",name="",verify=false,method=false,review=false,code="",report="",facade="",instruction="",time=0,stock=clone(cfg.available??{}),other=[],explode=0,profile="onderdelen",customer="",alt=0,option="",filter="",rackIndex=0,loaded=1;
 let postWidth=67,turn=45,gap=5,setIndex=-1;
 const sets=readLibrary("profileSets");
 $: connection=safe(()=>assemblyParts(chosen,turn,gap,postWidth));
 $: layout=connection.entries??[];
 $: assembly=layout.length?bundle(chosen,layout,cache,connection.joins):null;
 function bundle(selection,layout,data,joins){
  const maxH=Math.max(...selection.map(a=>a.frame.outerHeight));
  const parts=layout.flatMap((b,i)=>data[b.id].map(p=>({...p,bundle:{...b,base:selection[i].frame.outerHeight-maxH}})));
  const xs=layout.flatMap((b,j)=>[b.x,b.x+Math.cos(b.angle*Math.PI/180)*selection[j].frame.outerWidth]);
  const min=Math.min(...xs);
  parts.forEach(p=>p.bundle.x-=min);
  for(const join of joins)parts.push({post:{...join,footprint:join.footprint.map(([x,y])=>[x-min,y])}});
  return {parts,w:Math.max(...xs)-min,h:maxH}
 }
 $: if(cfg.available)stock=clone(cfg.available);
 $: if(cfg.company?.rates)rules.rates=clone(cfg.company.rates);
 $: iron=ironmongery(rows);
 let component="",scanTarget="";
 $: if(!unit?.componentGuids?.includes(component))component="";
 function jump(t){go(items.find(i=>i.key===t.key));scanTarget=t.code}
 let note="",detail="Linkerstijl";
 const safe=fn=>{try{return fn()}catch(e){return {error:String(e)}}};
 $: audit=frames.map((a,i)=>({k:a,hardware:iron.filter(p=>p.mark===a.mark),...control(a,cache[a.id],rows[i]?.production,cache["geom"+a.id],$allProfiles)}));
 $: projectIssues=projectWarnings(frames);
 $: refs=profileSources(k);
 async function pin(){
  check();const a=clone(k);a.studio??={};a.studio.profileRevisions=refs;
  await commit([a])
 }
 $: current=audit.find(a=>a.k.id===k.id);
 $: holds=[...projectIssues,...validateRelease(k,cache,current,cfg)];
 let reviewOf="";
 $: if(k.id!==reviewOf){reviewOf=k.id;verify=method=review=false;note=""}
 $: records=cfg.release?.[k.id]??[];
 $: ordered=positions(items,cfg.units,rules.prefix);
 $: groups=[...new Set(ordered.map(i=>i.face))];
 $: view=elevation(ordered.filter(i=>i.face===(facade||groups[0])),cache);
 $: chosen=frames.filter(a=>selected.includes(a.id));
 $: sheets=chosen.length?chosen:frames;
 $: times=safe(()=>schedule(plan,frames,cfg.machines,rules.lead));
 $: values=Array.isArray(times)?frames.map(a=>({k:a,...safe(()=>budget(a,cache[a.id],totals,times,rules))})):[];
 $: extras=safe(()=>coupling(frames,cfg.groups));
 $: needs=[...products(rows).values(),...(Array.isArray(extras)?extras:[])];
 $: cuts=safe(()=>optimise([...rows,...other],cfg.stock,cfg.kerf,cfg.remnants));
 $: rack=transport.result?.[rackIndex];
 $: rackParts=rack?.load.slice(0,loaded).flatMap((i,n)=>cache[i.id].map(p=>({...p,offset:p.offset+rack.load.slice(0,n).reduce((d,v)=>d+v.depth+cfg.rack.spacing,0),path:p.path.map(([x,y])=>[x,y+cfg.rack.height-i.height]),holes:holesOf(p).map(h=>h.map(([x,y])=>[x,y+cfg.rack.height-i.height]))})))??[];
 function go(i){scanTarget="";picked=i.id;key=i.key}
 function lookup(){
  const found=scan(frames,code);
  if(found.length!==1)throw Error("Geen uniek merk gevonden");
  const matches=items.filter(i=>i.id===found[0].id);
  const position=matches.find(i=>i.key===code.trim());
  if(!position&&matches.length>1)throw Error("Scan de positie-GUID bij herhaalde merken");
  go(position??matches[0]);code=""
 }
 async function sign(){
  if(holds.length||!note.trim()||!name.trim()||!verify||!method||!review)throw Error("Controles ontbreken");
  await save(c=>{((c.release??={})[k.id]??=[]).push({by:name.trim(),time:new Date().toISOString(),reviewKey:approvalKey(k,cache,cfg),hash:cache["hash"+k.id],mark:k.mark,qty:count(k),note})});
  verify=method=review=false;note=""
 }
 async function bulk(){
  check();
  if(!chosen.length||!(color||inside||sets[setIndex])||[color,inside].some(c=>c&&!/^RAL\d{4}$/.test(c)))throw Error("Kies merken en gebruik RAL9010 als schrijfwijze");
  const drafts=clone(chosen);
  for(const a of drafts){if(sets[setIndex])applySet(a,sets[setIndex],$allProfiles);if(color)a.frame.colorOutside=color;if(inside)a.frame.colorInside=inside}
  if(sets[setIndex]&&!confirm("Profielset met randdetails toepassen op "+drafts.length+" merken?"))return;
  if(!await commit(drafts))throw Error("Bewerking geweigerd");
 }
 async function merge(file){
  const p=JSON.parse(await file.text());
  if(!p.project||p.project===$project.id||!Array.isArray(p.rows)||other.some(r=>r.source===p.project))throw Error("Gebruik een andere OFS-zaaglijst");
  const extra=p.rows.map(r=>({...r,source:p.project}));
  optimise(extra,cfg.stock,cfg.kerf,[]);other=[...other,...extra]
 }
 async function register(){
  if(!name.trim()||!instruction.trim()||!Number.isFinite(time)||time<=0)throw Error("Vul naam, werk en minuten in");
  check();const a=clone(k);a.studio??={};(a.studio.floorLog??=[]).push({operator:name.trim(),time:new Date().toISOString(),unit:unit.key,minutes:time,phase:"Bewerkt",note:instruction});
  if(await commit([a])){time=0;instruction=""}
 }
 function print(details){const pages=drawingPages(sheets,cache,details);if(!pages.length)throw Error("Geen tekeningen");printBook(pages,rules.paper)}
 async function loadStandard(file){
  const input=JSON.parse(await file.text());
  if(input.schema!==1)throw Error("Geen OFS-bedrijfsbibliotheek");
  const b=standard(input.rules);
  if(b.rates.some(r=>!r.role||!Number.isFinite(r.price)||r.price<0))throw Error("Ongeldige tarieven");
  rules=clone(Object.fromEntries(Object.keys(defaults).map(key=>[key,b[key]])))
 }
 async function store(){
  const b=standard(rules);await save(c=>c.company=clone(b))
 }
 function hardware(){
  csv("beslagstaat",["Merk","Vak","Stuk","Omschrijving","Aantal","Artikel","Montage mm"],iron.map(p=>[p.mark,p.cellIndex+1,p.pieceId,p.description,p.quantity,rules.references[p.component]?.article??"Controleren",rules.references[p.component]?.location??"Controleren"]))
 }
 $: components=[...new Set(iron.map(p=>p.component))];
 async function exportSelection(){
  if(projectIssues.length||!chosen.length)throw Error("Controleer project en selectie");
  const ids=chosen.map(a=>a.id);
  if(profile==="onderdelen")await exportIfcPartsProject(ids);else await exportIfcProjectWithLod(Number(profile),ids)
 }
</script>
<nav>{#each tabs as t,i}<button class:active={mode===i} on:click={()=>mode=i}>{t}</button>{/each}
<select bind:value={role} on:change={workspace} aria-label="Werkruimte">{#each presets as p}<option>{p}</option>{/each}</select></nav>
{#if mode===0}
<div class="grid"><article><h3>Interne productievrijgave · {k.mark}</h3>
<p>Controleer onderstaande punten. Deze registratie stuurt geen machines aan.</p>
{#if cfg.sheetLinks?.[k.id]}
<p>{cfg.sheetLinks[k.id].file} · {cfg.sheetLinks[k.id].sources?"":"blad "+cfg.sheetLinks[k.id].page+" · "}{cfg.sheetLinks[k.id].source}</p>
{#each cfg.sheetLinks[k.id].sources??[] as r}
<p>Blad {r.page} · {r.mark} · {r.qty} st. {r.manual?"· handmatig":""} · {r.guids.join(", ")}</p>
{/each}
<button on:click={()=>{if(confirm("Bladkoppeling van "+k.mark+" verwijderen?"))run(()=>save(c=>{delete c.sheetLinks[k.id]}))}}>Blad ontkoppelen</button>
{/if}
{#if k.studio?.scanReview}
<button disabled={!name.trim()||!note.trim()} on:click={()=>run(()=>save(c=>(c.scanChecks??={})[k.id]={hash:cache["hash"+k.id],by:name.trim(),report:note.trim(),time:new Date().toISOString()}))}>Maten, vorm en draairichtingen tegen bron bevestigen</button>
{/if}
{#each holds as h}<p class="warn">{h}</p>{/each}
{#each current.glass as c}<p>{c.ok?"✓":"!"} {c.what}</p>{:else}<p>Geen automatische glascontrole voor deze combinatie. Controleer de profielpassing handmatig.</p>{/each}
{#each Object.values(refs) as source}<p>{source.name} · {source.detail} · {source.sha256.slice(0,12)}</p>{/each}
{#if Object.keys(refs).length}<button on:click={()=>run(pin)}>Bronrevisies vastleggen</button>{:else}<p>Geen gekoppelde leverancierstekening voor deze randprofielen.</p>{/if}
<label>Verantwoordelijke<input bind:value={name}/></label>
<label><input type="checkbox" bind:checked={verify}/> Profielrevisie, glasoplegging, afdichting en passing beoordeeld</label>
<label><input type="checkbox" bind:checked={method}/> Sparingen, verbindingen, beslag en machineproef beoordeeld</label>
<label><input type="checkbox" bind:checked={review}/> Werktekeningen en aantallen akkoord</label>
<input placeholder="Rapportnummer" bind:value={note}/>
<button disabled={holds.length>0||!verify||!review||!method||!name.trim()||!note.trim()} on:click={()=>run(sign)}>Interne vrijgave vastleggen</button>
{#each records as r}<p>{r.by} · {r.time} · {r.note} · {r.reviewKey===approvalKey(k,cache,cfg)&&!holds.length&&r.mark===k.mark?"actueel":"opnieuw beoordelen"}</p>{/each}
</article><article><h3>Voortgang per merk</h3>
{#each audit as a}
{@const history=cfg.release?.[a.k.id]?.at(-1)}
{@const pending=validateRelease(a.k,cache,a,cfg)}
<p><button on:click={()=>go(ordered.find(i=>i.id===a.k.id))}>{a.k.mark}</button>
{pending.length?pending.length+" open controles":history?.reviewKey===approvalKey(a.k,cache,cfg)&&history?.mark===a.k.mark&&!projectIssues.length?"Intern vrijgegeven":"Wacht op beoordeling"}
 · {cfg.quotes.some(q=>q.lines.some(l=>l.id===a.k.id&&l.design===cache["hash"+a.k.id]))?"aangeboden":"ontwerp"}</p>
{/each}
<button on:click={()=>csv("controle",["Merk","Bevinding"],audit.flatMap(a=>validateRelease(a.k,cache,a,cfg).map(h=>[a.k.mark,h])))}>Controlelijst</button>
<button on:click={()=>activeWorkspaceView.set("contours")}>Profielen en revisies</button></article></div>
{:else if mode===1||mode===7}
<article><h3>Merkselectie · {chosen.length} / {frames.length}</h3>
<button on:click={()=>selected=frames.map(a=>a.id)}>Alles selecteren</button><button on:click={()=>selected=[]}>Wissen</button>
{#each frames as a}<label><input type="checkbox" bind:group={selected} value={a.id}/>{a.mark}</label>{/each}
{#if mode===1}
<button on:click={()=>run(()=>download("projectdetails.html",book(frames,cache,$allProfiles),"text/html;charset=utf-8"))}>Projectdetailboek A4</button>
{#if extras.error}{extras.error}{:else if extras.length}<button on:click={()=>csv("koppelstukken",["Artikel","Aantal"],extras.map(p=>[p.article,p.qty]))}>Koppelstukken productielijst</button>{/if}
<p>Zonder selectie worden alle merken getekend.</p>
<button on:click={()=>run(()=>print(false))}>Werktekeningen {rules.paper}</button>
<button on:click={()=>run(()=>print(true))}>Unieke middensneden</button>
<label>Buiten<input bind:value={color} placeholder="RAL9010"/></label><label>Binnen<input bind:value={inside} placeholder="RAL9001"/></label>
<label>Profielset<select bind:value={setIndex}><option value={-1}>Ongewijzigd</option>{#each sets as set,n}<option value={n}>{set.name}</option>{/each}</select></label>
<button on:click={()=>run(bulk)}>Kleuren en profielen toepassen op selectie</button>
<h3>Koppelstudie · projectvolgorde</h3>
<button on:click={()=>turn=0}>Recht</button><button on:click={()=>turn=90}>Hoek 90°</button><button on:click={()=>turn=45}>Erker 45°</button>
<p>Eén exemplaar per geselecteerd merk. Per bewaarde samenstelling komen de koppelstukken op de voorraadlijst.</p>
<label>Hoek °<input type="number" bind:value={turn}/></label>
<label>Voeg mm<input type="number" bind:value={gap}/></label>
<label>Koppelbreedte mm<input type="number" bind:value={postWidth}/></label>
{#if connection.error}<p>{connection.error}</p>{/if}
{#if assembly&&chosen.length>1}
{#each connection.joins as j,i}<p>{j.label} {i+1} · {j.length} mm · {j.angle}°</p>{/each}
<button on:click={()=>download("koppelprofielen.json",JSON.stringify(connection,null,2),"application/json")}>Doorsneden en lengtes opslaan</button>
<MaterialScene frame={{...k.frame,outerWidth:assembly.w,outerHeight:assembly.h}} parts={assembly.parts} wood={true} angle={0} hinge="links"/>
<p>Lokale montageopstelling. Controleer hoekstijlen en verbindingen. IFC-posities blijven behouden.</p>
<button on:click={()=>run(()=>save(c=>(c.groups??=[]).push({turn,gap,postWidth,joins:connection.joins,ids:chosen.map(a=>a.id)})))}>Samenstelling bewaren</button>
<button on:click={()=>csv("koppelstudie",["Merk","X","Y","Hoek"],layout.map((b,j)=>[chosen[j].mark,b.x,b.y,b.angle]))}>Opstelling downloaden</button>
{:else}<p>Kies ten minste twee merken en een hoek van maximaal 135°.</p>{/if}
{#each cfg.groups??[] as group,index}<button on:click={()=>{selected=group.ids;turn=group.turn;gap=group.gap;postWidth=group.postWidth??67}}>{group.ids.length} merken · {group.turn}°</button><button on:click={()=>run(()=>save(c=>c.groups.splice(index,1)))}>Koppeling verwijderen</button>{/each}
{:else}
<label>IFC-profiel<select bind:value={profile}><option value="onderdelen">Onderdelen</option><option value="200">LOD 200</option><option value="300">LOD 300</option></select></label>
<button disabled={!isTauri} on:click={()=>run(exportSelection)}>IFC-selectie leveren</button>
<label>Opdrachtgever of ILS<input bind:value={customer}/></label>
<button disabled={!customer.trim()} on:click={()=>run(()=>save(c=>(c.deliveries??=[]).push({customer,profile,ids:chosen.map(a=>a.id)})))}>Leverprofiel bewaren</button>
{#each cfg.deliveries??[] as d}<button on:click={()=>{customer=d.customer;profile=d.profile;selected=d.ids}}>{d.customer} · {d.profile}</button>{/each}
<p>Legt selectie en detailniveau vast. Controleer de ILS in IDS-validatie.</p>
<h3>BCF 2.1 · positie {unit.key}</h3>
<select bind:value={component}><option value="">Hele positie</option>{#each unit.componentGuids??[] as guid}<option value={guid}>{guid}</option>{/each}</select><label>Onderdeel<input bind:value={detail}/></label><label>Afwijking<input bind:value={report}/></label>
<button disabled={!report.trim()} on:click={()=>run(()=>download("afwijking.bcfzip",issueArchive({...unit,key:component||unit.key},detail,report),"application/zip"))}>BCF met buitenaanzicht</button>
{/if}</article>
{#if mode===1&&view}<article><h3>Gevelprojectie vanaf buiten</h3>
<select bind:value={facade} aria-label="Gevel">{#each groups as g}<option value={g}>{g} · gevel / richting</option>{/each}</select>
<p>{mm(view.w)} × {mm(view.h)} mm · groepeert op gevel of oriëntatie. Controleer verspringingen.</p>
<svg viewBox={view.view} style="width:100%;height:360px;background:#fff">
{#each view.boxes as b}<g transform={"translate("+b.x+" "+b.y+")"}>
{#each b.parts as p}<path d={partPath(p,pathData)} stroke="#254561" stroke-width="8" fill={p.role==="Glazing"?"#aed5ed":"#cea375"} fill-rule="evenodd"/>{/each}
<text font-size="100" y="-45">{b.mark}</text><text font-size="72" y={b.height+100}>{b.width} × {b.height}</text>
</g>{/each}</svg>
<button on:click={()=>csv("positienummers",["Nummer","Merk","Positie"],ordered.map(i=>[i.code,i.mark,i.key]))}>Positienummers downloaden</button>
</article>{/if}
{:else if mode===2}
<article><h3>Bedrijfsbibliotheek</h3>
<label>Bedrijf<input bind:value={rules.company}/></label>
<label>Nummerprefix<input bind:value={rules.prefix}/></label>
<label>Blad<select bind:value={rules.paper}><option>A4</option><option>A3</option></select></label>
{#each [["labour","Arbeid €/uur"],["machine","Machine €/uur"],["waste","Materiaalverlies %"],["margin","Opslag %"],["lead","Levertijd in werkdagen"]] as f}
<label>{f[1]}<input type="number" min="0" bind:value={rules[f[0]]}/></label>{/each}
<p>Prijzen per onderdeelrol · CSV of eerste Excel-blad met vaste waarden</p>
<button on:click={()=>csv("prijzen",["Rol","Artikel","Leverancier","Eenheid","Prijs"],["FrameMember","Divider","Sash","DoorLeaf","Glazing","Panel","GlazingBar"].map(r=>[r,"INVULLEN","INVULLEN","st",""]))}>Voorbeeld downloaden</button>
<input aria-label="Prijslijst" type="file" accept=".csv,.xlsx" on:change={e=>{const f=e.currentTarget.files[0];if(f)run(async()=>rules.rates=await readPrices(f))}}/>
{#each rules.rates as r}<p>{r.role} · {r.article} · {r.supplier} · {money(r.price)} / {r.unit} <label>Korting % <input type="number" min="0" max="100" bind:value={r.discountPct}/></label></p>{/each}
<h3>Beslagartikelen per component</h3>
{#each components as comp}<p>{comp}
<input placeholder="Artikelnummer" value={rules.references[comp]?.article??""} on:input={e=>rules.references[comp]={...rules.references[comp],article:e.currentTarget.value}}/>
<input placeholder="Montage mm" value={rules.references[comp]?.location??""} on:input={e=>rules.references[comp]={...rules.references[comp],location:e.currentTarget.value}}/></p>{/each}
<button on:click={()=>run(store)}>Standaard bewaren in project</button>
<button on:click={()=>run(()=>download("bedrijf.json",JSON.stringify({schema:1,rules:standard(rules)}),"application/json"))}>Bibliotheek delen</button>
<label>Bibliotheek inlezen<input type="file" accept=".json" on:change={e=>{const f=e.currentTarget.files[0];if(f)run(()=>loadStandard(f))}}/></label></article>
{:else if mode===3}
<article><h3>Bedrijfscalculatie · {rules.company}</h3>
<p>Raming op basis van prijslijst, verlies en fase-uren. Nacalculatie telt geboekte uitgaven en geregistreerde uren op. Boek arbeid eenmaal.</p>
{#each values as a}<p>{a.k.mark} · {a.error??(a.cost==null?"Prijzen ontbreken voor "+a.missing.join(", "):money(a.cost)+" kostprijs · "+money(a.sale)+" verkoop")} · {a.hours} uur · nacalculatie {money(a.actual)}</p>{/each}
<label>Alternatief<input bind:value={option}/></label><label>Verschil per stuk €<input type="number" bind:value={alt}/></label>
<button disabled={!option||!Number.isFinite(alt)} on:click={()=>run(()=>save(c=>(c.alternatives??=[]).push({id:k.id,option,alt})))}>Alternatief bewaren</button>
{#each (cfg.alternatives??[]).filter(a=>a.id===k.id) as v}<p>{v.option} · verschil {money(v.alt*count(k))} voor {count(k)} stuks</p>{/each}
<h3>Faseplanning vanaf orderdag</h3>
{#if times.error}<p>{times.error}</p>{:else}
<button on:click={()=>csv("fasen",["Merk","Fase","Machine","Vanaf","Tot"],times.map(r=>[r.mark,r.phase,r.machine,r.start,r.end]))}>Planning downloaden</button>
{#each times.filter(r=>r.id===k.id) as r}<p>{r.phase} · {r.machine} · dag {r.start} – {r.end}</p>{/each}{/if}</article>
{:else if mode===4}
<article><h3>Voorraadtelling en tekorten</h3><input placeholder="Filter artikel" bind:value={filter}/>
{#each needs.filter(p=>p.key.toLowerCase().includes(filter.toLowerCase())) as a}
<p>{a.type} · {a.article} · nodig {a.qty}<label>Voorraad<input type="number" min="0" bind:value={stock[a.key]}/></label> tekort {Math.max(0,a.qty-(stock[a.key]||0))}</p>
{/each}
<label>Geteld door<input bind:value={name}/></label>
<button on:click={()=>run(()=>save(c=>{
 for(const a of needs){
  const n=stock[a.key]??0,delta=n-(c.available?.[a.key]??0);
  if(delta)ledger(c,a.key,delta,name,"Telling")
 }
}))}>Voorraad bewaren</button>
<button on:click={()=>csv("tekorten",["Groep","Artikel","Nodig","Voorraad","Tekort"],needs.map(a=>[a.type,a.article,a.qty,stock[a.key]??0,Math.max(0,a.qty-(stock[a.key]||0))]))}>Tekortenlijst</button>
<h3>Projecten samen zagen</h3>
<button on:click={()=>download("zaagvraag.json",JSON.stringify({project:$project.id,rows:rows.map(({k,production})=>({k:{mark:k.mark,studio:{ifcInstances:Array(count(k)).fill({})}},production:{cutList:production.cutList}}))}),"application/json")}>Zaagvraag exporteren</button>
<label>Ander project<input type="file" accept=".json" on:change={e=>{const f=e.currentTarget.files[0];if(f)run(()=>merge(f))}}/></label>
<button on:click={()=>other=[]}>Andere projecten wissen</button>
{#if cuts.error}<p>{cuts.error}</p>{:else}
<p>{other.length} externe merken · {cuts.bars.length} staven · {cuts.hold.length} buiten voorstel</p>
<button on:click={()=>csv("gecombineerd",["Artikel","Lengte","Stukken","Rest"],cuts.bars.map(b=>[b.article,b.length,b.cuts.map(p=>p.code+" "+p.length).join(" / "),mm(b.remaining)]))}>Gezamenlijk zaagvoorstel</button>{/if}</article>
{:else if mode===5}
<article class="floor"><h3>Werkvloer · {k.mark} · {unit.key}</h3>
<input placeholder="Scan merk of positie-GUID" bind:value={code} on:keydown={e=>{if(e.key==="Enter")run(lookup)}}/><button on:click={()=>run(lookup)}>Opzoeken</button>
<label>Medewerker<input bind:value={name}/></label><label>Werk<input bind:value={instruction}/></label>
<label>Minuten<input type="number" bind:value={time}/></label><button on:click={()=>run(register)}>Uren boeken</button>
<button on:click={hardware}>Beslagstaat</button>
<button on:click={()=>run(()=>printBook(drawingPages([k],cache),rules.paper))}>Werkblad</button>
<label>Onderdelen uit elkaar<input type="range" min="0" max="1" step=".01" bind:value={explode}/></label>
<MaterialScene frame={k.frame} parts={cache[k.id]} angle={0} hinge="links" wood={true} {explode}/>
{#each cache[k.id] as p,i}<span>{i+1} · {p.role} </span>{/each}
{#if rack}
<h3>Laadvolgorde</h3><select bind:value={rackIndex}>{#each transport.result as r,i}<option value={i}>Bok {r.nr}</option>{/each}</select>
<label>Geladen<input type="range" min="1" max={rack.load.length} bind:value={loaded}/></label>
<p>{rack.load.slice(0,loaded).map(i=>i.mark).join(" → ")}</p>
<MaterialScene frame={{...k.frame,outerWidth:cfg.rack.width,outerHeight:cfg.rack.height}} parts={rackParts} angle={0} hinge="links" wood={true}/>
{:else}<p>Vul de werkelijke massa in bij Montage voor een 3D-laadvolgorde.</p>{/if}</article>
{:else if mode===11}
{#key k.id}<Workbench {frames} {k} {unit} {items} {cfg} {cache} {rows} {totals} {values} {times} {audit} {save} {run} {check} {money} {csv} {download} {go} navigate={i=>mode=i}/>{/key}
{:else if mode===9}
{#key k.id}<OrderEngineering {k} production={rows.find(r=>r.k.id===k.id)?.production} g={cache["geom"+k.id]} {run} {save} {cfg} {download} {check}/>{/key}
{:else if mode===10}
{#key unit.key}<OrderFlow {k} {frames} {unit} {items} {rows} {totals} {cfg} {cache} {save} {run} {money} {values} {csv} {download} {audit} {needs} {scanTarget} {jump}/>{/key}
{:else if mode===8}
<article><h3>Lokale herstelkopieën</h3>
<p>Bij wijzigingen in een lokaal project blijven de laatste vijf kopieën in dit gebruikersprofiel beschikbaar. Download de gewenste kopie en open het OFS-bestand. {$recoveryMessage}</p>
<button on:click={()=>run(listCopies)}>Kopieën ophalen</button>
{#each backups as b}<p>{new Date(b.key).toLocaleString("nl-NL")} · {b.name} · {b.frames} merken
<button on:click={()=>download("herstel-"+b.key+".ifcx",snapshotLayer(b.json),"application/json")}>Herstelbestand</button>
<button on:click={()=>run(async()=>{await removeCopy(b.key);await listCopies()})}>Kopie verwijderen</button></p>{/each}
<h3>Bewerkingen van de actieve editorselectie</h3>
<button disabled={!$canUndo} on:click={()=>run(undo)}>Stap terug</button>
<button disabled={!$canRedo} on:click={()=>run(redo)}>Stap vooruit</button>
{#each $visuals as v}<span><svg width="66" height="66" viewBox={"0 0 "+v.k.frame.outerWidth+" "+v.k.frame.outerHeight}><rect width="100%" height="100%" fill="#86b2cd" stroke="#986637" stroke-width={v.k.frame.frameWidth*2}/></svg>{v.side} · {v.k.mark} · {v.k.frame.outerWidth} × {v.k.frame.outerHeight}</span>{/each}
</article>
{:else}
{#key k.id}<TraceSheet {cache} {unit} {csv} {k} {run} {check} {frames} {save} {cfg}/>{/key}
{/if}
<style>
nav,.grid{display:flex;flex-wrap:wrap;gap:6px;margin-bottom:12px}
article{flex:1 1 400px;background:var(--bg-surface);padding:16px;min-width:0;overflow-wrap:anywhere;border:1px solid var(--border-color);border-radius:8px;margin-bottom:12px}
label,span{display:inline-flex;align-items:center;margin:5px;gap:6px;max-width:100%}
button,select,input{font:inherit;background:var(--bg-surface);color:var(--text-primary);padding:8px;border:1px solid var(--border-color);border-radius:5px;margin:3px;max-width:100%}
button{cursor:pointer}button:disabled{opacity:.55}button:hover,.active{border-color:var(--amber)}.active,.warn{color:var(--amber)}
.floor{font-size:16px}.floor button{min-height:44px}
</style>
