<script>
 import {partPath} from "../../lib/partPaths.js";
 import {onDestroy} from "svelte";
 import {project,projectSaveToken} from "../../stores/project.js";
 import {currentKozijn,selectKozijn} from "../../stores/kozijn.js";
 import {activeWorkspaceView} from "../../stores/ui.js";
 import {allProfiles} from "../../stores/profiles.js";
 import {invoke} from "../../lib/tauri.js";
 import {commit} from "../../lib/editFrames.js";
 import {historicalContour} from "../../lib/historicalContours.js";
 import {glassCheck} from "../../lib/sectionAudit.js";
 import {memberRef} from "../../lib/supplierSections.js";
 import {count,roles,mm,measures,section,collisions,contourIssues,crown,origin,revision,parseRates,bill,fingerprint,scan} from "../../lib/contourDesk.js";
 import {_} from "svelte-i18n";
 import {scheduleRows,scheduleCsv} from "../../lib/frameSchedule.js";
 import {printBook} from "../../lib/detailBook.js";
 import {encodeLabel} from "../../lib/barcode.js";
 import {rebasePlacements,readPrices} from "../../lib/engineering.js";
 import {importIfcFile} from "../../lib/export.js";
 import {makeScene} from "../../lib/ifcSession.js";
 import {selectionRows,unsupported} from "../../lib/ifcScene.js";
 const tabs=["Profielen","Vorm","Tekening","IFC-revisie","Artikelen","Werkvloer","Controle","MCP"];
 const colors={Glazing:"#a5d6e8",FrameMember:"#c68b51",Sash:"#cbad76",DoorLeaf:"#ccad79",Divider:"#a26c41",Panel:"#9faaa3"};
 const path=p=>p.length?"M"+p.map(q=>q.join(" ")).join("L")+"Z":"";
 const preview=async k=>JSON.parse(await invoke("preview_parts",{data:JSON.stringify(k)}));
 const stop=new AbortController();
 let ticket=0,mode=0,selected=$currentKozijn?.id,side="left",vertical=true,pct=50,focus=-1;
 let parts=[],failure="",notice="",busy=false,shape="arched",rise=200,left=15,right=15;
 let before=null,after=null,showAll=false,delta=[],filter="",rates=[],code="",unit="",operator="",minutes=0,note="",phase="Gecontroleerd",proof="";
 let paper="A4";
 let oldProject,oldFrame,production=null,orderTicket=0;
 async function loadOrder(list){
  const n=++orderTicket;
  production=null;
  if(!list.length)return;
  try{
   const data=await invoke("get_production_data_project",{});
   if(n===orderTicket)production=data;
  }catch{if(n===orderTicket)production=[]}
 }
 $: if(mode===5||mode===6)loadOrder(frames);
 $: order=scheduleRows(frames,production,$_);
 $: item=order.find(row=>row.k.id===k?.id);
 async function orderBill(){
  const initial=frames,prices=rates;
  const rows=[];
  for(const frame of initial){
   const list=bill(await preview(frame),prices,count(frame));
   for(const r of list){
    if(!r.rate)throw Error(frame.mark+" · prijs ontbreekt voor "+r.role);
    rows.push([frame.mark,count(frame),r.role,r.rate.article,r.rate.supplier,r.rate.unit,r.rate.price,r.qty,r.total]);
   }
  }
  if(initial!==frames||stop.signal.aborted)return;
  csv("inkoop-per-leverancier",["Merk","Exemplaren",...headers,"Hoeveelheid","Bedrag"],rows.sort((a,b)=>a[4].localeCompare(b[4])));
 }
 function logCsv(){
  csv("werkregistratie",["Merk","Exemplaar","Medewerker","Tijd","Minuten","Fase","Notitie","Uitvoering"],frames.flatMap(frame=>
   (frame.studio?.floorLog??[]).map(r=>[frame.mark,r.unit,r.operator,r.time,r.minutes,r.phase,r.note,r.proof])));
 }
 onDestroy(()=>{ticket++;stop.abort()});
 $: frames=$project?.kozijnen??[];
 $: k=frames.find(f=>f.id===selected)??frames[0];
 $: f=k?.frame;
 $: if(oldProject!==$project?.id){oldProject=$project?.id;before=after=null;delta=[];rates=[];notice=""}
 $: if(k!==oldFrame){oldFrame=k;reload(k)}
 $: offset=f?(vertical?f.outerWidth:f.outerHeight)*pct/100:0;
 $: runs=section(parts,vertical,offset);
 $: hits=collisions(runs);
 $: issues=k?contourIssues(k,parts):[];
 $: catalog=new Map($allProfiles.map(p=>[p.id,p]));
 $: ref=f&&memberRef(f,side);
 $: profile=catalog.get(ref?.id);
 $: checks=k?glassCheck(k):[];
 $: lines=bill(parts,rates,k?count(k):0);
 $: units=k?.studio?.ifcInstances?.length?k.studio.ifcInstances.map(i=>i.guid):[k?.id];
 $: history=(k?.studio?.floorLog??[]).filter(r=>r.unit===unit);
 $: label=k&&encodeLabel(units.length>1?unit:k.mark);
 $: extent=f?(vertical?f.outerHeight:f.outerWidth):1;
 $: drawing=f?Math.max(f.outerWidth,f.outerHeight):1;
 async function reload(frame){
  const id=++ticket;
  parts=[];failure="";proof="";focus=-1;
  if(!frame)return;
  if(!frame.studio?.ifcInstances?.some(i=>i.guid===unit))unit=frame.studio?.ifcInstances?.[0]?.guid??frame.id;
  rise=Math.round(Math.min(frame.frame.outerHeight*.3,frame.frame.outerWidth/3));
  try{
   const data=await preview(frame);
   const hash=await crypto.subtle.digest("SHA-256",new TextEncoder().encode(fingerprint(frame)));
   if(ticket===id){parts=data;proof=Array.from(new Uint8Array(hash),x=>x.toString(16).padStart(2,"0")).join("")}
  }catch(e){if(ticket===id)failure=String(e)}
 }
 async function run(fn){
  if(busy)return;
  busy=true;notice="";
  try{await fn()}catch(e){notice=String(e)}finally{busy=false}
 }
 function csv(name,headers,rows){
  const link=document.createElement("a");
  link.href=URL.createObjectURL(new Blob([scheduleCsv(headers,rows)],{type:"text/csv;charset=utf-8"}));
  link.download=name+".csv";link.click();setTimeout(()=>URL.revokeObjectURL(link.href),30000)
 }
 function drawingPages(){
  const pages=[{dimensions:"Sneden in mm · verticaal op "+mm(vertical?offset:f.outerWidth/2)+" vanaf links · horizontaal op "+mm(vertical?f.outerHeight/2:offset)+" vanaf boven",
   name:k.mark+" · buitenaanzicht "+f.outerWidth+" × "+f.outerHeight,w:f.outerWidth,h:f.outerHeight,left:0,top:0,
   path:parts.map(p=>partPath(p,path)).join("")}];
  for(const [v,pos] of [[vertical,offset],[!vertical,(vertical?f.outerHeight:f.outerWidth)/2]]){
   const spans=section(parts,v,pos);
   if(spans.length)pages.push({name:k.mark+" · "+(v?"verticaal vanaf links":"horizontaal vanaf boven")+" "+mm(pos)+" · contourdoorsnede",left:0,top:0,w:v?f.outerHeight:f.outerWidth,h:f.frameDepth,
    dimensions:"Snijlengtes vanaf "+(v?"boven":"links")+" (mm) · "+spans.slice(0,8).map(s=>"#"+(s.index+1)+" "+(roles[s.role]??s.role)+" "+mm(s.start)+"–"+mm(s.end)).join(" · ")+(spans.length>8?" · zie onderdelenlijst voor overige delen":""),
    path:spans.map(s=>path([[s.start,s.front],[s.end,s.front],[s.end,s.back],[s.start,s.back]])).join("")});
  }
  printBook(pages,paper)
 }
 async function applyShape(){
  const source=k;
  const draft=JSON.parse(JSON.stringify(source));
  const s={shapeType:shape};
  if(shape==="round"&&f.outerWidth!==f.outerHeight)throw Error("Een cirkel vereist gelijke buitenmaten.");
  if(shape==="arched"){
   if(!(rise>0&&rise<=f.outerWidth/2&&rise<f.outerHeight-2*f.frameWidth))throw Error("Ongeldige tooghoogte");
   s.archHeight=rise
  }
  if(["keyhole","cubic"].includes(shape)){
   s.shapeType="polygon";s.polygonPoints=shape==="keyhole"?historicalContour(shape,f):crown(f,rise,left,right)
  }
  draft.frame.shape=s;
  const result=await preview(draft);
  const errors=contourIssues(draft,result);
  if(errors.length)throw Error(errors[0]);
  if(k!==source||stop.signal.aborted)return;
  if(await commit([draft]))notice="Contour toegepast op het hele merk.";
 }
 function compareView(a,b){
  const first=a||b,[x,y,z,rot]=origin(first),angle=rot*Math.PI/180;
  const data=[a,b].flatMap((r,j)=>{
   if(!r)return [];
   const [u,v,t]=origin(r);
   const left=(u-x)*Math.cos(angle)+(v-y)*Math.sin(angle),top=z-t-r.height;
   return [{r,left,top,color:j?"#00aaba":"#ef921a"}]
  });
  const min=Math.min(...data.map(p=>p.left)),max=Math.max(...data.map(p=>p.left+p.r.width)),low=Math.min(...data.map(p=>p.top)),high=Math.max(...data.map(p=>p.top+p.r.height));
  if(!Number.isFinite(min+max+low+high))return null;
  return {data,box:[min-40,low-40,max-min+80,high-low+80].join(" ")}
 }
 async function compare(second){
  const epoch=projectSaveToken().epoch;
  const parsed=await importIfcFile();if(!parsed)return;
  const scene=await makeScene(parsed,stop.signal);
  if(stop.signal.aborted||epoch!==projectSaveToken().epoch)return;
  const valid=c=>!unsupported(c)&&c.guid&&c.placement&&c.width>=200&&c.height>=200&&c.width<=12000&&c.height<=12000;
  const rows=selectionRows(parsed.candidates.map(c=>{
    const m=scene.measures[c.guid];return {...c,width:Math.round(m?.width??c.width),height:Math.round(m?.height??c.height),m}
  }),valid,scene.parts).filter(valid);
  const model={name:parsed.filePath.split(/[\\/]/).pop(),rows};
  const first=second?before:model,last=second?model:after;
  const result=first&&last?revision(first.rows,last.rows):[];
  before=first;after=last;delta=result;
 }
 async function adopt(){
  const changed=rebasePlacements(frames,before.rows,after.rows);
  if(!changed.length)throw Error("Geen nieuwe plaatsingswijzigingen met overeenkomende bronpositie.");
  if(!confirm("Positie en oriëntatie aanpassen voor "+changed.map(f=>f.mark).join(", ")+"? Controleer daarna opnieuw de sparingen."))return;
  if(await commit(changed))notice="Bijgewerkt met behoud van eigen engineering. Lees de nieuwe sparingen in bij Projectregie."
 }
 async function record(){
  if(!operator.trim()||!Number.isFinite(minutes)||minutes<0||!proof)throw Error("Controleer naam en minuten");
  const entry={unit,operator:operator.trim(),minutes,phase,note,proof,time:new Date().toISOString()};
  const draft=JSON.parse(JSON.stringify(k));
  draft.studio??={};draft.studio.floorLog=[...(draft.studio.floorLog??[]),entry];
  const target=unit;
  if(await commit([draft])){unit=target;note="";minutes=0;notice="Registratie toegevoegd. Sla het project op."}
 }
 function locate(){
  if(!code.trim())return;
  let found=scan(frames,code);
  if(!found.length)found=order.filter(row=>row.production?.cutList?.some(p=>p.pieceId===code.trim())).map(row=>row.k);
  if(found.length!==1){notice="Geen eenduidig merk of IFC-exemplaar gevonden";return}
  selected=found[0].id;notice="";
  const guid=found[0].studio?.ifcInstances?.find(i=>i.guid===code.trim())?.guid;
  if(guid)queueMicrotask(()=>unit=guid);
 }
 const headers=["Rol","Artikel","Leverancier","Eenheid","Prijs"];
