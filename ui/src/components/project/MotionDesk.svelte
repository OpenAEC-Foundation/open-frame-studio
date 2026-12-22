<script>
 import {onDestroy} from "svelte";
 import {motionJobs,attachResults,reviewRows,applyMotion,sourceDigest} from "../../lib/motionReview.js";
 import {leafPairs,STEP} from "../../lib/leafPairs.js";
 import {commit} from "../../lib/editFrames.js";
 import {issueArchive} from "../../lib/issueArchive.js";
 import {count,contourIssues} from "../../lib/contourDesk.js";
 import {invoke} from "../../lib/tauri.js";
 export let frames,items,cache,cfg,run,save,check,download,csv,show;
 let worker,abort,filter="all",query="",dead=false;
 onDestroy(()=>{dead=true;abort?.();worker?.terminate()});
 $: jobs=motionJobs(items,frames,cache);
 $: report=cfg.motionReport;
 $: rows=reviewRows(jobs,report,cfg.modelDigest);
 $: visible=rows.filter(r=>(filter==="all"||filter==="hit"&&(r.hits.length||r.other.length)||filter==="unknown"&&r.unknown||filter==="issue"&&r.issue)&&[r.mark,r.key].join(" ").toLowerCase().includes(query.trim().toLowerCase()));
 const side=inward=>inward?"Binnen":"Buiten";
 const hand=r=>r.spec?.tilt?"Kiep":r.spec?.right?"Rechts":"Links";
 const hits=(r,inward)=>inward===r.spec.inward?r.hits:r.other;
 let pairs=null,pairsOf=null;
 $: if(jobs!==pairsOf)pairs=null;
 const name=r=>r.mark+" · vak "+(r.cell+1)+" · "+hand(r).toLowerCase();
 async function testPairs(){
  pairs=leafPairs(jobs);pairsOf=jobs
 }
 const deg=v=>v===null?"vrij":Math.round(v)+"°";
 function exportPairs(){
  csv("draaiproef-samen",["Vleugel 1","Positie 1","Richting 1","Vleugel 2","Positie 2","Richting 2","Eerste contact 1","Eerste contact 2","Beide open","2 raakt bij, met 1 open","1 raakt bij, met 2 open"],
   pairs.found.map(p=>[name(p.a),p.a.key,side(p.inward[0]),name(p.b),p.b.key,side(p.inward[1]),...p.first,p.both?"Raakt":"Vrij",p.whenAOpen??"",p.whenBOpen??""]))
 }
 async function test(file){
  if(!file)return;
  const snapshot=jobs,specs=snapshot.filter(j=>j.spec).map(j=>j.spec);
  if(!specs.length||specs.length>500)throw Error("Kies een project met 1 tot 500 proefstanden");
  const bytes=new Uint8Array(await file.arrayBuffer());
  const digest=await sourceDigest(bytes);
  if(cfg.modelDigest&&digest!==cfg.modelDigest)throw Error("Ander IFC-bestand dan bij Aansluiting. Lees de nieuwe revisie eerst in bij Aansluiting.");
  if(dead)return;
  const task=new Worker(new URL("../../lib/sweep3d.worker.js",import.meta.url),{type:"module"});worker=task;
  try{
   const results=await new Promise((resolve,reject)=>{
    abort=()=>reject(Error("Proef geannuleerd"));
    task.onmessage=({data})=>data.error?reject(Error(data.error)):resolve(data.results);
    task.onerror=()=>reject(Error("IFC-proef afgebroken"));
    task.postMessage({bytes,specs},[bytes.buffer])
   });
   check();
   if(dead||!results.some(r=>r.matched))throw Error("Geen overeenkomstige IFC-posities gevonden");
   const rows=attachResults(snapshot,results);
   if(report&&!confirm("Het vorige proefrapport in dit project vervangen?"))return;
   await save(c=>c.motionReport={file:file.name,digest,time:new Date().toISOString(),rows})
  }finally{abort=null;task.terminate()}
 }
 async function use(r,inward){
  check();
  const k=frames.find(a=>a.id===r.id),a=applyMotion(k,r,rows,inward);
  if(!confirm(k.mark+" · vak "+(r.cell+1)+" · "+hand(r)+" / "+side(inward)+" toepassen op "+count(k)+" positie(s)? Controleer draairichting, aansluitingen en beslag en test daarna opnieuw."))return;
  const issues=contourIssues(a,JSON.parse(await invoke("preview_parts",{data:JSON.stringify(a)})));
  check();
  if(issues.length)throw Error(issues[0]);
  if(!await commit([a]))throw Error("Wijziging geweigerd")
 }
 function exportList(){
  csv("draaiproef-project",["Merk","Positie","Vak","Scharnier","Richting","Proefhoek","Status","Raakstand","IFC-object","GlobalId","Naam","Bron SHA256"],visible.flatMap(r=>
   (r.spec?[false,true]:[false]).flatMap(d=>{
    const found=r.spec?hits(r,d):[];
    return (found.length?found:[null]).map(h=>[r.mark,r.key,(r.cell??r.index)+1,hand(r),r.spec?side(d):"",r.spec?.angle??"",r.issue??(h?"Mogelijk contact":"Geen contact gevonden"),h?.angle??"",h?.id??"",h?.guid??"",h?.name??"",report?.digest??""])
   })))
 }
 function issue(r,d){
  const found=hits(r,d),item=items.find(i=>i.key===r.key);
  download("draaiproef.bcfzip",issueArchive(item,"Vak "+(r.cell+1)+" · "+hand(r)+" / "+side(d),found.map(h=>h.angle+"° · "+(h.name??h.id)).join(" / "),found.map(h=>h.guid)),"application/zip")
 }
