<script>
 import {snapshotLayer} from "../../lib/projectLayer.js";
 import {partPath} from "../../lib/partPaths.js";
 import {onDestroy,tick} from "svelte";
 import {project,markDirty,refreshProject,projectSaveToken} from "../../stores/project.js";
 import {currentKozijn,selectKozijn} from "../../stores/kozijn.js";
 import {activeWorkspaceView} from "../../stores/ui.js";
 import {emptyWorkshop} from "../../lib/workshop.js";
 import {invoke,isTauri} from "../../lib/tauri.js";
 import {getSetting} from "../../lib/settings.js";
 import {priceTableJson} from "../../lib/priceTable.js";
 import {scheduleCsv} from "../../lib/frameSchedule.js";
 import {count,mm,fingerprint} from "../../lib/contourDesk.js";
 import {splitInstances,assemblyOrder,racks,rackIssues,swing,hardware,renovation,optimise,capacity,costs,changeOrder,offers,erp} from "../../lib/projectOps.js";
 import {quoteDocument,response} from "../../lib/orderPortal.js";
 import {snapshots} from "../../lib/recovery.js";
 import {geometryKey} from "../../lib/openingFit.js";
 import {allProfiles} from "../../stores/profiles.js";
 import {aansluitDoorsnede,aansluitSvg} from "../../lib/aansluitDoorsnede.js";
 import {carrierOf,overigOf} from "../../lib/edgeLatten.js";
 let side=0,security="";
 function drawing(frame,side,profiles,gap){
  const k=copy(frame),edge=k.frame.edges?.[side];
  if(Number.isFinite(gap)&&gap>=0){
   k.studio??={};k.studio.details??={};
   const d=k.studio.details[side]??={};
   d.gaps={outerLeaf:gap,innerLeaf:gap,insulation:gap,...d.gaps}
  }
  const section=aansluitDoorsnede(k,side,{profiles,carrier:carrierOf(edge)||null,overig:overigOf(edge)});
  return "data:image/svg+xml;charset=utf-8,"+encodeURIComponent(aansluitSvg(section,{title:["Linkerstijl","Rechterstijl","Bovendorpel","Onderdorpel"][side],outside:"Buiten"}))
 }
 import {wallProposal,attachWall} from "../../lib/engineering.js";
 import {commit} from "../../lib/editFrames.js";
 import OpeningReview from "./OpeningReview.svelte";
 import {sourceDigest} from "../../lib/motionReview.js";
 import MotionDesk from "./MotionDesk.svelte";
 import {sweepSpec,handing} from "../../lib/sweep3d.js";
 import {leafBoxes} from "../../lib/leafHardware.js";
 import OrderDesk from "./OrderDesk.svelte";
 import MaterialScene from "./MaterialScene.svelte";
 const tabs=["Aansluiting","Familie","Beweging","Montage","Revisie","Werkplaats","Kwaliteit","Offerte","Project","BIM","Orderregie","Draaiproeven"];
 const money=n=>new Intl.NumberFormat("nl-NL",{style:"currency",currency:"EUR"}).format(n);
 const path=p=>p.length?"M"+p.map(q=>q.join(" ")).join("L")+"Z":"";
 const copy=x=>JSON.parse(JSON.stringify(x));
 const start=projectSaveToken().epoch;
 let version=$project.workshop?.version??0;
 let cfg={units:{},fits:{},opts:{},catalog:[],machines:{},revisions:[],stock:6000,kerf:4,remnants:[],rack:{width:3500,height:2600,depth:1200,kg:1500,spacing:30},quotes:[],suppliers:[],budget:0,margin:0,threshold:5,glass:{},passport:{},...copy($project.workshop?.operations??{})};
 let tab=0,busy=false,message="",fault="",worker,disposed=false,request=0,loaded=false;
 let code="",key="",picked=$currentKozijn?.id,rows=[],plan=null,estimates=[],parts=[],cache={};
 let leafIndex=0,thickness=50,moreObstacles=[];
 let family="",angle=45,hinge="links",wood=false,weight=0,obstacle={x:400,y:400,r:65},kind="deur",leafW=0,leafH=0;
 let fitChoice="",saved="",lastKey="",lastId="",note="",unitsDraft={},optsDraft={},glassDraft={},passDraft={},dims=Array(8).fill(null),openingsInfo={};
 let description="",bid={supplier:"",price:0,freight:0},fixture={kind:"deur",name:"",source:"",security:"",minW:0,maxW:1000,minH:0,maxH:2400,maxKg:80,price:0};
 let selectedArticle="",remaining=0,stage="",revisionName="",rev=0,review=false,photo="",detail="Linkerstijl",orderRef="",refTitle="Kozijnofferte",delimiter=";",headers="Merk;Aantal;Breedte;Hoogte;Stuksprijs;Totaal",exportType="csv";
 const stamp=()=>new Date().toISOString();
 const textError=e=>e instanceof Error?e.message:String(e);
 const hash=async s=>Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",new TextEncoder().encode(s))),n=>n.toString(16).padStart(2,"0")).join("");
 onDestroy(()=>{disposed=true;worker?.terminate()});
 $: frames=$project.kozijnen;
 $: items=splitInstances(frames);
 $: k=frames.find(r=>r.id===picked)??frames[0];
 $: current=items.filter(i=>i.id===k?.id);
 $: unit=current.find(i=>i.key===key)??current[0];
 $: if(k&&k.id!==lastId){lastId=k.id;chooseFrame(k)}
 $: if(unit&&unit.key!==lastKey){lastKey=unit.key;chooseUnit(unit)}
 $: if(loaded&&k)parts=cache[k.id]??[];
 $: ordered=assemblyOrder(items,cfg.units);
 $: transport=attempt(()=>racks(ordered,cfg.rack),ordered,cfg.rack);
 $: cuts=attempt(()=>optimise(rows,cfg.stock,cfg.kerf,cfg.remnants),rows,cfg);
 $: machines=attempt(()=>capacity(frames,plan,cfg.machines),frames,plan,cfg);
 $: if(frames!==saved){saved=frames;load(frames)}
 $: totals=loaded&&frames===saved&&estimates.length===frames.length?costs(frames,estimates,cfg.units,cfg.opts):[];
 $: total=totals.reduce((s,r)=>s+r.total,0);
 $: actual=totals.reduce((s,r)=>s+r.actual,0);
 $: baseline=cfg.revisions[rev];
 $: prior=baseline?.lines.find(r=>r.id===k?.id);
 $: changes=baseline&&loaded?changeOrder(baseline.lines,totals.map(r=>({...r,design:cache["hash"+r.id]}))):[];
 $: leaves=parts.filter(p=>p.role==="Sash"||p.role==="DoorLeaf");
 $: obstacles=[obstacle,...moreObstacles];
 $: swingData=attempt(()=>swing({leaf:leafW,hinge,angle,obstacles,thickness}),leafW,hinge,angle,obstacles,thickness);
 $: matches=hardware(cfg.catalog,kind,leafW,leafH,weight,security);
 $: measured=renovation(dims);
 $: stored=cfg.fits[unit?.key];
 $: fit=unit&&stored?.geometry===geometryKey(unit)?stored:null;
 let inward=false,sweep=null,tilt=false;
 $: operation=k?handing(k,leafIndex):{};
 $: proposed=wallProposal(fit);
 $: signature=JSON.stringify([unit?.key,k?.id,cache["hash"+k?.id],leafIndex,hinge,angle,inward,tilt]);
 $: sweepBoxes=k&&leaves[leafIndex]?leafBoxes(leaves[leafIndex],leaves[leafIndex].cell??leafIndex,cache["geom"+k.id],hinge==="rechts"&&!tilt,leaves[leafIndex].role==="DoorLeaf"):[];
 async function testSwing(file){
  if(!file)return;
  const key=signature,spec=sweepSpec(unit,leaves[leafIndex],hinge==="rechts",angle,inward,tilt,sweepBoxes);
  sweep=null;
  const bytes=new Uint8Array(await file.arrayBuffer());
  const task=new Worker(new URL("../../lib/sweep3d.worker.js",import.meta.url),{type:"module"});worker=task;
  try{
   const data=await new Promise((resolve,reject)=>{
    task.onmessage=({data})=>data.error?reject(Error(data.error)):resolve(data);
    task.onerror=()=>reject(Error("3D-proef afgebroken"));
    task.postMessage({bytes,spec},[bytes.buffer]);
   });
   sweep={...data,key,file:file.name}
  }finally{task.terminate()}
 }
 async function useWall(){
  check();
  if(!confirm("Wand, negge en laagafstanden voor alle "+count(k)+" posities van "+k.mark+" vervangen?"))return;
  if(await commit([attachWall(k,proposed)]))message="Wandvoorstel toegepast. Controleer alle posities."
 }
 $: selectedFit=fit?.options?.find(o=>String(o.id)===String(fitChoice))??fit;
 $: gaps=measured&&k?[(measured.width-k.frame.outerWidth)/2,(measured.width-k.frame.outerWidth)/2,measured.height-k.frame.outerHeight,0]:selectedFit?.gaps;
 $: box=k&&gaps?openingBox(unit,gaps,k.frame.frameWidth):null;
 function openingBox(i,g,frameWidth){
  const scale=Math.min(360/(i.width+Math.abs(g[0])+Math.abs(g[1])),225/(i.height+Math.abs(g[2])+Math.abs(g[3])));
  const w=i.width*scale,h=i.height*scale,x=200-w/2,y=130-h/2;
  return {x,y,w,h,left:x-g[0]*scale,top:y-g[2]*scale,width:Math.max(0,w+(g[0]+g[1])*scale),height:Math.max(0,h+(g[2]+g[3])*scale),stroke:Math.max(1,Math.min(w/3,h/3,frameWidth*scale))};
 }
 function exportLayers(){
  const lines=items.flatMap(i=>{
   const a=cfg.fits[i.key];if(a?.geometry!==geometryKey(i))return [];
   return (a.options??[a]).map(o=>[i.mark,i.key,o.wall,o.wallName,o.layers?.map(l=>l.name+" "+l.mm).join(" / "),o.id,o.overlap,...o.gaps,
    cfg.units[i.key]?.opening?String(o.id)===cfg.units[i.key].opening?"Gekozen":"Alternatief":
    a.layered?a.active.includes(o.id)?"Meetellend":"Buiten diepte":a.shared?"Gelijke maat":o.linked?"IFC":"Kandidaat"]);
  });
  csv("wandlagen",["Merk","GUID","Wand","Naam","Materiaallagen mm","Sparing","Overlap mm","Links","Rechts","Boven","Onder","Status"],lines)
 }
 $: glassRows=rows.flatMap(({k,production})=>(production.glassList??[]).map(g=>({...g,k,n:g.quantity*count(k),spec:cfg.glass[k.id]})));

 function attempt(fn,...deps){try{return fn()}catch(e){return {error:textError(e)}}}
 function chooseFrame(a){
  const f=a.frame;leafIndex=0;tilt=false;inward=false;thickness=50;moreObstacles=[];obstacle={x:400,y:400,r:65};
  optsDraft=copy(cfg.opts[a.id]??{option:"",extra:0});
  passDraft=copy(cfg.passport[a.id]??{origin:"",certificate:"",epd:"",carbon:null});
  glassDraft=copy(cfg.glass[a.id]??{supplier:"",safety:"",confirmed:false});
  family=[a.mark+"-A",f.outerWidth,f.outerHeight,Math.round(a.placement.x+f.outerWidth+100),Math.round(a.placement.y),Math.round(a.placement.z)].join(";");
  const i=a.cells.findIndex(c=>["door","turn","turn_tilt"].includes(c.panelType));
  hinge=a.studio?.cells?.[i]?.hinge==="right"||a.cells[i]?.openingDirection==="right"?"rechts":"links";
  kind=a.cells[i]?.panelType==="door"?"deur":"raam";weight=0;angle=45;
  leafW=Math.round(f.outerWidth-2*f.frameWidth);leafH=Math.round(f.outerHeight-2*f.frameWidth);
  if(cache[a.id])measureLeaf(cache[a.id],a)
 }
 function measureLeaf(list,frame=k){
  const p=list.filter(p=>p.role==="Sash"||p.role==="DoorLeaf")[leafIndex];
  if(!p)return;
  const span=i=>{const values=p.path.map(q=>q[i]);return mm(Math.max(...values)-Math.min(...values))};
  const op=handing(frame,leafIndex);
  hinge=op.right?"rechts":"links";inward=op.inward;tilt=op.tilt;if(tilt)angle=15;
  leafW=span(0);leafH=span(1);thickness=mm(p.depth);kind=p.role==="Sash"?"raam":"deur"
 }
 function chooseUnit(i){
  unitsDraft=copy(cfg.units[i.key]??{house:"",face:"",mass:null,sequence:null,spent:0,checks:[]});
  dims=unitsDraft.dims??Array(8).fill(null);fitChoice=unitsDraft.opening??"";photo="";review=false;code="";note="";
 }
 async function load(list){
  const n=++request;loaded=false;fault="";
  if(!list.length)return;
  try{
   const [prod,prices,phases]=await Promise.all([invoke("get_production_data_project",{}),invoke("get_cost_estimate_project",{priceTableJson:priceTableJson($project?.priceTable,getSetting("price_table"))}),invoke("get_production_plan",{hoursPerDay:8,workers:1})]);
   const next={};
   if(prod.length!==list.length||prices.length!==list.length||phases.jobs.length!==list.length)throw Error("Projectdata verouderd");
   for(const a of list){
    if(n!==request||disposed)return;
    try{next["geom"+a.id]=await invoke("get_kozijn_geometry",{id:a.id})}catch{next["geom"+a.id]=null}
    next["hash"+a.id]=await hash(fingerprint(a));
    try{next[a.id]=JSON.parse(await invoke("preview_parts",{data:JSON.stringify(a)}))}catch{next[a.id]=[]}
   }
   if(n!==request||disposed)return;
   rows=list.map((k,i)=>({k,production:prod[i]}));plan=phases;estimates=prices;cache=next;loaded=true;
   measureLeaf(cache[k.id]);
   for(const p of phases.jobs.flatMap(job=>job.phases))cfg.machines[p.name]??={machine:p.name,hours:8};
  }catch(e){if(n===request)fault=textError(e)}
 }
 async function run(fn){
  if(busy)return;busy=true;message="";
  try{await fn()}catch(e){message=textError(e)}finally{busy=false}
 }
 function check(){
  if(disposed||start!==projectSaveToken().epoch||version!==($project.workshop?.version??0))throw Error("Project gewijzigd. Open Projectregie opnieuw.")
 }
 async function save(change=()=>{}){
  check();
  if(!Number.isFinite(cfg.threshold)||cfg.threshold<0)throw Error("Controleer de minimumvoeg bij Aansluiting");
  const next=copy($project.workshop??emptyWorkshop()),draft=copy(cfg);
  change(draft);next.operations=draft;next.version=version+1;
  await invoke("update_workshop",{projectId:$project.id,payload:JSON.stringify(next)});
  if(start!==projectSaveToken().epoch)return;
  version=next.version;cfg=draft;
  project.update(p=>({...p,workshop:next}));markDirty();message="Bijgewerkt. Bewaar ook het projectbestand."
 }
 function download(name,body,type="text/csv;charset=utf-8"){
  const link=document.createElement("a");link.href=URL.createObjectURL(new Blob([body],{type}));link.download=name;link.click();setTimeout(()=>URL.revokeObjectURL(link.href),30000)
 }
 function csv(name,columns,lines){download(name+".csv",scheduleCsv(columns,lines))}
 function prepareReplacement(){
  const {x,y,z,orientation}=unit.placement;
  const w=Math.floor(measured.width-2*cfg.threshold),dx=(unit.width-w)/2,rad=orientation*Math.PI/180;
  family=[k.mark+"-R",w,Math.floor(measured.height-2*cfg.threshold),Math.round(x+dx*Math.cos(rad)),Math.round(y+dx*Math.sin(rad)),Math.round(z+cfg.threshold)].join(";");
  tab=1
 }
 function saveUnit(extra={}){
  const data=copy({...unitsDraft,dims,opening:fitChoice,...extra});
  if(data.mass!=null&&data.mass<=0||data.spent<0)throw Error("Controleer massa en kosten");
  return save(c=>c.units[unit.key]=data).then(()=>{unitsDraft=data;photo="";review=false})
 }
 async function readIfc(file){
  if(!file)return;
  const bytes=new Uint8Array(await file.arrayBuffer());
  const digest=await sourceDigest(bytes);
  const task=new Worker(new URL("../../lib/openingFit.worker.js",import.meta.url),{type:"module"});worker=task;
  try{
   const result=await new Promise((resolve,reject)=>{
    task.onmessage=({data})=>data.error?reject(Error(data.error)):resolve(data.result);
    task.onerror=()=>reject(Error("IFC-geometrie onleesbaar"));
    task.postMessage({bytes,items},[bytes.buffer]);
   });
   await save(c=>{c.fits=result;c.model=file.name;c.modelDigest=digest;for(const u of Object.values(c.units))delete u.opening});
   fitChoice="";unitsDraft.opening="";
  }finally{task.terminate()}
 }
 async function create(){
  check();
  const variants=family.trim().split(/\r?\n/).map(line=>{
   const fields=line.split(";").map(v=>v.trim());
   if(fields.length!==6||fields.some(v=>!v))throw Error("Vul alle zes kolommen in");
   const [mark,w,h,x,y,z]=fields;return {mark,width:+w,height:+h,x:+x,y:+y,z:+z}
  });
  const ids=JSON.parse(await invoke("make_series",{source:k.id,data:JSON.stringify(variants)}));
  markDirty();await refreshProject();picked=ids[0];message=ids.length+" maatvarianten aangemaakt. Controleer beslag en aansluitingen."
 }
 function noteRevision(){
  if(!revisionName.trim())throw Error("Geef de revisie een naam");
  const snap={title:revisionName,time:stamp(),lines:totals.map(r=>({...r,design:cache["hash"+r.id],parts:cache[r.id]}))};
  return save(c=>c.revisions.unshift(snap)).then(()=>{rev=0;revisionName=""})
 }
 function offerLines(){
  if(!Number.isFinite(cfg.margin)||cfg.margin<0||totals.some(r=>!cache[r.id]?.length||r.unit<0))throw Error("Controleer bedragen en tekeningen");
  return totals.map(r=>{const unit=mm(r.unit*(100+cfg.margin)/100);const k=frames.find(a=>a.id===r.id),spec=[k.interior?"Binnen":"Buiten",k.frame.colorOutside,k.frame.colorInside,k.cells.map(c=>[c.panelType,c.openingDirection,c.glazing?.glassType].filter(Boolean).join(" ")).join(" / ")].join(" · ");return {...r,spec,parts:cache[r.id],unit,total:mm(unit*r.qty),option:cfg.opts[r.id]?.option??""}})
 }
 async function quote(){
  const ref=crypto.randomUUID(),lines=offerLines(),doc=quoteDocument($project.projectInfo.name,refTitle,ref,lines,cfg.company?.company??"");
  await save(c=>c.quotes.unshift({ref,time:stamp(),title:refTitle,amount:mm(lines.reduce((s,r)=>s+r.total,0)),lines:lines.map(({parts,...r})=>({...r,design:cache["hash"+r.id]}))}));
  download("offerte-"+ref+".html",doc,"text/html;charset=utf-8")
 }
 async function readReply(file){
  if(!file||file.size>16000)throw Error("Kies een klein reactiebestand");
  const raw=await file.text(),ref=JSON.parse(raw).ref;
  if(!cfg.quotes.some(q=>q.ref===ref))throw Error("Onbekend offertenummer");
  const answer=response(raw,ref);
  await save(c=>{const q=c.quotes.find(q=>q.ref===ref);(q.responses??=[]).push(answer)})
 }
 function exchange(){
  const titles=headers.split(";").map(t=>t.trim()),keys=["mark","qty","width","height","unit","total"];
  if(titles.length!==6||titles.some(t=>!t)||new Set(titles).size!==6)throw Error("Geef zes unieke kolomnamen op");
  const lines=offerLines().map(r=>Object.fromEntries(keys.map(key=>[key,r[key]])));
  if(exportType==="csv")download("order.csv",erp(lines,keys.map((key,i)=>({key,title:titles[i]})),delimiter));
  else download("order.json",JSON.stringify(lines.map(r=>Object.fromEntries(keys.map((key,i)=>[titles[i],r[key]]))),null,2),"application/json")
 }
 async function attach(file){
  if(!file||file.size>10e6||!/^image\/(png|jpeg|webp)$/.test(file.type))throw Error("Kies JPG, PNG of WebP tot 10 MB");
  const img=await createImageBitmap(file),canvas=document.createElement("canvas"),ratio=Math.min(1,960/Math.max(img.width,img.height));
  canvas.width=img.width*ratio;canvas.height=img.height*ratio;canvas.getContext("2d").drawImage(img,0,0,canvas.width,canvas.height);img.close();photo=canvas.toDataURL("image/jpeg",.76)
 }
 async function bcf(){
  if(!description.trim())throw Error("Geef een opmerking");
  await invoke("create_bcf_topic",{title:k.mark+" · "+detail,description:description+"\nIFC / OFS "+unit.key+" · "+k.id});
  markDirty();await refreshProject();description="";message="BCF-punt aangemaakt"
 }
 let bridge=null,follow=false,querying=false,restoreList=[];
 async function listRecovery(){restoreList=await snapshots()}
 async function syncSelection(send){
  if(querying||!bridge)return;
  querying=true;
  try{
   const express=send?Object.keys(bridge.children).filter(id=>bridge.children[id]===unit.key).map(Number):null;
   const id=await invoke("bim_selection",{file:bridge.path.split(/[\\/]/).pop(),express});
   if(!send&&id&&!disposed){
    const row=items.find(a=>a.key===bridge.children[id]);
    if(row){picked=row.id;key=row.key}
   }
  }finally{querying=false}
 }
 const timer=setInterval(()=>{if(follow&&!busy&&tab===9&&!disposed)syncSelection(false).catch(e=>{follow=false;message=String(e)})},1500);
 onDestroy(()=>clearInterval(timer));
 async function link(){
  const file=await invoke("send_to_bim",{projectId:$project.id});
  bridge=file;message="Toegevoegd aan Open BIM Suite · "+file.path
 }
