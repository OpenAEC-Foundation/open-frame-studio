<script>
 import {partPath} from "../../lib/partPaths.js";
 import {allProfiles} from "../../stores/profiles.js";
 import {project} from "../../stores/project.js";
 import {commit,clone} from "../../lib/editFrames.js";
 import {resize,mirror,openingDraft,anchors,nest,volume} from "../../lib/designRun.js";
 import {study,panels,crewSchedule,book} from "../../lib/workStudy.js";
 import {invoke} from "../../lib/tauri.js";
 import {count,contourIssues} from "../../lib/contourDesk.js";
 import {validateRelease,pathData} from "../../lib/orderControl.js";
 import {racks,assemblyOrder} from "../../lib/projectOps.js";
 import {historicalForms,curveForms,historicalContour} from "../../lib/historicalContours.js";
 import {planWork} from "../../lib/orderEngineering.js";
 import {toolCheck} from "../../lib/orderFlow.js";
 import MaterialScene from "./MaterialScene.svelte";
 export let frames,k,unit,items,cfg,cache,rows,totals,values,times,audit,save,run,check,money,csv,download,go,navigate;
 const safe=fn=>{try{return fn()}catch(e){return {error:e.message}}};
 const f=k.frame,w=f.outerWidth,h=f.outerHeight;
 let page=0,width=w,height=h,method="ratio",shape="basket",revision="",field="",value="",curve=clone(k.studio?.studyCurve??[]),stage=3,angle=0,spread=0;
 let pw=2440,ph=1220,saw=cfg.kerf,external=[],phase="",crew=clone(cfg.crew??{}),factor=cfg.woodFactor??null,source=cfg.woodSource??"";
 let edge={build:f.aansluiting?.wall?.build==="renovatie"?"Renovatie":f.aansluiting?.wall?.innerLeaf==="hout"?"HSB":f.aansluiting?.wall?.innerLeaf==="beton"?"Prefab":"Metselwerk",material:"Multiplex",sill:"Waterslag",depth:150,over:30,edge:150,pitch:500,block:80,offset:80,seal:5,dia:10,reach:30,...k.studio?.assemblyStudy};
 let limit={article:"",use:"fixed_glass",width:0,height:0,kg:0},station="";
 const tabs=["Route","Maten en revisies","Montagestudie","Materiaal","Capaciteit"];
 const route=[["Onderlegger",6],["Techniek",9],["Bedrijfsregels",2],["Kosten",3],["Tekeningen",1],["Vrijgave",0],["Werkbonnen",10],["Levering",7]];
 $: auditRows=audit.map(a=>({k:a.k,errors:validateRelease(a.k,cache,a,cfg)}));
 $: proposal=safe(()=>openingDraft(k,items,cfg));
 $: prod=rows.find(r=>r.k.id===k.id)?.production;
 $: work=planWork(k,prod,cache["geom"+k.id]);
 $: old=cfg.revisions?.[0]?.lines??[];
 $: previous=old.find(r=>r.id===k.id);
 $: view=study(k,cache[k.id],stage,edge.dia,edge.reach,edge.seal,edge.offset,edge.block,curve,{edge,fastening},cache["geom"+k.id],work);
 $: fastening=safe(()=>[w,h].map(l=>anchors(l,edge.edge,edge.pitch)));
 $: boards=safe(()=>nest(panels(rows),pw,ph,saw));
 $: timber=volume(rows.filter(({k})=>k.frame.material?.wood).flatMap(({k,production:p})=>p.cutList.map(v=>({...v,quantity:v.quantity*count(k)}))));
 $: jobs=Array.isArray(times)?crewSchedule(times,crew):[];
 $: freight=assemblyOrder(items,cfg.units).map(i=>({project:$project.id,mark:i.mark,key:i.key,width:i.width,height:i.height,depth:i.depth,mass:i.mass,phase:cfg.deliveryPhases?.[i.key]??""}));
 $: shipment=safe(()=>racks([...freight,...external].filter(r=>!phase||r.phase===phase),cfg.rack));
 function exportJson(name,obj){download(name+".json",JSON.stringify(obj,null,2),"application/json")}
 function saveVersion(){
  if(!revision.trim())throw Error("Vul revisienaam in");
  return save(c=>((c.versions??={})[k.id]??=[]).unshift({title:revision,time:new Date().toISOString(),data:clone(k)}))
 }
 async function apply(a){
  check();
  if(!a||a.id!==k.id||a.mark!==k.mark||JSON.stringify(a.studio?.ifcInstances?.map(i=>i.guid))!==JSON.stringify(k.studio?.ifcInstances?.map(i=>i.guid)))throw Error("Merk of posities gewijzigd");
  if(!confirm(k.mark+" · "+a.frame.outerWidth+" × "+a.frame.outerHeight+" mm toepassen op "+count(k)+" positie(s)? Controleer daarna de passing en vrijgave."))return;
  const data=JSON.stringify(a);
  const parts=JSON.parse(await invoke("preview_parts",{data}));
  check();
  const issues=contourIssues(a,parts);
  if(!parts.length||issues.length)throw Error(issues[0]??"Geen bruikbare geometrie");
  if(!await commit([a]))throw Error("Wijziging geweigerd")
 }
 function restore(data){
  if(JSON.stringify(data.studio?.ifcInstances?.map(i=>i.guid))!==JSON.stringify(k.studio?.ifcInstances?.map(i=>i.guid)))throw Error("De gekoppelde posities zijn gewijzigd");
  const a=clone(data);
  a.studio??={};
  for(const name of ["floorLog","ifcInstances","ifcSource","ifcLevel"])a.studio[name]=k.studio?.[name];
  a.placement=k.placement;
  a.studio.restoredAt=new Date().toISOString();
  return apply(a)
 }
 function form(){
  if(k.layout)throw Error("Controleer vrije indeling eerst");
  const a=clone(k);
  if(k.cells.some(c=>c.hardware?.length||c.hardwareSet&&!c.hardwareSet.autoSelected)||Object.keys(k.studio?.lockTemplates??{}).length)throw Error("Controleer handmatig beslag en mallen eerst");
  (a.studio??={}).resolveHardware=true;
  a.frame.shape={shapeType:"polygon",polygonPoints:historicalContour(shape,f)};
  return apply(a)
 }
 function label(remove=false){
  if(!/^[a-zA-Z][a-zA-Z0-9_ ]{0,79}$/.test(field)||value.length>255)throw Error("Veldnaam met letters, cijfers of spaties en maximaal 255 tekens per waarde");
  const a=clone(k),map=((a.studio??={}).ifcLabels??={});
  if(remove)delete map[field];else map[field]=value;
  if(Object.keys(map).length>64)throw Error("Maximaal 64 velden");
  return apply(a)
 }
 function point(e){
  const pt=new DOMPoint(e.clientX,e.clientY).matrixTransform(e.currentTarget.getScreenCTM().inverse());
  if(pt.x<0||pt.y<0||pt.x>w||pt.y>h)return;
  curve=[...(curve.length===3?[]:curve),[Math.round(pt.x),Math.round(pt.y)]]
 }
 function detail(){
  if(fastening.error||view.issues.length||![edge.depth,edge.over,edge.block,edge.seal,edge.reach,edge.dia].every(x=>Number.isFinite(x)&&x>0))throw Error("Controleer detailmaten");
  const a=clone(k);
  (a.studio??={}).studyCurve=curve;a.studio.assemblyStudy=clone(edge);
  Object.assign(a.frame.aansluiting.wall,{innerLeaf:{"Metselwerk":"steen","HSB":"hout","Prefab":"beton","Renovatie":"bestaand"}[edge.build],build:edge.build==="Renovatie"?"renovatie":"nieuwbouw"});
  return apply(a)
 }
 function limits(l){
  if(!l.article?.trim()||![l.width,l.height,l.kg].every(v=>Number.isFinite(v)&&v>0)||typeof l.use!=="string")throw Error("Vul artikel, toepassing en positieve leveranciersgrenzen in")
 }
 async function library(file){
  if(!file||file.size>2e6)throw Error("Kies een bibliotheek tot 2 MB");
  const b=JSON.parse(await file.text());
  if(b.schema!=="OFS-werkplaats-1"||!Array.isArray(b.tools)||!Array.isArray(b.systems))throw Error("Ongeldige bibliotheek");
  b.tools.forEach(toolCheck);b.systems.forEach(limits);
  if(confirm("Lokale gereedschappen en profielgrenzen in dit project vervangen?"))await save(c=>{c.tools=b.tools;c.systems=b.systems})
 }
 async function combine(file){
  if(!file||file.size>5e6)throw Error("Kies een vrachtlijst tot 5 MB");
  const a=JSON.parse(await file.text());
  if(!Array.isArray(a)||a.some(i=>!i.project||i.project===$project.id||!i.key||typeof i.mark!=="string"||![i.width,i.height,i.depth,i.mass].every(v=>Number.isFinite(v)&&v>0))||new Set(a.map(i=>i.project+"/"+i.key)).size!==a.length)throw Error("Controleer project, posities, maten en massa");
  external=a
 }
 function suggest(v){
  const c=k.cells[v.cellIndex],panes=c?.glazing?.panes;
  if(!panes?.length)return "Geen glasopbouw";
  const kg=panes.reduce((s,p)=>s+p.thicknessMm,0)*v.widthMm*v.heightMm*2.5e-6;
  return kg.toFixed(1)+" kg glas · "+((cfg.systems??[]).filter(l=>l.use===c.panelType&&l.width>=v.widthMm&&l.height>=v.heightMm&&l.kg>=kg).map(l=>l.article).join(", ")||"geen passende referentie")
 }
