<script>
 import qrcode from "qrcode-generator";
 import {tasks,verified,advance,ledger,keepRests,priceUpdate,toolCheck,compareOrder,stats,snapshot} from "../../lib/orderFlow.js";
 import {changeOrder,assemblyOrder,racks,rackIssues,optimise} from "../../lib/projectOps.js";
 import {readPrices} from "../../lib/engineering.js";
 import {mm} from "../../lib/contourDesk.js";
 export let needs,scanTarget="",jump;
 $: canCut=frames.every(a=>verified(a,audit.find(b=>b.k.id===a.id),cache,cfg,frames));
 function ticket(c){
  const escape=v=>String(v).replaceAll("&","&amp;").replaceAll("<","&lt;").replaceAll(">","&gt;");
  return '<!doctype html><meta charset="utf-8"><title>Werkbon</title><h1>'+escape(c.mark)+'</h1><p>'+escape(c.key)+'</p><h2>'+escape(c.name)+' · '+c.index+'</h2><p>'+escape(c.status)+' · '+(c.mm??"—")+' mm</p><img alt="QR" src="'+qr(c.code)+'"><p>Controleer actuele vrijgave in Open Frame Studio.</p>'
 }
 function example(data){
  return {order:"",machine:"",pieces:data.flatMap(({k,production:p})=>p.cutList.map(r=>({...r,mark:k.mark,quantity:r.quantity*(k.studio?.ifcInstances?.length||1),operations:[{tool:"",revision:"",operation:"",diameter:null,depth:null,x:null}]})))}
 }
 export let k,frames,unit,items,rows,totals,cfg,cache,save,run,money,values,csv,download,audit;
 let by="",ref="",item="",scan="",delta=1,note="",min=300,title="",margin=0,base=0,tool={machine:"",code:"",revision:"",operation:"",diameter:0,depth:0},comparison,section=0,prices;
 if(scanTarget&&scanTarget.startsWith(unit.key+"/")){section=2;item=scanTarget}
 const now=()=>new Date().toISOString();
 function attempt(fn){try{return fn()}catch(e){return {error:e.message}}}
 $: allowed=verified(k,audit.find(a=>a.k.id===k.id),cache,cfg,frames);
 $: all=attempt(()=>tasks(items,rows,cache,cfg));
 $: list=Array.isArray(all)?all:[];
 $: current=list.filter(t=>t.key===unit.key);
 $: chosen=current.find(t=>t.code===item)??current[0];
 $: info=stats(totals,values,list,cfg);
 $: cut=attempt(()=>optimise(rows,cfg.stock,cfg.kerf,cfg.remnants));
 $: order=assemblyOrder(items,cfg.units);
 $: racksPlan=attempt(()=>racks(order,cfg.rack));
 $: quote=cfg.variants?.[base];
 $: diffs=quote?changeOrder(quote.lines,totals.map(t=>({...t,design:cache["hash"+t.id]}))):[];
 $: hand=cfg.handover?.[unit.key];
 $: finished=allowed&&current.length>0&&current.every(t=>t.status==="Gereed");
 $: event=cfg.stages?.[unit.key];
 function qr(code){
  const q=qrcode(0,"M");q.addData(code);q.make();return q.createDataURL(4,4)
 }
 function scanWork(){
  const match=list.find(t=>t.code===scan.trim());
  if(!match)throw Error("Geen overeenkomst in het actuele project");
  if(match.key!==unit.key)return jump(match);
  item=match.code;scan=""
 }
 function replacePiece(){
  if(!chosen||!note.trim()||!by.trim())throw Error("Vul medewerker en reden in");
  if(cfg.repairs?.some(r=>r.code===chosen.code&&!r.closed&&r.replacement))throw Error("Vervangingsstuk is al aangemeld");
  return save(c=>{
   const s=snapshot(c,k,unit,cache["hash"+k.id],by);
   (c.repairs??=[]).push({...s,note,code:chosen.code,previous:c.tracking?.[chosen.code]??[],replacement:true});
   (c.tracking??={})[chosen.code]=[]
  })
 }
 function register(kind){
  return save(c=>{
   if(!note.trim())throw Error("Vul een omschrijving in");
   const s=snapshot(c,k,unit,cache["hash"+k.id],by);
   (c[kind]??=[]).push({...s,note,code:kind==="repairs"?chosen?.code:null})
  })
 }
 function close(kind,r){
  return save(c=>{
   if(!by.trim()||!note.trim())throw Error("Vul naam en oplossing in");
   const row=c[kind].find(a=>a.time===r.time&&a.key===r.key);
   if(!row||row.closed)throw Error("Melding is gewijzigd");
   row.closed={by,note,time:now()}
  })
 }
 function offer(){
  if(!title.trim()||!Number.isFinite(margin)||margin<0||!totals.length)throw Error("Controleer variantnaam en opslag");
  return save(c=>(c.variants??=[]).push({title,margin,time:now(),total:mm(info.estimate*(1+margin/100)),lines:totals.map(r=>({...r,design:cache["hash"+r.id]}))}))
 }
 async function loadPrices(file){
  prices=null;if(!file)return;
  prices={...priceUpdate(cfg.company?.rates??[],await readPrices(file)),file:file.name}
 }
 function applyPrices(){
  return save(c=>{
   const update=priceUpdate(c.company?.rates??[],prices.rates);
   c.company??={};c.company.rates=update.rates;
   (c.priceHistory??=[]).push({file:prices.file,time:now(),changes:update.changes})
  })
 }
 function addTool(){
  toolCheck(tool);
  return save(c=>{
   if(c.tools?.some(t=>t.machine===tool.machine&&t.code===tool.code))throw Error("Dubbel gereedschapsnummer op deze machine");
   (c.tools??=[]).push({...tool})
  })
 }
 async function checkOrder(f){
  comparison=null;if(!f)return;
  if(f.size>8000000)throw Error("Maximaal 8 MB");
  comparison=compareOrder(JSON.parse(await f.text()),rows,cfg.tools??[])
 }
 function transport(){
  if(!finished||!ref.trim())throw Error("Controleer vrijgave, onderdelen en vrachtbrief");
  if(!racksPlan.result?.some(b=>b.load.some(u=>u.key===unit.key)))throw Error("Positie niet ingedeeld op een bok");
  return save(c=>(c.stages??={})[unit.key]={...snapshot(c,k,unit,cache["hash"+k.id],by),ref})
 }
 function deliver(){
  if(!finished||!event||event.hash!==cache["hash"+k.id]||!note.trim())throw Error("Controleer transport, onderdelen, vrijgave en ontvangst");
  return save(c=>(c.handover??={})[unit.key]={...snapshot(c,k,unit,cache["hash"+k.id],by),note,transport:event.time})
 }