</script>
<article>
<h3>Draaiproef voor het hele project</h3>
<p>Kies het IFC-bronmodel op de oorspronkelijke positie. Standaard 90° draaien of 15° kiepen. Onbekende scharnierkant geeft twee proeven. Elke proef onderzoekt binnen en buiten met een rechthoekig vleugelvolume en het beslag dat uitsteekt. Zonder geplaatst beslag, zoals bij hout, telt een kruk van 55 mm mee. Controleer dagkanten apart.</p>
<input aria-label="Projectdraaiproef" type="file" accept=".ifc" on:change={e=>{const f=e.currentTarget.files[0];e.currentTarget.value="";run(()=>test(f))}}/>
{#if report}<p>{report.file} · {new Date(report.time).toLocaleString("nl-NL")} · SHA256 {report.digest.slice(0,12)}…</p>{/if}
<input placeholder="Merk of IFC-positie" bind:value={query}/>
<select aria-label="Filter draaiproeven" bind:value={filter}><option value="all">Alle proeven</option><option value="hit">Mogelijk contact</option><option value="unknown">Onbekende draairichting</option><option value="issue">Niet beoordeeld</option></select>
<button on:click={exportList}>Selectie naar CSV</button>
<p>{visible.length} van {rows.length} regels · {rows.filter(r=>r.hits.length||r.other.length).length} met mogelijk contact in ten minste één richting</p>
<p>Een richting wijzigen kan alleen als alle posities van het merk in die richting zijn getest zonder contact. Controleer de functie van de deur of het raam voordat je kiest.</p>
<h3>Vleugels tegen elkaar</h3>
<p>Test alle vleugels die bij elkaar in de buurt draaien, in alle standen samen (stappen van {STEP}°), met beslag. Hier is geen IFC-model voor nodig. Kozijnen zonder plaats in het gebouw worden alleen op zichzelf getest. Is binnen of buiten nog niet gekozen, dan telt de proef beide kanten.</p>
<button on:click={()=>run(testPairs)}>Vleugels samen testen</button>
{#if pairs}
<p>{pairs.tested} {pairs.tested===1?"paar":"paren"} getest · {pairs.found.length?pairs.found.length+" met contact":"geen contact gevonden"}{pairs.skipped?" · "+pairs.skipped+" zonder bekende scharnierkant of beweging overgeslagen":""}</p>
{#if pairs.found.length}
<button on:click={exportPairs}>Paren naar CSV</button>
<table><thead><tr><th>Vleugels</th><th>Eerste contact</th><th>Beide open</th><th>Een vleugel open</th></tr></thead>
<tbody>{#each pairs.found as p}<tr><td><button on:click={()=>show(p.a)}>{name(p.a)}</button> {side(p.inward[0]).toLowerCase()}<br/><button on:click={()=>show(p.b)}>{name(p.b)}</button> {side(p.inward[1]).toLowerCase()}{#if p.assumed}<br/>Draairichting nog niet gekozen{/if}</td>
<td>{deg(p.first[0])} en {deg(p.first[1])}</td><td class:hit={p.both}>{p.both?"Raakt":"Vrij"}</td>
<td>Met de eerste open raakt de tweede: {deg(p.whenAOpen)}<br/>Met de tweede open raakt de eerste: {deg(p.whenBOpen)}</td></tr>{/each}</tbody></table>
{/if}{/if}
<h3>Vleugels tegen het gebouw</h3>
<table><thead><tr><th>Merk en vak</th><th>Scharnier</th><th>Buiten</th><th>Binnen</th></tr></thead>
<tbody>{#each visible as r}
<tr><td><button on:click={()=>show(r)}>{r.mark} · vak {(r.cell??r.index)+1}</button><br/>{r.key}</td><td>{hand(r)}<br/>{r.issue??(r.unknown?"Onbekend":side(r.spec.inward))}</td>
{#each [false,true] as d}
<td>{#if r.issue}—{:else if hits(r,d).length}
{#each hits(r,d) as h}<p class="hit">{h.angle}° · #{h.id} {h.name??h.guid}</p>{/each}
<button on:click={()=>run(()=>issue(r,d))}>BCF met obstakels</button>
{:else}Geen contact gevonden
{#if !r.spec.tilt&&(r.unknown||r.spec.inward!==d)}<button on:click={()=>run(()=>use(r,d))}>{side(d)} toepassen</button>{/if}
{/if}</td>
{/each}</tr>{/each}</tbody></table>
</article>
<style>
article{overflow:auto;padding:12px;background:var(--bg-surface)}
table{border-collapse:collapse;width:100%;font-size:13px}td,th{text-align:left;padding:9px;vertical-align:top;border-bottom:1px solid var(--border-color)}
input,select,button{background:var(--bg-surface);color:inherit;border:1px solid var(--border-color);border-radius:4px;padding:7px;margin:3px}
button{cursor:pointer}button:hover{border-color:var(--amber)}.hit{border-left:3px solid #ea8d16;padding-left:7px}
</style>