</script>
<nav>{#each tabs as name,i}<button class:active={page===i} on:click={()=>page=i}>{name}</button>{/each}</nav>
{#if page===0}
<h3>Van startstukken tot levering</h3>
{#each route as step,i}<button on:click={()=>navigate(step[1])}>{i+1} · {step[0]}</button>{/each}
<p>Open punten per merk · kies een kaart om de positie te bekijken. Oranje geeft een blokkade aan.</p>
<div class="cards">{#each auditRows as a}
<button class:warn={a.errors.length>0} on:click={()=>go(items.find(i=>i.id===a.k.id))}>
<svg viewBox={"0 0 "+a.k.frame.outerWidth+" "+a.k.frame.outerHeight}>{#each cache[a.k.id] as p}<path d={partPath(p,pathData)} fill-rule="evenodd" fill={p.role==="Glazing"?"#6098ac":"#c9935d"}/>{/each}</svg>
<b>{a.k.mark} · {count(a.k)}× · {a.errors.length} punten</b><br/>{a.errors[0]??"Controleer vrijgave"}
</button>{/each}</div>
<h3>{k.mark}</h3>
{#each auditRows.find(a=>a.k.id===k.id)?.errors??[] as error}<p>• {error}</p>{/each}
<button on:click={()=>run(()=>download("projectdetails.html",book(frames,cache,$allProfiles),"text/html;charset=utf-8"))}>Projectdetailboek A4</button>
{:else if page===1}
<h3>{k.mark} · gekoppelde maatketens</h3>
<label>Breedte<input type="number" bind:value={width}/></label>
<label>Hoogte<input type="number" bind:value={height}/></label>
<select bind:value={method}><option value="ratio">Verhoudingen behouden</option><option value="edges">Buitenste vakken symmetrisch</option><option value="equal">Vakken gelijk maken</option></select>
<button on:click={()=>run(()=>apply(resize(k,width,height,method)))}>Maten doorvoeren</button>
<button on:click={()=>run(()=>apply(mirror(k)))}>Raster spiegelen</button>
<p>IFC · voeg {cfg.threshold} mm · {proposal.error??(proposal.frame.outerWidth+" × "+proposal.frame.outerHeight+" mm")}</p>
<button disabled={!!proposal.error} on:click={()=>run(()=>apply(proposal))}>Aan sparingen aanpassen</button>
<h3>Historische buitenvorm</h3>
<select bind:value={shape}>{#each [...historicalForms,...curveForms] as opt}<option value={opt[0]}>{opt[1]}</option>{/each}</select>
<svg class="small" viewBox={"0 0 "+w+" "+h}><path fill="#6197ae" d={pathData(historicalContour(shape,f))}/></svg>
<button on:click={()=>run(form)}>Contour toepassen</button>
<h3>Merkversies en revisieverschillen</h3>
<input placeholder="Versienaam" bind:value={revision}/><button on:click={()=>run(saveVersion)}>Merkversie bewaren</button>
{#each cfg.versions?.[k.id]??[] as v}<button on:click={()=>run(()=>restore(v.data))}>Herstel {v.title} · {v.time.slice(0,16)}</button>{/each}
{#if previous}
<p>Oranje · {cfg.revisions[0].title} / blauw · actueel, in dezelfde schaal</p>
<svg class="drawing" viewBox={"0 0 "+Math.max(previous.width,w)+" "+Math.max(previous.height,h)}>
{#each [previous.parts??[],cache[k.id]] as set,i}{#each set as p}<path d={partPath(p,pathData)} fill="none" stroke={i?"#00adc9":"#ef9512"} stroke-width="2" vector-effect="non-scaling-stroke"/>{/each}{/each}
</svg>{/if}
<button disabled={!old.length} on:click={()=>csv("revisiestaat",["Merk","Aantal","Breedte","Hoogte","Status"],[...totals.map(r=>{const a=old.find(o=>o.id===r.id);return [r.mark,r.qty,r.width,r.height,!a?"Nieuw":a.design!==cache["hash"+r.id]||a.qty!==r.qty||a.mark!==r.mark?"Gewijzigd":"Gelijk"]}),...old.filter(a=>!totals.some(t=>t.id===a.id)).map(a=>[a.mark,a.qty,a.width,a.height,"Vervallen"])])}>Revisiestaat CSV</button>
<h3>IFC · OFS_Order</h3>
{#each Object.entries(k.studio?.ifcLabels??{}) as pair}<button on:click={()=>{field=pair[0];value=pair[1]}}>{pair[0]} · {pair[1]}</button>{/each}
<input placeholder="Veldnaam" bind:value={field}/><input placeholder="Waarde" bind:value={value}/>
<button on:click={()=>run(()=>label())}>IFC-veld bewaren</button><button on:click={()=>run(()=>label(true))}>Veld verwijderen</button>
{:else if page===2}
<h3>{k.mark} · montagestudie</h3>
<p>Studie met schematische verbindingen, kruk, glasblokken en dichtingen. Controleer leveranciersmaten en oplegging. Stap 4 toont een stelrand van 18 mm en indicatieve ankers. Rood en blauw zijn de freesvolumes van gekoppelde mallen op de hartlijn. Geen machine-instructie.</p>
<label>Stap<select aria-label="Stap" bind:value={stage}><option value={1}>1 · Kozijn</option><option value={2}>2 · Vleugel</option><option value={3}>3 · Beglazing</option><option value={4}>4 · Wandaansluiting</option></select></label>
<label>Openingshoek<input type="range" min="0" max="90" bind:value={angle}/></label>
<label>Uit elkaar<input type="range" min="0" max="1" step=".02" bind:value={spread}/></label>
{@const leaf=k.cells.findIndex(c=>c.openingDirection)}
<MaterialScene frame={f} parts={view.out} wood={true} {angle} explode={spread} inward={k.cells[leaf]?.openingDirection==="inward"} hinge={k.studio?.cells?.[leaf]?.hinge==="right"?"rechts":"links"}/>
{#each view.issues as msg}<p>{msg}</p>{/each}
{#each [["dia","Deuvel Ø"],["reach","Insteek"],["seal","Dichting"],["block","Glasblok"],["offset","Rand glasblok"]] as opt}<label>{opt[1]}<input type="number" bind:value={edge[opt[0]]}/></label>{/each}
<h3>Gebogen stijl · studie in mm</h3>
<p>Klik beginpunt, stuurpunt en eindpunt. De lijn verdeelt het glas nog niet.</p>
<!-- svelte-ignore a11y_no_static_element_interactions a11y_click_events_have_key_events -->
<svg class="drawing" viewBox={"0 0 "+w+" "+h} on:click={point}>
{#each cache[k.id] as p}<path d={pathData(p.path)} fill="none" stroke="#7195a4" stroke-width="4"/>{/each}
{#each curve as p}<circle cx={p[0]} cy={p[1]} r="16" fill="#ed9211"/>{/each}
{#if curve.length===3}<path d={"M"+curve[0]+"Q"+curve[1]+" "+curve[2]} fill="none" stroke="#ed9211" stroke-width={f.frameWidth}/>{/if}
</svg>
<button on:click={()=>curve=[]}>Boog wissen</button>
<h3>Wandaansluiting en stelkozijn</h3>
<select aria-label="Wandtype" bind:value={edge.build}><option>Metselwerk</option><option>HSB</option><option>Prefab</option><option>Renovatie</option></select>
<select bind:value={edge.material}><option>Multiplex</option><option>Hardhout</option><option>Kunststof</option></select>
<select bind:value={edge.sill}><option>Waterslag</option><option>Lekdorpel</option><option>Raamdorpelsteen</option></select>
{#each [["depth","Diepte"],["over","Overstek"],["edge","Eerste anker"],["pitch","Maximaal h.o.h."]] as opt}<label>{opt[1]}<input type="number" bind:value={edge[opt[0]]}/></label>{/each}
{#if fastening.error}{fastening.error}{:else}
<p>Voorstel per dorpel en stijl · controleer ondergrond en belasting</p>
{#each fastening as line,j}<p>{j?"Stijl":"Dorpel"} · {line.map(Math.round).join(" / ")} mm</p>{/each}
<button on:click={()=>csv("montage",["Merk","Onderdeel","Materiaal","Lengte","Diepte inclusief overstek","Ankerharten"],[...["Boven","Onder","Links","Rechts"].map((s,i)=>[k.mark,s,edge.material,i<2?w:h,"",fastening[i<2?0:1].join(" / ")]),[k.mark,edge.sill,"",w,edge.depth+edge.over,""]])}>Montagelijst</button>{/if}
<button on:click={()=>run(detail)}>Studie en wandtype toepassen</button>
{#each work as job}<p>Vak {job.vak} · {job.steps.join(" → ")} · {job.hardware.join(", ")}</p>
{#if job.lock?.operations}{#each job.lock.operations as op}<p>{op.part} {op.side} · {op.from} – {op.to} · {op.width} × {op.depth} mm</p>{/each}{/if}{/each}
{:else if page===3}
<h3>Leveranciersgrenzen per glasmaat en toepassing</h3>
<p>Glasmassa indicatief met 2,5 kg/m² per mm. Controleer vleugelmassa, windbelasting en beslag apart.</p>
<input placeholder="Profielartikel" bind:value={limit.article}/><select bind:value={limit.use}>{#each [...new Set(frames.flatMap(a=>a.cells.map(c=>c.panelType)))] as kind}<option>{kind}</option>{/each}</select>
{#each [["width","Max. breedte"],["height","Max. hoogte"],["kg","Max. kg"]] as p}<label>{p[1]}<input type="number" bind:value={limit[p[0]]}/></label>{/each}
<button on:click={()=>run(()=>{limits(limit);return save(c=>(c.systems??=[]).push({...limit}))})}>Profielgrens bewaren</button>
{#each cfg.systems??[] as s,i}<button on:click={()=>run(()=>save(c=>c.systems.splice(i,1)))}>{s.article} · {s.use} · {s.width} × {s.height} · {s.kg} kg ×</button>{/each}
{#each prod.glassList as v}<p>Vak {v.cellIndex+1} · {v.widthMm} × {v.heightMm} · {suggest(v)}</p>{/each}
<button on:click={()=>exportJson("werkplaats",{schema:"OFS-werkplaats-1",tools:cfg.tools??[],systems:cfg.systems??[]})}>Profielen en tools delen</button><input type="file" accept=".json" on:change={e=>run(()=>library(e.currentTarget.files[0]))}/>
<h3>Houten zaagstukken · project</h3>
<p>Bruto {timber.gross.toFixed(3)} m³ · netto {timber.net.toFixed(3)} m³ · verschil {(timber.gross-timber.net).toFixed(3)} m³ · {timber.unknown} onbepaalde regels. Rechthoekig profiel vóór frezen.</p>
<label>kg CO₂e per m³<input type="number" bind:value={factor}/></label><input placeholder="EPD en fase" bind:value={source}/>
<button disabled={!source.trim()||!Number.isFinite(factor)} on:click={()=>run(()=>save(c=>{c.woodFactor=factor;c.woodSource=source}))}>Factor bewaren</button>
<button disabled={!source.trim()||!Number.isFinite(factor)||!!timber.unknown||!timber.gross} on:click={()=>exportJson("houtpaspoort",{project:$project.id,source,factor,timber,kgCO2e:factor*timber.gross})}>Houtpaspoort · {Number.isFinite(factor)?(factor*timber.gross).toFixed(1):"—"} kg CO₂e</button>
<h3>Plaatverdeling · per paneeltype, zonder rotatie</h3>
<label>Breedte<input type="number" bind:value={pw}/></label><label>Hoogte<input type="number" bind:value={ph}/></label><label>Zaagsnede<input type="number" bind:value={saw}/></label>
{#if boards.error}{boards.error}{:else if !boards.length}Geen panelen{:else}
<button on:click={()=>exportJson("plaatverdeling",{pw,ph,saw,boards})}>Plaatplan downloaden</button>
{#each boards as sheet,i}<p>{sheet.type} · plaat {i+1} · {Math.round(sheet.area*100/pw/ph)}% benut</p>
<svg class="drawing" viewBox={"0 0 "+pw+" "+ph}><rect width={pw} height={ph} fill="#bcb8ae"/>{#each sheet.parts as p}<rect x={p.x} y={p.y} width={p.w} height={p.h} fill="#317589" stroke="#fff"><title>{p.name} · {p.w} × {p.h}</title></rect>{/each}</svg>{/each}{/if}
{:else}
<h3>Risico en marge per merk</h3>
{#each values as v}
{@const margin=v.sale>0&&Number.isFinite(v.actual)?(v.sale-v.actual)*100/v.sale:null}
<p>{v.k.mark} · {margin==null?"Geen volledige prijs":money(v.sale)+" · "+margin.toFixed(1)+"% t.o.v. werkelijk"} <meter min="-50" max="100" low="0" high="15" optimum="30" value={margin??0}></meter> · {auditRows.find(a=>a.k.id===v.k.id)?.errors.length} open punten</p>
{/each}
<h3>Machine en medewerker · relatieve werkdagen</h3>
{#each [...new Set(jobs.map(j=>j.machine))] as machine}<label>{machine}<input placeholder="Medewerker" bind:value={crew[machine]}/></label>{/each}
<button on:click={()=>run(()=>save(c=>c.crew=clone(crew)))}>Bezetting opslaan</button>
<select bind:value={station}><option value="">Alle stations</option>{#each [...new Set(jobs.map(j=>j.machine))] as machine}<option>{machine}</option>{/each}</select>
{#each jobs.filter(j=>!station||j.machine===station) as j}<p>{j.start.toFixed(2)} – {j.end.toFixed(2)} · {j.mark} · {j.phase} · {j.machine} · {j.who||"onbezet"}</p>{/each}
{#if times.error}{times.error}{/if}
<h3>Gecombineerde vracht</h3>
<input placeholder="Leverfase of alle" bind:value={phase}/><button on:click={()=>run(()=>save(c=>(c.deliveryPhases??={})[unit.key]=phase))}>Fase voor {unit.key} bewaren</button>
<button on:click={()=>exportJson("vracht",freight)}>Eigen vracht delen</button><input type="file" accept=".json" on:change={e=>run(()=>combine(e.currentTarget.files[0]))}/>
{#if shipment.error}{shipment.error}{:else}
<p>{shipment.hold.length} posities controleren · {external.length} externe posities</p>
{#each shipment.result as rack}<p>Bok {rack.nr} · {rack.mass.toFixed(1)} kg · {rack.load.map(r=>r.mark+" ("+r.phase+")").join(", ")}</p>{/each}
<button on:click={()=>exportJson("bokplan",shipment)}>Bokplan downloaden</button>{/if}
{/if}
<style>
nav,.cards{display:flex;flex-wrap:wrap;gap:6px;margin:12px 0}
input,select,button{padding:7px;margin:4px;background:var(--bg-surface);color:inherit;border:1px solid var(--border-color);border-radius:5px;max-width:100%}
button{cursor:pointer}button:disabled{opacity:.5}button:hover,.active,.warn{border-color:#e8a128}.active{background:#ffad201f}
input[type=number]{width:85px}label{display:inline-block}p{overflow-wrap:anywhere}
.cards button{width:178px;overflow-wrap:anywhere;text-align:left}.cards svg,.small{width:100%;height:100px;display:block;margin:6px auto}
.drawing{width:100%;height:260px;display:block;background:#222d35;cursor:crosshair;margin:10px 0}
</style>