</script>
<div class="desk">
 <header><strong>Contourcontrole</strong>
 <select aria-label="Merk" value={k?.id} on:change={e=>{selected=e.currentTarget.value;notice=""}} disabled={busy}>
 {#each frames as item}<option value={item.id}>{item.mark} · {item.name} ({count(item)}×)</option>{/each}</select>
 {#if k}<button on:click={()=>run(async()=>{await selectKozijn(k.id);activeWorkspaceView.set("viewer3d")})}>Open in 3D</button>{/if}
 </header>
 <nav>{#each tabs as tab,i}<button class:chosen={mode===i} on:click={()=>{mode=i;notice="";focus=-1}}>{tab}</button>{/each}</nav>
 {#if notice}<p role="status">{notice}</p>{/if}
 {#if busy}<p>Bezig met verwerken…</p>{/if}
 {#if mode===3}
 <h3>Vergelijk twee IFC-bestanden op GlobalId</h3>
 <button disabled={busy} on:click={()=>run(()=>compare(false))}>1 · {before?.name??"Bron openen"}</button>
 <button disabled={busy||!before} on:click={()=>run(()=>compare(true))}>2 · {after?.name??"Revisie openen"}</button>
 <label><input type="checkbox" bind:checked={showAll}/> Ook gelijk</label>
 <button disabled={!delta.length} on:click={()=>run(adopt)}>Positie en rotatie overnemen</button>
 <button disabled={!delta.length} on:click={()=>csv("revisie",["GUID","Tag","Status","Was","Wordt","Wijzigingen"],delta.map(r=>[r.guid,r.tag,r.status,r.old,r.now,r.changes.join(", ")]))}>CSV</button>
 <p>Alleen selecteerbare kozijnen. Een nieuw GlobalId geldt als nieuw exemplaar. Het geopende project blijft ongewijzigd.</p>
 {#if after}<p>{before.rows.length} → {after.rows.length} posities · {delta.filter(r=>r.status!=="Gelijk").length} te beoordelen</p>{/if}
 <table><thead><tr><th>Tag</th><th>Status</th><th>Was</th><th>Wordt</th><th>Wijzigingen</th><th>GlobalId</th></tr></thead>
 <tbody>{#each delta.filter(r=>showAll||r.status!=="Gelijk") as r}<tr><td>{r.tag}</td><td>{r.status}</td><td>{r.old}</td><td>{r.now}</td><td>{r.changes.join(", ")}</td><td>{r.guid}
 {#if r.status!=="Gelijk"}
 {@const v=compareView(before.rows.find(a=>a.guid===r.guid),after.rows.find(a=>a.guid===r.guid))}
 {#if v}<details><summary>Oud en nieuw</summary>
 <p>Oranje oud · blauw nieuw · aanzicht, diepte en verdraaiing apart controleren</p>
 <svg viewBox={v.box} style="width:220px;height:176px">
 {#each v.data as p}<g transform={"translate("+p.left+" "+p.top+")"} fill="none" stroke={p.color} stroke-width="12">
 <rect width={p.r.width} height={p.r.height}/>
 {#each p.r.m?.columns??[] as x}<line x1={x} x2={x} y1="0" y2={p.r.height}/>{/each}
 {#each p.r.m?.rows??[] as y}<line x1="0" x2={p.r.width} y1={y} y2={y}/>{/each}
 </g>{/each}
 </svg></details>{/if}{/if}</td></tr>{/each}</tbody></table>
 {:else if !k}<p>Open een project of maak een kozijn aan.</p>
 {:else}
 {#if failure}<p role="alert">{failure}</p>{/if}
 <div class="columns">
 <article>
 <h3>{k.mark} · {f.outerWidth} × {f.outerHeight} mm · buitenaanzicht</h3>
 <svg class="front" viewBox={[-drawing*.04,-drawing*.04,f.outerWidth+drawing*.08,f.outerHeight+drawing*.08].join(" ")} aria-label="Buitenaanzicht">
 {#each parts as p,i}<path d={partPath(p,path)} fill-rule="evenodd" stroke="#283339" stroke-width={drawing/750} fill={colors[p.role]??"#b9aaa1"} opacity={focus<0||focus===i?1:.13}/>{/each}
 <path d={vertical?"M"+offset+" 0V"+f.outerHeight:"M0 "+offset+"H"+f.outerWidth} stroke="#dd5311" stroke-width={drawing/230} stroke-dasharray={drawing/55}/>
 </svg>
 <div><select aria-label="Snederichting" bind:value={vertical}><option value={true}>Verticaal</option><option value={false}>Horizontaal</option></select>
 <input aria-label="Snede" type="range" min=".1" max="99.9" step=".1" bind:value={pct}/> {mm(offset)} mm vanaf {vertical?"links":"boven"}</div>
 <svg class="section" viewBox={[-2,-2,extent+4,f.frameDepth+4].join(" ")} aria-label="Contourdoorsnede">
 {#each runs as r}<rect x={r.start} y={r.front} width={r.end-r.start} height={r.back-r.front} fill={colors[r.role]??"#b9aaa1"} stroke="#283339" stroke-width={extent/900}/>{/each}
 </svg>
 <small>Contourdoorsnede · diepte vanaf het buitenvlak. Voor sponningen en rubbers zie de profieleditor.</small>
 </article>
 <article>
 {#if mode===0}
 <h3>Profiel aan de rand</h3>
 <select aria-label="Rand" bind:value={side}><option value="left">Linkerstijl</option><option value="right">Rechterstijl</option><option value="top">Bovendorpel</option><option value="bottom">Onderdorpel</option></select>
 <p>{ref?.name??"Geen profiel"} · {ref?.id??"—"}</p>
 {#if profile?.crossSection?.length}
 <svg class="profile" viewBox={[-5,-5,profile.width+10,profile.depth+10].join(" ")}><path d={path(profile.crossSection)} fill="#deb078" stroke="#573d26" stroke-width=".6"/></svg>
 <p>Catalogus {profile.width} × {profile.depth} mm · kozijn {f.frameWidth} × {f.frameDepth} mm</p>
 {#if profile.sponning}<p>Sponning {profile.sponning.width} × {profile.sponning.depth} mm</p>{/if}
 {:else}<p>Geen cataloguscontour voor dit artikel.</p>{/if}
 <button on:click={()=>activeWorkspaceView.set("profiles")}>Profieleditor</button>
 <h3>Onderdelen op de snede</h3>
 {#each runs as r}<p>#{r.index+1} {roles[r.role]??r.role} · {mm(r.start)}–{mm(r.end)} mm · diepte {mm(r.back-r.front)} mm</p>{/each}
 {:else if mode===1}
 <h3>Buitencontour wijzigen</h3>
 <select aria-label="Vorm" bind:value={shape}>
 <option value="arched">Segmentboog</option><option value="cubic">Vrije Bézierboog</option><option value="keyhole">Hoefijzer</option><option value="round">Rond</option><option value="rectangular">Rechthoek</option>
 </select>
 {#if shape==="arched"||shape==="cubic"}
 <p><label>Tooghoogte (mm) <input type="number" min="1" bind:value={rise}/></label></p>
 {/if}
 {#if shape==="cubic"}
 <label>Schouder links (%) <input type="number" min="0" max="50" bind:value={left}/></label>
 <label>Rechts (%) <input type="number" min="0" max="50" bind:value={right}/></label>
 {#if rise>0&&rise<f.outerHeight-2*f.frameWidth&&left>=0&&right>=0&&left<=50&&right<=50&&left!=null&&right!=null}
 <svg class="profile" viewBox={[-10,-10,f.outerWidth+20,f.outerHeight+20].join(" ")}><path d={path(crown(f,rise,left,right))} stroke="#b97621" stroke-width={drawing/120} fill="none"/></svg>
 {/if}{/if}
 <p>De buitenmaat blijft gelijk. Controleer het aansluitdetail en het beslag opnieuw na wijziging. Vrije vormen zijn bedoeld voor houten kozijnen met vast glas.</p>
 <button disabled={busy||!f.material?.wood||!!k.layout||k.cells.some(c=>c.panelType!=="fixed_glass")||!!k.ornaments?.length||k.cells.some(c=>c.roeden?.lines?.length)} on:click={()=>run(applyShape)}>Toepassen op {count(k)} {count(k)===1?"exemplaar":"exemplaren"}</button>
 {:else if mode===2}
 <h3>Werkblad · onderdelen en contourmaten</h3>
 <select aria-label="Papier" bind:value={paper}><option>A4</option><option>A3</option></select>
 <button disabled={!parts.length} on:click={drawingPages}>Afdrukken / PDF · aanzicht en twee sneden</button>
 <button on:click={()=>focus=-1}>Alles tonen</button>
 <button disabled={!parts.length} on:click={()=>csv("onderdelen",["Merk","Nummer","Onderdeel","Diepte mm","Rand m","Netto m²"],parts.map((p,i)=>[k.mark,i+1,roles[p.role]??p.role,p.depth,measures(p).edge,measures(p).area]))}>Onderdelen-CSV</button>
 <table><thead><tr><th>Onderdeel</th><th>Diepte mm</th><th>Rand m</th><th>Netto m²</th></tr></thead>
 <tbody>{#each parts as p,i}<tr><td><button class:chosen={focus===i} on:click={()=>focus=i}>{i+1} · {roles[p.role]??p.role}</button></td><td>{mm(p.depth)}</td><td>{mm(measures(p).edge)}</td><td>{measures(p).area.toFixed(3)}</td></tr>{/each}</tbody></table>
 {:else if mode===4}
 <h3>Materiaalraming · {count(k)} exemplaren</h3>
 <button on:click={()=>csv("artikelen",headers,Object.keys(roles).map(r=>[r,"INVULLEN","INVULLEN",r==="Glazing"?"m²":"st",""]))}>CSV-sjabloon</button>
 <label>Prijslijst <input type="file" accept=".csv,.xlsx" on:change={e=>{const file=e.currentTarget.files[0];if(file)run(async()=>{rates=await readPrices(file);notice="Prijslijst ingelezen tot deze weergave sluit"})}}/></label>
 <p>Gebruik één artikel per rol. Eenheid m telt buiten- én binnenranden, m² telt netto aanzicht en st telt onderdelen. Geen zaaglengtes, arbeid of btw.</p>
 <input placeholder="Filter leverancier of artikel" bind:value={filter}/>
 <table><thead><tr><th>Rol / artikel</th><th>Leverancier</th><th>Aantal</th><th>Bedrag</th></tr></thead><tbody>
 {#each lines.filter(r=>(r.role+" "+(r.rate?.supplier??"")+" "+(r.rate?.article??"")).toLowerCase().includes(filter.toLowerCase())) as row}
 <tr><td>{roles[row.role]??row.role} · {row.rate?.article??"—"}</td><td>{row.rate?.supplier??"—"}</td><td>{mm(row.qty)} {row.rate?.unit??"st"}</td><td>{row.total==null?"Geen prijs":"€ "+row.total.toFixed(2)}</td></tr>
 {/each}</tbody></table>
 <p>{lines.length&&lines.every(r=>r.rate)?"Totaal merk € "+lines.reduce((t,r)=>t+r.total,0).toFixed(2):"Onvolledig · geen totaal"}</p>
 <button disabled={!lines.length||lines.some(r=>!r.rate)} on:click={()=>csv("raming",["Merk",...headers,"Hoeveelheid","Bedrag"],lines.map(r=>[k.mark,r.role,r.rate.article,r.rate.supplier,r.rate.unit,r.rate.price,r.qty,r.total]))}>Hele merk als CSV</button>
 <button disabled={!rates.length||busy} on:click={()=>run(orderBill)}>Project per leverancier · CSV</button>
 {:else if mode===5}
 <h3>Werkregistratie</h3>
 <button on:click={logCsv}>Uren en controles · project-CSV</button>
 <form on:submit|preventDefault={locate}><input placeholder="Scan merk, zaagstuk of IFC-GUID" bind:value={code}/><button>Zoeken</button></form>
 <select aria-label="Exemplaar" bind:value={unit}>{#each units as u,i}<option value={u}>{i+1} · {u}</option>{/each}</select>
 {#if label}<svg class="barcode" viewBox={"0 0 "+label.width+" 40"}><path d={label.path}/></svg>{/if}
 <label>Medewerker <input bind:value={operator} maxlength="70"/></label>
 <select aria-label="Fase" bind:value={phase}>{#each ["Zagen","Bewerken","Montage","Beglazing","Gecontroleerd","Afgekeurd"] as step}<option>{step}</option>{/each}</select>
 <label>Minuten <input type="number" min="0" bind:value={minutes}/></label>
 <input placeholder="Opmerking of bonnummer" bind:value={note} maxlength="500"/>
 <button disabled={busy||!proof} on:click={()=>run(record)}>Registreren</button>
 <p>Geregistreerd voor dit exemplaar · {history.reduce((s,r)=>s+r.minutes,0)} min</p>
 {#each history as r}<p>{new Date(r.time).toLocaleString("nl-NL")} · {r.operator} · {r.phase} · {r.minutes} min · {r.note} {r.proof!==proof?"· eerdere uitvoering":""}</p>{/each}
 {:else if mode===6}
 <h3>Productiecontrole · geen machinevrijgave</h3>
 {#if item?.issues.length}<h4>Productiestaat</h4>{#each item.issues as warning}<p>{warning}</p>{/each}{/if}
 {#if k.studio?.ifcReview}<p>{k.studio.ifcReview}</p>{/if}
 {#if k.recoveredFromIfc}<p>IFC-reconstructie · controleer aansluitingen en beslagspecificaties tegen de order.</p>{/if}
 {#each issues as issue}<p>{issue}</p>{:else}<p>Onderdeelcontouren binnen het kozijnvolume.</p>{/each}
 {#each hits as pair}<p>Doorsnede · controleer overlap #{pair.join(" en #")}</p>{:else}<p>Geen overlap op de gekozen snede gevonden.</p>{/each}
 {#each checks as check}<p>{check.ok?"✓":"Controle"} · {check.what}</p>{:else}<p>Geen automatische sponningtoets beschikbaar voor deze combinatie.</p>{/each}
 <button on:click={()=>activeWorkspaceView.set("plausibility")}>Plausibiliteit</button>
 <button on:click={()=>activeWorkspaceView.set("cnc")}>CNC-bewerkingen</button>
 {:else}
 <h3>Codex · actieve API / MCP</h3>
 <p>Bij een actieve koppeling kan Codex dezelfde doorsnede en het netto glasoppervlak uitlezen. Vraag bijvoorbeeld om de overlappingen bij dit merk te controleren.</p>
 <pre>{JSON.stringify({name:"frame_controle",arguments:{id:k.id,axis:vertical?"x":"y",offsetMm:mm(offset)}},null,2)}</pre>
 <button on:click={()=>run(async()=>{await navigator.clipboard.writeText("Gebruik frame_controle voor "+k.id+" met axis "+(vertical?"x":"y")+" en offsetMm "+mm(offset)+". Rapporteer glasoppervlak, doorsnede en overlap.");notice="Opdracht gekopieerd"})}>Opdracht kopiëren</button>
 {/if}
 </article>
 </div>
 {/if}
</div>
<style>
 .desk{flex:1;min-width:0;height:100%;overflow:auto;padding:16px;box-sizing:border-box;color:var(--text-primary);background:var(--oa-docbar);font-size:13px}
 header,nav,form{display:flex;align-items:center;gap:6px;flex-wrap:wrap;margin-bottom:12px}
 strong{font-size:18px;margin-right:12px}
 .columns{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(420px,100%),1fr));gap:14px}
 article{padding:16px;background:var(--bg-surface);border:1px solid var(--border-color);border-radius:6px;overflow:auto}
 h3{margin:0 0 14px;font-size:15px}
 button,input,select{font:inherit;color:inherit;max-width:100%;background:var(--bg-surface);border:1px solid var(--border-color);padding:8px;border-radius:4px;margin:2px;box-sizing:border-box}
 button,select{cursor:pointer}button:disabled{opacity:.5;cursor:default}
 button:hover,.chosen{border-color:var(--amber);box-shadow:inset 0 -2px var(--amber)}
 .front,.profile,.section,.barcode{display:block;width:100%;background:#faf9f5;margin:10px auto}
 .front{height:36vh}.profile{height:190px}.section{height:100px}.barcode{height:72px;background:white}
 table{width:100%;border-collapse:collapse;font-variant-numeric:tabular-nums}
 td,th{padding:8px;text-align:left;border-bottom:1px solid var(--border-color)}
 pre,p{white-space:pre-wrap;overflow-wrap:anywhere;line-height:1.55}input[type=number]{width:100px}
</style>