</script>
<article>
<h3>Orderoverzicht · {k.mark} · {unit.key}</h3>
<div class="metrics">
<span>Begroot <b>{money(info.estimate)}</b></span><span>Geboekt incl. arbeid <b>{info.actual===null?"—":money(info.actual)}</b></span><span>Verschil <b>{info.variance===null?"—":money(info.variance)}</b></span>
<span>Gereed <b>{info.ready} / {info.total}</b></span><span>Herstel en restpunten <b>{info.open}</b></span>
</div>
<p>{all.error??""} {allowed?"Actuele interne vrijgave":"Productiestappen geblokkeerd · zie Vrijgave"} · {hand&&hand.hash===cache["hash"+k.id]&&finished&&hand.transport===event?.time?"Opgeleverd":event&&event.hash===cache["hash"+k.id]?"Transport geregistreerd":"Nog te vervoeren"}</p>
<label>Naam<input bind:value={by}/></label><label>Referentie<input bind:value={ref}/></label><label>Toelichting<input bind:value={note}/></label>
<nav>{#each ["Offerte","Materiaal","Werkbon","Machinecontrole","Levering"] as name,i}<button class:active={section===i} on:click={()=>section=i}>{name}</button>{/each}</nav>
{#if section===0}
<h3>Offertevarianten en revisies</h3>
<p>Op basis van de projectraming. Bedrijfstarieven en geboekte kosten staan apart.</p>
<input placeholder="Variantnaam" bind:value={title}/><label>Opslag %<input type="number" bind:value={margin}/></label>
<button on:click={()=>run(offer)}>Raming vastleggen</button>
{#each cfg.variants??[] as q,i}<button class:active={i===base} on:click={()=>base=i}>{q.title} · {money(q.total)} · {q.time.slice(0,10)}</button>{/each}
{#if quote}
<p>Meer- en minderwerk t.o.v. {quote.title} bij dezelfde opslag · {money((info.estimate*(1+quote.margin/100))-quote.total)}</p>
{#each diffs.filter(d=>d.change!=="Gelijk") as d}<p>{d.mark} · {d.change} · {d.changes.join(", ")} · {money(d.delta*(1+quote.margin/100))}</p>{/each}
<button on:click={()=>csv("meerwerk",["Merk","Status","Was netto","Nu netto","Verschil incl. opslag"],diffs.map(d=>[d.mark,d.change,d.was,d.now,mm(d.delta*(1+quote.margin/100))]))}>Revisie CSV</button>
{/if}
{#each totals as t}<p>{t.mark} · {t.qty} st. · {money(t.total)} begroot · {money(t.actual)} uitgaven · {t.hours} uur</p>{/each}
<h3>Leveranciersprijzen synchroniseren</h3>
<label>Bedrijfsprijzen CSV of XLSX<input type="file" accept=".csv,.xlsx" on:change={e=>{const f=e.target.files[0];run(()=>loadPrices(f))}}/></label>
{#if prices}
{#each prices.changes as r}<p>{r.role} · {r.from??"nieuw"} → {r.to}</p>{/each}
<button on:click={()=>run(async()=>{await applyPrices();prices=null})}>Tarieven bijwerken</button>
{/if}
{#each cfg.priceHistory??[] as r}<p>{r.time} · {r.file} · {r.changes.length} prijzen</p>{/each}
{:else if section===1}
<h3>Voorraadmutaties</h3>
<label>Aantal (+ in, − uit)<input type="number" bind:value={delta}/></label>
{#each needs as a}<p>{a.article} · nodig {a.qty} · voorraad {cfg.available?.[a.key]??0}
<button on:click={()=>run(()=>save(c=>ledger(c,a.key,delta,by,ref)))}>Boeken</button></p>{/each}
{#each (cfg.ledger??[]).slice(-20).reverse() as e}<p>{e.time} · {e.ref} · {e.by} · {e.article} · {e.delta} → {e.balance}</p>{/each}
<h3>Zaagpartij en reststukken</h3>
{#if cut.error}{cut.error}{:else}
<p>{cut.bars.length} lengtes · {cut.bars.filter(b=>b.reused).length} reststukken ingezet · {cut.hold.length} geblokkeerd</p>
<label>Bewaren vanaf mm<input type="number" bind:value={min}/></label>
<button disabled={!!cut.hold.length||!cut.bars.length||!canCut} on:click={()=>run(()=>save(c=>keepRests(c,cut,min,ref)))}>Reststukken van uitgevoerde order boeken</button>
{#if !canCut}<p>Eerst alle merken intern vrijgeven.</p>{/if}
{#each cfg.remnants as r}<p>{r.article} · {r.length} mm · {r.ref??""}</p>{/each}
{/if}
{:else if section===2}
<h3>Montagevolgorde en onderdelen</h3>
<input placeholder="Scan QR-werkbon" bind:value={scan} on:keydown={e=>{if(e.key==="Enter")run(scanWork)}}/><button on:click={()=>run(scanWork)}>Opzoeken</button>
{#if chosen}
<div class="ticket"><img alt="QR van onderdeel" src={qr(chosen.code)}/><b>{k.mark} · {chosen.name} · {chosen.index}</b><p>{unit.key} · {chosen.status} · {chosen.mm??"—"} mm</p>
<button on:click={()=>download("werkbon.html",ticket(chosen),"text/html;charset=utf-8")}>Werkbon met QR downloaden</button></div>
<button disabled={!allowed||chosen.status==="Gereed"} on:click={()=>run(()=>save(c=>advance(c,chosen,by,allowed)))}>Volgende productiestap</button>
<p>Werkstation · {chosen.status} · {({"Voorbereid":"Controleer artikel, vrijgave en zaagmaat","Gezaagd":"Controleer referentiezijde en gereedschap","Bewerkt":"Controleer passing voor montage","Gemonteerd":"Controleer werking en eindmaten","Gereed":"Controleer bok en leverfase"})[chosen.status]}</p>
<button on:click={()=>{if(confirm("Voortgang archiveren en dit stuk opnieuw starten?"))run(replacePiece)}}>Vervangingsstuk starten</button>
<button on:click={()=>run(()=>register("repairs"))}>Uitval en herstelstuk melden</button>
{#each cfg.tracking?.[chosen.code]??[] as e}<p>{e.time} · {e.status} · {e.by}</p>{/each}
{/if}
{#each current as t,i}<button class:active={t===chosen} on:click={()=>item=t.code}>{i+1} · {t.name} · {t.index} · {t.status}</button>{/each}
{:else if section===3}
<h3>Gereedschappen en externe ordercontrole</h3><p>Optioneel per stuk clamps [from, to als velden in mm] en per bewerking endX, holderDiameter. Zonder klemgegevens geen botsingstoets. Alleen langsrichting.</p>
{#each [["machine","Machine"],["code","Toolnummer"],["revision","Revisie"],["operation","Bewerking"]] as pair}<input placeholder={pair[1]} bind:value={tool[pair[0]]}/>{/each}
<label>Ø mm<input type="number" bind:value={tool.diameter}/></label><label>Max. diepte mm<input type="number" bind:value={tool.depth}/></label>
<button on:click={()=>run(addTool)}>Gereedschap bewaren</button>
{#each cfg.tools??[] as t}<p>{t.machine} · {t.code} · {t.revision} · {t.operation} · Ø{t.diameter} × {t.depth}</p>{/each}
<label>Genormaliseerde order JSON<input type="file" accept=".json" on:change={e=>{const f=e.target.files[0];run(()=>checkOrder(f))}}/></label>
<button on:click={()=>download("order-voorbeeld.json",JSON.stringify(example(rows),null,2),"application/json")}>Vergelijkingsformaat</button>
<p>Vergelijkt de volledige zaaglijst en het opgegeven gereedschapsbereik. Geen controle van machinebanen of machinevrijgave.</p>
{#if comparison}<p>{comparison.order} · {comparison.machine} · {comparison.issues.length} meldingen</p>
{#each comparison.issues.slice(0,100) as issue}<p>{issue}</p>{/each}
<button on:click={()=>download("controle.json",JSON.stringify(comparison,null,2),"application/json")}>Rapport</button>{/if}
{:else}
<h3>Automatische bokindeling · laden in getoonde volgorde</h3>
{#if racksPlan.error}{racksPlan.error}{:else}
{#each racksPlan.result as r}<p>Bok {r.nr} · {r.mass} kg · {r.load.map(a=>a.mark+" ("+a.key+")").join(" → ")}</p>{/each}
{#each racksPlan.hold as a}<p>{a.mark} · {a.key} · {rackIssues(a,cfg.rack).join(" / ")}</p>{/each}
{#if racksPlan.hold.length}<button on:click={()=>csv("transport-afwijkingen",["Merk","Positie","Niveau","Breedte","Hoogte","Diepte","Massa","Controle"],racksPlan.hold.map(a=>[a.mark,a.key,a.level,a.width,a.height,a.depth,a.mass??"",rackIssues(a,cfg.rack).join(" / ")]))}>Transportafwijkingen CSV</button>{/if}
{/if}
<button on:click={()=>run(transport)}>Vrachtbrief voor positie registreren</button>
<button on:click={()=>run(()=>register("punch"))}>Restpunt toevoegen</button>
<button on:click={()=>run(deliver)}>Ontvangst vastleggen</button>
{#if hand}<p>Laatste ontvangst · {hand.by} · {hand.time} · {hand.note}</p>{/if}
<button on:click={()=>download("oplevering.json",JSON.stringify({transport:cfg.stages,ontvangst:cfg.handover,herstel:cfg.repairs,restpunten:cfg.punch},null,2),"application/json")}>Opleverrapport</button>
{/if}
{#each ["repairs","punch"] as kind}
{#each (cfg[kind]??[]).filter(r=>r.id===k.id) as r}<p>{r.key} · {kind==="repairs"?"Herstel":"Restpunt"} · {r.note} · {r.by}
{#if r.closed} · {r.closed.note} · {r.closed.by}{:else}<button on:click={()=>run(()=>close(kind,r))}>Afsluiten met toelichting</button>{/if}</p>{/each}
{/each}
</article>
<style>article{background:var(--bg-surface);padding:14px;overflow-wrap:anywhere}button,input{background:var(--bg-surface);color:inherit;border:1px solid var(--border-color);border-radius:4px;padding:7px;margin:4px;max-width:100%}button{cursor:pointer}.active,button:hover{border-color:var(--amber);color:var(--amber)}button:disabled{opacity:.5}.metrics{display:flex;flex-wrap:wrap;gap:12px}.metrics span,.ticket{border:1px solid var(--border-color);padding:12px}.metrics b{display:block;font-size:1.2em}.ticket img{display:block;width:140px}nav{margin:12px 0}</style>