</script>
<div class="ops">
<header><strong>Projectregie</strong>
<select aria-label="Merk" value={k?.id} on:change={e=>{picked=e.currentTarget.value;key=""}}>
 {#each frames as a}<option value={a.id}>{a.mark} · {a.name}</option>{/each}
</select>
<select aria-label="Positie" value={unit?.key} on:change={e=>key=e.currentTarget.value}>
 {#each current as i,j}<option value={i.key}>{j+1} / {current.length} · {i.level||k.mark} · {i.key.slice(-6)}</option>{/each}
</select>
{#if k}<button on:click={()=>run(async()=>{await selectKozijn(k.id);activeWorkspaceView.set("editor")})}>2D-editor</button>{/if}
</header>
<nav>{#each tabs as t,i}<button disabled={busy} class:on={tab===i} on:click={()=>{tab=i;message=""}}>{t}</button>{/each}</nav>
{#if busy||message}<p role="status">{busy?"Bezig met verwerken…":message}</p>{/if}
{#if !k}<p>Maak een kozijn aan of open een project.</p>
<button on:click={()=>run(listRecovery)}>Lokale herstelkopieën tonen</button>
{#each restoreList as b}<p>{new Date(b.key).toLocaleString("nl-NL")} · {b.name} · {b.frames} merken
<button on:click={()=>download("herstel-"+b.key+".ifcx",snapshotLayer(b.json),"application/json")}>Herstelbestand</button></p>{/each}
{:else if fault}<p role="alert">{fault}</p>
{:else if !loaded}<p>Onderdelen en prijzen berekenen…</p>
{:else}
<fieldset disabled={busy}>
<div class="stats"><b>{k.mark} · {unit.width} × {unit.height} mm</b><span>{frames.length} merken · {items.length} posities</span><span>Raming {money(total)} excl. btw</span></div>
{#if tab===0}
{#if cfg.model}<OpeningReview {items} {frames} {cfg} {check} {run} {csv}/>{/if}
<div class="grid"><article>
<h3>Sparing en wand · {cfg.model??"kies het bronmodel"}</h3>
<input type="file" accept=".ifc" aria-label="Sparingen" on:change={e=>{const f=e.currentTarget.files[0];if(f)run(()=>readIfc(f))}}/>
<p>Vergelijk met het IFC-bestand in hetzelfde coördinatenstelsel. Maten betreffen de rechthoekige begrenzing. De diepte van een sparingsvolume kan afwijken van de wanddikte.</p>
{#if stored&&!fit}<p>Maat of positie gewijzigd. Lees het IFC-bestand opnieuw in.</p>{/if}
{#if fit}
<p>{fit.layered?"Aansluitende sparingen over de volle kozijndiepte":fit.shared?"Gelijke voegmaten bij meerdere sparingen":fit.issue??(fit.linked?"IFC-koppeling":"Geometrische kandidaat")}</p>
{#if fit.options?.length}<select aria-label="Sparing" bind:value={fitChoice}><option value="">{fit.layered?"Kleinste voeg per zijde":fit.shared?"Gelijke maten gebruiken":"Kies wand"}</option>{#each fit.options as o}<option value={String(o.id)}>Wand #{o.wall} · sparing #{o.id} · {o.gaps.join(" / ")} mm</option>{/each}</select>
{#if fit.layered}<p>De gecombineerde maat gebruikt alleen sparingen die de kozijndiepte raken. Controleer de laagmaten vóór vrijgave.</p>{/if}
<table aria-label="Wandlagen"><thead><tr><th>Wand</th><th>Overlap</th><th>Links</th><th>Rechts</th><th>Boven</th><th>Onder</th></tr></thead>
<tbody>{#each fit.options as o}
<tr class:chosen={fitChoice?String(o.id)===String(fitChoice):fit.active?.includes(o.id)}>
<td><button on:click={()=>fitChoice=String(o.id)}>#{o.wall??"?"}</button></td><td>{o.overlap??"—"} mm</td>
{#each o.gaps as g}<td>{g}</td>{/each}</tr>
{#if o.wallName}<tr><td colspan="6" style="overflow-wrap:anywhere">{o.wallName}</td></tr>{/if}
{/each}</tbody></table>
{/if}
{/if}
{#if selectedFit?.layers?.length}
<h3>Materiaallagen · wand #{selectedFit.wall}</h3>
{#each selectedFit.layers as l}<p>{l.name} · {l.mm} mm</p>{/each}
<p>Opbouw {mm(selectedFit.layers.reduce((n,l)=>n+l.mm,0))} mm volgens IFC · sparingsvolume {selectedFit.depth} mm</p>
{/if}
{#if gaps&&box}
<svg class="detail" viewBox="-80 -65 560 390">
 <rect x="-15" y="-10" width="430" height="280" fill="#ccc5b4"/>
 <rect x={box.left} y={box.top} width={box.width} height={box.height} fill="#fff"/>
 <rect x={box.x+box.stroke/2} y={box.y+box.stroke/2} width={box.w-box.stroke} height={box.h-box.stroke} fill="#bcdae6" stroke="#996236" stroke-width={box.stroke}/>
 {#each gaps as gap,j}<text x={[-40,440,200,200][j]} y={[135,135,-17,292][j]} text-anchor="middle" fill={(!Number.isFinite(cfg.threshold)||gap<cfg.threshold)?"#b42318":"#164e43"}>{gap} mm</text>{/each}
</svg>
<p>Principe buitenaanzicht · {measured?"inmeting, gecentreerd op de onderkant":"IFC"} · {gaps.some(g=>!Number.isFinite(cfg.threshold)||g<cfg.threshold)?"voeg controleren":"binnen gekozen minimum"}</p>
{:else}<p>Geen betrouwbare voegmaten voor deze positie.</p>{/if}
<label>Gewenste minimumvoeg in mm <input type="number" min="0" bind:value={cfg.threshold}/></label>
<button on:click={()=>csv("sparingen",["Merk","GUID","Sparing","Wand","Links","Rechts","Boven","Onder","Status"],items.map(i=>{const a=cfg.fits[i.key]?.geometry===geometryKey(i)?cfg.fits[i.key]:null,o=a?.options?.find(v=>String(v.id)===cfg.units[i.key]?.opening)??a;return [i.mark,i.key,o?.id??o?.active?.join(" / "),o?.wall??o?.options?.filter(v=>o.active?.includes(v.id)).map(v=>v.wall).join(" / "),...(o?.gaps??["","","",""]),!o?.gaps?"Onzeker":o.gaps.some(g=>!Number.isFinite(cfg.threshold)||g<cfg.threshold)?o.layered?"Laagminimum controleren":"Controle":o.layered?"Laagminimum":o.shared?"Gelijke voegmaten":"Vergelijking"]}))}>Sparingen-CSV</button>
<button on:click={exportLayers}>Wandlagen-CSV</button>
</article><article>
<h3>Renovatie · inmeting in mm</h3>
{#each ["Breedte boven","Breedte midden","Breedte onder","Hoogte links","Hoogte midden","Hoogte rechts","Diagonaal ↘","Diagonaal ↗"] as label,i}
<label>{label}<input type="number" min="1" bind:value={dims[i]}/></label>
{/each}
{#if measured}<p>Minimum {measured.width} × {measured.height} mm · spreiding {measured.diffW} / {measured.diffH} mm · verschil diagonalen {measured.diagonal} mm</p>
<button disabled={!Number.isFinite(cfg.threshold)||cfg.threshold<0} on:click={prepareReplacement}>Vervangingsmaat voorbereiden</button>{/if}
<button on:click={()=>run(()=>saveUnit())}>Inmeting en sparing bewaren</button>
{#if proposed}
<h3>Wandvoorstel uit sparingsdieptes</h3>
<p>Buitenblad {proposed.wall.outerLeafMm} · spouw {proposed.wall.cavityMm} incl. isolatie {proposed.wall.insulationMm} · binnenblad {proposed.wall.innerLeafMm} · negge {proposed.wall.neggeMm} mm.</p>
<p>Controleer de werkelijke materiaalgrenzen. Sparingsvolumes kunnen doorlopen buiten de wand.</p>
<button on:click={()=>run(useWall)}>Wandvoorstel toepassen op merk</button>{/if}
<h3>Aansluitdetail</h3>
<select aria-label="Detailzijde" bind:value={side}>{#each ["Links","Rechts","Boven","Onder"] as label,i}<option value={i}>{label}</option>{/each}</select>
{#if tab===0}
{@const view=attempt(()=>drawing(k,side,$allProfiles,gaps?.[side]),k,side,$allProfiles,gaps)}
{#if view.error}<p>{view.error}</p>{:else}<img style="width:100%;max-height:300px;background:#fff" src={view} alt="Profiel en wandaansluiting"/>{/if}
{/if}
<p>Principe met de ingestelde wandopbouw en negge. Ingevoerde laagafstanden gaan voor op de gemeten voeg. Controleer negatieve voegen apart.</p>
<p>Profiel {k.frame.profile?.name} · diepte {unit.depth} mm · wand #{selectedFit?.wall??"—"}</p>
{#if selectedFit?.depth}<p>Sparingsvolume {selectedFit.depth} mm · voorzijde {selectedFit.front} mm · achterzijde {selectedFit.back} mm</p>{/if}
<button on:click={()=>run(async()=>{await selectKozijn(k.id);activeWorkspaceView.set("profiles")})}>Wand en voegen uitwerken</button>
</article></div>
{:else if tab===1}
<article><h3>Maatvarianten van {k.mark}</h3>
<p>Voeg per regel een nieuw merk toe. Vul merk, breedte, hoogte, X, Y en Z in mm in, gescheiden door puntkomma’s. De varianten krijgen een eigen identiteit en nemen de vakverhoudingen en profielen over. Gebruik een rechthoekig, rond of getoogd raster zonder roeden of sierwerk. Controleer posities en beslag. De bron blijft behouden.</p>
<textarea aria-label="Maatvarianten" rows="5" bind:value={family}></textarea>
<button on:click={()=>run(create)}>Varianten aanmaken</button>
{#each frames.filter(a=>a.studio?.familyParent) as a}<p>{frames.find(parent=>parent.id===a.studio.familyParent)?.mark??"Bron verwijderd"} → {a.mark} · {a.frame.outerWidth} × {a.frame.outerHeight}</p>{/each}
</article>
{:else if tab===2}
<div class="grid"><article>
<h3>Materiaalstudie · {leaves.length?"vleugel "+(leafIndex+1):"vast model"}</h3>
{#if leaves.length>1}<select aria-label="Vleugel" value={leafIndex} on:change={e=>{leafIndex=Number(e.currentTarget.value);measureLeaf(parts);weight=0;angle=0}}>
{#each leaves as l,i}<option value={i}>{l.role==="Sash"?"Raam":"Deur"} {i+1} · {mm(l.depth)} mm</option>{/each}</select>{/if}
{#if parts.length}<MaterialScene {tilt} {inward} frame={k.frame} {parts} {angle} {hinge} {wood} {leafIndex}/>{:else}Contour ontbreekt{/if}
<label><input type="checkbox" bind:checked={wood}/> Houtnerf als afwerking</label>
<label>Draaihoek {angle}° <input type="range" min="0" max={tilt?45:170} bind:value={angle}/></label>
<select aria-label="Scharnierkant" bind:value={hinge}><option>links</option><option>rechts</option></select>
<p>{tilt?"Kiepproef rond de onderzijde.":"Draaiproef rond een verticale as."} Bij vast glas blijft het model gesloten.</p>
{#if operation.unknown&&leaves.length}<p>De bron geeft geen volledige openingsrichting. Controleer de gekozen proefstand.</p>{/if}
{#if operation.supported&&!operation.tilt&&leaves.length}<label><input type="checkbox" bind:checked={tilt} on:change={()=>angle=15}/> Kiepstand onderzoeken</label>{/if}
{#if leaves.length&&operation.supported}
<h3>3D-draaiproef tegen IFC</h3>
<label><input type="checkbox" bind:checked={inward}/> Naar binnen</label>
<p>Kies het bronmodel op dezelfde positie. De proef vergelijkt het rechthoekige vleugelvolume met gebouwvlakken in stappen van maximaal 0,5°. Extra marge dekt tussenstanden af en kan vroeg waarschuwen. Uitstekend beslag telt mee; andere vleugels test je bij Draaiproeven.</p>
<input aria-label="IFC-draaiproef" type="file" accept=".ifc" on:change={e=>{const f=e.currentTarget.files[0];e.currentTarget.value="";run(()=>testSwing(f))}}/>
{#if sweep?.key===signature}
<p>{sweep.file} · {sweep.tested} gebouwelementen · {sweep.excluded} brononderdelen uitgesloten. De proef wijzigt de draairichting in het project niet.</p>
{#if !sweep.excluded}<p>Geen gekoppelde bronpositie gevonden. Controleer op contact met de eigen brongeometrie.</p>{/if}
{#each sweep.trials as trial}
<h4>{trial.inward?"Naar binnen":"Naar buiten"} · {trial.hits.length} mogelijke raakvlakken</h4>
{#each trial.hits as hit}<p>Vanaf {mm(hit.angle)}° · #{hit.id} {hit.name??hit.guid}</p>
{:else}<p>Geen contact gevonden in het geteste bereik tot {angle}°.</p>{/each}
{/each}
<button on:click={()=>csv("draaiproef",["Merk","Positie","Vleugel","Scharnierkant","Richting","Proefhoek","Element","GUID","Naam","Vroegste mogelijke raakstand"],sweep.trials.flatMap(t=>(t.hits.length?t.hits:[null]).map(h=>[k.mark,unit.key,leafIndex+1,hinge,t.inward?"Binnen":"Buiten",angle,h?.id??"",h?.guid??"",h?.name??(h?"":"Geen contact gevonden"),h?mm(h.angle):""]))) }>Beide richtingen naar CSV</button>
{/if}{/if}
</article><article>
<h3>Draaicirkel en obstakel · mm</h3>{#if tilt}<p>De onderstaande 2D-rekenproef geldt uitsluitend voor zijwaarts draaien.</p>{/if}
<label>Vleugelbreedte<input type="number" bind:value={leafW}/></label><label>Hoogte<input type="number" bind:value={leafH}/></label>
<label>Bladdikte<input type="number" min="1" bind:value={thickness}/></label>
<p>Meet X vanaf de linkerzijde van de gesloten vleugel en Y in de openingsrichting. Het model draait om de halve bladdikte. Handmatige maatwijzigingen gelden voor de draaiproef in bovenaanzicht.</p>
<label>Obstakel X<input type="number" bind:value={obstacle.x}/></label>
<label>Y<input type="number" bind:value={obstacle.y}/></label>
<label>Straal<input min="0" type="number" bind:value={obstacle.r}/></label>
{#each moreObstacles as o,i}
<h4>Obstakel {i+2}</h4>
<label>X<input type="number" bind:value={o.x}/></label><label>Y<input type="number" bind:value={o.y}/></label>
<label>Straal<input min="0" type="number" bind:value={o.r}/></label>
<button on:click={()=>moreObstacles=moreObstacles.filter((_,j)=>i!==j)}>Verwijder obstakel {i+2}</button>
{/each}
<button on:click={()=>moreObstacles=[...moreObstacles,{x:200,y:300,r:40}]}>Obstakel toevoegen</button>
{#if swingData.error}<p>{swingData.error}</p>{:else}
<svg class="arc" viewBox={[-leafW*.7,-100,leafW*2.4,leafW*1.35+100].join(" ")}>
 <path d={"M0 0H"+leafW} stroke="#98abb4" stroke-width="24"/>
 <path d={"M"+swingData.origin+" 0L"+swingData.end.join(" ")} stroke="#085d65" stroke-width={thickness} stroke-linecap="round"/>
 {#each obstacles as o,i}
 <circle cx={o.x} cy={o.y} r={o.r} fill={swingData.clashes.includes(o)?"#c03224":"#da992e"}/>
 <text x={o.x} y={o.y} text-anchor="middle" fill="#121619" font-size="44">{i+1}</text>
 {/each}
</svg>
<p>{swingData.clashes.length?"Botsing met obstakel "+obstacles.flatMap((o,i)=>swingData.clashes.includes(o)?[i+1]:[]).join(", "):"Vrij van opgegeven obstakels"} · rekenblad {thickness} mm dik, bovenaanzicht</p>{/if}
<h3>Beslagselectie</h3><label>Vereiste klasse volgens bron<input bind:value={security}/></label>
<select bind:value={kind}><option>deur</option><option>raam</option></select>
<label>Vleugelmassa kg<input type="number" min="0" bind:value={weight}/></label>
{#each matches as m}<p>{m.name} · {m.source} · {money(m.price)}</p>{:else}<p>Geen passende reeks. Vul massa en leveranciersgrenzen in.</p>{/each}
<details><summary>Beslagreeks registreren</summary>
<label>Klasse<input bind:value={fixture.security}/></label><label>Artikel<input bind:value={fixture.name}/></label><label>Bron / revisie<input bind:value={fixture.source}/></label>
{#each [["minW","Min. breedte"],["maxW","Max. breedte"],["minH","Min. hoogte"],["maxH","Max. hoogte"],["maxKg","Max. kg"],["price","Prijs"]] as field}
<label>{field[1]}<input type="number" bind:value={fixture[field[0]]}/></label>{/each}
<button disabled={!fixture.name||!fixture.source} on:click={()=>run(()=>save(c=>c.catalog.push({...fixture,kind})))}>Reeks bewaren</button>
</details>
</article></div>
{:else if tab===3}
<div class="grid"><article><h3>Montagepositie · {unit.key}</h3>
<label>Woning<input bind:value={unitsDraft.house}/></label><label>Gevel<input bind:value={unitsDraft.face}/></label>
<label>Volgnummer<input type="number" bind:value={unitsDraft.sequence}/></label>
<label>Werkelijke massa kg<input type="number" bind:value={unitsDraft.mass}/></label>
<label>Werkelijke kosten €<input type="number" bind:value={unitsDraft.spent}/></label>
<button on:click={()=>run(()=>saveUnit())}>Positie bewaren</button>
</article><article><h3>Transportbok · proefindeling</h3>
{#each [["width","Breedte"],["height","Hoogte"],["depth","Laaddiepte"],["spacing","Tussenruimte"],["kg","Draagvermogen kg"]] as field}
<label>{field[1]}<input type="number" bind:value={cfg.rack[field[0]]}/></label>{/each}
<p>Op basis van buitenmaten en opgegeven massa. Controleer ondersteuning, zwaartepunt en borging apart.</p>
{#if transport.error}{transport.error}{:else}
{#each transport.result as rack}<p>Bok {rack.nr} · {rack.used} mm · {mm(rack.mass)} kg · laden in volgorde {rack.load.map(i=>i.mark).join(" → ")}</p>{/each}
<p>{transport.hold.length} buiten de indeling.</p>
{#each transport.hold as a}<p>{a.mark} · {a.key} · {rackIssues(a,cfg.rack).join(" / ")}</p>{/each}
<button on:click={()=>csv("laadlijst",["Bok","Laden","Merk","GUID","kg"],transport.result.flatMap(b=>b.load.map((i,n)=>[b.nr,n+1,i.mark,i.key,i.mass])))}>Laadlijst</button>{/if}
</article></div>
<article><h3>Montagevolgorde en pakbon</h3><button on:click={()=>csv("pakbon",["Positie","Woning","Gevel","Bouwlaag","Merk","GUID","Breedte","Hoogte","kg"],ordered.map((i,n)=>[n+1,i.house,i.face,i.level,i.mark,i.key,i.width,i.height,i.mass]))}>Pakbon-CSV</button>
{#each ordered as i,n}<p>{n+1} · {i.house??"—"} / {i.face??"—"} · {i.level} · {i.mark} · {i.width} × {i.height} · {i.mass??"?"} kg</p>{/each}</article>
{:else if tab===4}
<article><h3>Revisie en meer- en minderwerk</h3>
<input placeholder="Revisienaam" bind:value={revisionName}/><button on:click={()=>run(noteRevision)}>Revisie vastleggen</button>
{#if baseline}<select aria-label="Revisie" bind:value={rev}>{#each cfg.revisions as r,i}<option value={i}>{r.title} · {r.time.slice(0,10)}</option>{/each}</select>
<p>Verschil kostprijs {money(changes.reduce((s,r)=>s+r.delta,0))} · oude contour rood, huidige contour groen</p>

<svg class="detail" viewBox={[-20,-20,Math.max(unit.width,prior?.width??0)+40,Math.max(unit.height,prior?.height??0)+40].join(" ")}>
{#each prior?.parts??[] as part}<path d={partPath(part,path)} stroke="#cc4738" stroke-width="12" fill="none"/>{/each}
{#each parts as part}<path d={partPath(part,path)} stroke="#14685b" stroke-width="6" fill="none"/>{/each}
</svg>
<button on:click={()=>csv("verschillen",["Merk","Status","Was","Nu","Verschil"],changes.map(r=>[r.mark,r.change,r.was,r.now,r.delta]))}>Verschillen downloaden</button>
{#each changes as r}<p>{r.mark} · {r.change} · {money(r.was)} → {money(r.now)} · {money(r.delta)}</p>{/each}{/if}</article>
{:else if tab===5}
<div class="grid"><article><h3>Zaagvoorstel · rechte stukken</h3>
<label>Handelslengte mm<input type="number" bind:value={cfg.stock}/></label>
<label>Zaagsnede mm<input type="number" bind:value={cfg.kerf}/></label>
{#if cuts.error}{cuts.error}{:else}
<select aria-label="Artikel" bind:value={selectedArticle}><option value="">Reststuk kiezen</option>{#each cuts.articles as article}<option>{article}</option>{/each}</select>
<label>Restlengte mm<input type="number" bind:value={remaining}/></label>
<button disabled={!selectedArticle||!(remaining>0)} on:click={()=>run(()=>save(c=>c.remnants.push({article:selectedArticle,length:remaining})))}>Reststuk toevoegen</button>
{#each cfg.remnants as r,i}<p>{r.article} · {r.length} mm <button on:click={()=>run(()=>save(c=>c.remnants.splice(i,1)))}>Verwijderen</button></p>{/each}
<p>{cuts.bars.length} staven · {cuts.hold.length} regels buiten voorstel. Controleer materiaal en verbindingen vóór zagen.</p>
<button on:click={()=>csv("zaagvoorstel",["Staaf","Profiel","Bron","Lengte","Stukken","Rest"],cuts.bars.map((r,i)=>[i+1,r.article,r.reused?"Rest":"Nieuw",r.length,r.cuts.map(p=>p.code+" "+p.length).join(" / "),mm(r.remaining)]))}>Zaagvoorstel</button>
{#each cuts.bars.slice(0,20) as r}<p>{r.article} · {r.cuts.map(p=>p.length).join(" + ")} · rest {mm(r.remaining)} mm</p>{/each}{/if}
</article><article><h3>Capaciteit per bewerkingsfase</h3>
<p>Stel machine of ploeg en beschikbare uren per dag in. Gelijke namen delen de capaciteit.</p>
{#each Object.keys(cfg.machines) as name}
<p>{name}</p><input aria-label={"Machine "+name} bind:value={cfg.machines[name].machine}/><input aria-label={"Uren "+name} type="number" min=".1" bind:value={cfg.machines[name].hours}/>
{/each}
<button on:click={()=>run(()=>save())}>Planning bewaren</button>
{#if machines.error}{machines.error}{:else}{#each machines as cell}<p>{cell.name} · {mm(cell.hours)} uur · {cell.days} werkdagen</p>{/each}{/if}
</article></div>
<article><h3>Glasbestelling · {k.mark}</h3>
<label>Leverancier<input bind:value={glassDraft.supplier}/></label><label>Glasopbouw en veiligheid<input bind:value={glassDraft.safety}/></label>
<label><input type="checkbox" bind:checked={glassDraft.confirmed}/> Specificatie gecontroleerd</label>
{#if glassDraft.confirmed&&glassDraft.design&&glassDraft.design!==cache["hash"+k.id]}<p>Ontwerp gewijzigd. Controleer de glasopbouw opnieuw.</p>{/if}
<button on:click={()=>run(()=>save(c=>c.glass[k.id]={...copy(glassDraft),design:cache["hash"+k.id]}))}>Specificatie bewaren</button>
<button on:click={()=>csv("glasaanvraag",["Leverancier","Merk","Code","Breedte","Hoogte","Aantal","Type","Dikte","Contour (mm, JSON)","Veiligheid","Status"],glassRows.map(g=>[g.spec?.supplier,g.k.mark,g.pieceId,g.widthMm,g.heightMm,g.n,g.glassType,g.thicknessMm,g.cutContour?JSON.stringify(g.cutContour):"",g.spec?.safety,g.productionIssue||(!g.spec?.confirmed||g.spec.design!==cache["hash"+g.k.id]||!g.spec?.supplier||!g.spec?.safety||g.productionReady===false||g.k.recoveredFromIfc?"Controle":"Concept")]))}>Conceptaanvraag alle merken</button>
{#each glassRows.filter(g=>g.k.id===k.id) as g}<p>{g.pieceId} · {g.n}× {g.widthMm} × {g.heightMm} mm · {g.glassType} {g.productionIssue??""}</p>{/each}</article>
{:else if tab===6}
<div class="grid"><article><h3>Kwaliteitscontrole · {unit.key}</h3>
<label>Naam controleur<input bind:value={code}/></label>
<label>Bevinding<input bind:value={note}/></label>
<input aria-label="Controlefoto" type="file" accept="image/png,image/jpeg,image/webp" on:change={e=>{const f=e.currentTarget.files[0];if(f)run(()=>attach(f))}}/>
<label><input type="checkbox" bind:checked={review}/> Visueel akkoord</label>
<p>Persoonlijke verklaring met naam en tijdstip. De foto wordt verkleind in het project opgeslagen.</p>
<button disabled={!code.trim()||!note.trim()} on:click={()=>run(()=>saveUnit({checks:[...(unitsDraft.checks??[]),{by:code,time:stamp(),note,review,photo,design:cache["hash"+k.id]}]}))}>Ondertekenen en bewaren</button>
{#each unitsDraft.checks??[] as r}<p>{r.time.slice(0,16)} · {r.by} · {r.review?"Akkoord":"Afwijking"} · {r.note} {r.design!==cache["hash"+k.id]?"· ontwerp gewijzigd":""}</p>
{#if r.photo?.startsWith("data:image/jpeg;base64,")}<img alt="Controlefoto" src={r.photo}/>{/if}{/each}
</article><article><h3>Materiaalpaspoort · {k.mark}</h3>
<p>{k.frame.profile?.name} · {k.frame.colorOutside}</p>
<label>Herkomst<input bind:value={passDraft.origin}/></label><label>Certificaat en partij<input bind:value={passDraft.certificate}/></label><label>Milieuverklaring / EPD<input bind:value={passDraft.epd}/></label>
<label>kg CO₂e per exemplaar<input type="number" bind:value={passDraft.carbon}/></label>
<button on:click={()=>run(()=>save(c=>c.passport[k.id]=copy(passDraft)))}>Paspoort bewaren</button>
<button on:click={()=>csv("materiaalpaspoort",["Merk","Artikel","Aantal","Herkomst","Partij","EPD","kg CO2e totaal"],frames.map(a=>{const r=cfg.passport[a.id];return [a.mark,a.frame.profile?.name,count(a),r?.origin,r?.certificate,r?.epd,r?.carbon==null?"":r.carbon*count(a)]}))}>Projectpaspoort</button>
</article></div>
{:else if tab===7}
<div class="grid"><article><h3>Offerte met aanzichten</h3>
<label>Offertetitel<input bind:value={refTitle}/></label>
<label>Optie voor {k.mark}<input bind:value={optsDraft.option}/></label>
<label>Meerkosten per stuk<input type="number" bind:value={optsDraft.extra}/></label>
<label>Opslag project %<input type="number" min="0" bind:value={cfg.margin}/></label>
<button on:click={()=>run(()=>save(c=>c.opts[k.id]=copy(optsDraft)))}>Optie en opslag bewaren</button>
<p>Controleer de standaardraming. Het klantbestand bevat aanzichten, gekozen opties en verkoopbedragen exclusief btw. Deel het zelf met de klant.</p>
<button on:click={()=>run(quote)}>Klantbestand maken</button>
<label>Reactie inlezen<input type="file" accept=".json" on:change={e=>{const f=e.currentTarget.files[0];if(f)run(()=>readReply(f))}}/></label>
{#each cfg.quotes as q}<p>{q.title} · {q.time.slice(0,10)} · {money(q.amount)} · {q.ref}</p>
{#each q.responses??[] as a}<p>{a.name} · {a.decision} · {a.note} · identiteit zelf verifiëren</p>{/each}{/each}
</article><article><h3>Leveranciers vergelijken · {k.mark}</h3>
<label>Leverancier<input bind:value={bid.supplier}/></label>
<label>Prijs per stuk<input type="number" bind:value={bid.price}/></label>
<label>Vracht<input type="number" bind:value={bid.freight}/></label>
<button disabled={!offers([bid],count(k)).length} on:click={()=>run(()=>save(c=>c.suppliers.push({...bid,id:k.id})))}>Prijs toevoegen</button>
{#each offers(cfg.suppliers.filter(r=>r.id===k.id),count(k)) as b}<p>{b.supplier} · {count(k)} × {money(b.price)} + {money(b.freight)} = {money(b.total)}</p>{/each}
</article></div>
{:else if tab===8}
<article><h3>Projectresultaat</h3>
<label>Begroting €<input type="number" bind:value={cfg.budget}/></label>
<button on:click={()=>run(()=>save())}>Begroting bewaren</button>
<p>Standaardraming {money(total)} · geboekt {money(actual)} · resterend budget {money(cfg.budget-actual)} · uren {mm(totals.reduce((s,r)=>s+r.hours,0))}</p>
<p>Laatste controle akkoord op actuele uitvoering voor {items.filter(i=>{const r=cfg.units[i.key]?.checks?.at(-1);return r?.review&&r.design===cache["hash"+i.id]}).length} van {items.length} posities.</p>
<table><thead><tr><th>Merk</th><th>Aantal</th><th>Raming</th><th>Geboekt</th><th>Uren</th></tr></thead><tbody>
{#each totals as r}<tr><td>{r.mark}</td><td>{r.qty}</td><td>{money(r.total)}</td><td>{money(r.actual)}</td><td>{r.hours}</td></tr>{/each}
</tbody></table>
<h3>ERP-uitwisseling · conceptorder</h3>
<p>Stem de veldnamen en de importindeling af met je ERP-beheerder. Volgorde is merk, aantal, breedte, hoogte, verkoopprijs en totaal.</p>
<input class="wide" aria-label="Kolomnamen" bind:value={headers}/>
<select bind:value={exportType}><option value="csv">CSV</option><option value="json">JSON</option></select>
<select aria-label="Scheidingsteken" bind:value={delimiter}><option value=";">Puntkomma</option><option value=",">Komma</option></select>
<button on:click={()=>run(exchange)}>Order downloaden</button></article>
{:else if tab===11}
<MotionDesk {frames} {items} {cache} {cfg} {run} {save} {check} {download} {csv} show={async r=>{picked=r.id;key=r.key;tab=2;await tick();leafIndex=r.index;measureLeaf(cache[r.id],k);hinge=r.spec?.right?"rechts":"links";inward=!!r.spec?.inward;tilt=!!r.spec?.tilt;angle=r.spec?.angle??0}}/>
{:else if tab===10}
<OrderDesk {frames} {k} {unit} {items} {cfg} {cache} {rows} {totals} {plan} {transport} {save} {run} {csv} {download} {check} {money} bind:picked bind:key/>
{:else}
<article><h3>Open BIM Suite</h3>
<p>Start de desktopviewer. Elke overdracht schrijft een nieuwe IFC in Downloads en voegt die toe naast de geopende modellen. Verwijder vorige kopieën in de viewer als je dubbele geometrie ziet.</p>
<button disabled={!isTauri} on:click={()=>run(link)}>Kozijnmodel toevoegen aan Open BIM Suite</button>
{#if bridge}<button on:click={()=>run(()=>syncSelection(true))}>Selecteer positie in viewer</button>
<label><input type="checkbox" bind:checked={follow}/> Volg selectie uit de viewer op dit tabblad</label>{/if}
<h3>BCF-opmerking bij {k.mark} · {unit.key}</h3>
<label>Detail<input bind:value={detail}/></label>
<textarea placeholder="Omschrijf de afwijking" bind:value={description}></textarea>
<button disabled={!isTauri} on:click={()=>run(bcf)}>BCF-punt toevoegen</button>
<button on:click={()=>activeWorkspaceView.set("bcf")}>BCF-overzicht</button>
{#if !isTauri}<p>Voor de koppeling en BCF is de desktopversie vereist.</p>{/if}
</article>
{/if}
</fieldset>
{/if}
</div>
<style>
.ops{flex:1;min-width:0;height:100%;overflow:auto;background:var(--oa-docbar);color:var(--text-primary);padding:16px;box-sizing:border-box;font:13px/1.5 system-ui}
tr.chosen{color:var(--amber);font-weight:bold}
header,nav,.stats{display:flex;align-items:center;gap:6px;flex-wrap:wrap;margin-bottom:12px}
strong{font-size:18px;margin-right:10px}fieldset{border:none;margin:0;padding:0;min-width:0}
.stats{justify-content:space-between;border-left:4px solid var(--amber);padding:10px;background:var(--bg-surface)}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(420px,100%),1fr));gap:12px}
article{background:var(--bg-surface);border:1px solid var(--border-color);border-radius:6px;padding:16px;overflow:auto;margin-bottom:12px}
input,button,select,textarea{font:inherit;color:inherit;background:var(--bg-surface);border:1px solid var(--border-color);padding:7px;border-radius:4px;box-sizing:border-box;max-width:100%;margin:2px}
select{max-width:min(420px,100%)}label{display:flex;align-items:center;gap:6px;justify-content:space-between;flex-wrap:wrap}
textarea,.wide{width:100%}input[type=number]{width:105px}h3{margin:0 0 12px;font-size:16px}
button,select{cursor:pointer}button:disabled{opacity:.55}button:hover,.on{border-color:var(--amber);box-shadow:inset 0 -2px var(--amber)}
svg{width:100%;height:265px;background:#f4f4ef;border-radius:4px}
img{max-width:100%;max-height:240px}p{overflow-wrap:anywhere}
table{width:100%;border-collapse:collapse;font-variant-numeric:tabular-nums}th,td{text-align:left;padding:7px;border-bottom:1px solid var(--border-color)}
[role=status]{border-left:3px solid var(--amber);padding:8px}
</style>