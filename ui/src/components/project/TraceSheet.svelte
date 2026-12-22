<script>
 import {partPath} from "../../lib/partPaths.js";
 import {onDestroy} from "svelte";
 import {commit} from "../../lib/editFrames.js";
 import {invoke} from "../../lib/tauri.js";
 import {contourIssues} from "../../lib/contourDesk.js";
 import {fills,lateral} from "../../lib/scanLayout.js";
 import {scanRows,variantsFromScan} from "../../lib/scanFrames.js";
 import {project,markDirty,refreshProject} from "../../stores/project.js";
 import {editScan} from "../../lib/scanEdit.js";
 import ScanEdit from "./ScanEdit.svelte";
 import BookIndex from "./BookIndex.svelte";
 import {pathData} from "../../lib/orderControl.js";
 import {ifcScene} from "../../lib/ifcSession.js";
 let overlay=false;
 $: originalIfc=$ifcScene?.projectId===$project?.id?$ifcScene?.rows?.find(r=>r.guid===unit.key):null;
 export let cache,unit,csv,k,run,check,frames,save,cfg;
 let filename="",fileVersion=0;
 async function show(n,ratio){
  page=n;await sheet();
  if(ratio>0){
   const p=await pdf.getPage(n);
   corners=false;
   reference=Math.round(ratio*p.getViewport({scale:1}).width*25.4/72);
   pts=[[0,0],[width,0]]
  }
 }
 function updateBar(i,j,value){
  found[i].analysis=editScan(found[i],{move:j,pos:value})
 }
 let corners=false,clean=false,measuredWidth=1200,measuredHeight=1500,original,revision=0;
 function restore(){
  if(!original)return;
  width=canvas.width=original.width;height=canvas.height=original.height;
  canvas.getContext("2d").putImageData(original,0,0);
  original=null
 }
 function switchMode(){reset();corners=!corners}
 let worker,found=[],automatic=false,threshold=165,searched=false,dead=false;
 $: chosen=found.filter(v=>v.selected);
 function discard(){revision++;restore();found=[];searched=false;automatic=false}
 function toggle(index){found[index].selected=!found[index].selected}
 async function scan(){
  check();
  const token=++revision;
  const crop=corners?{points:pts,width:measuredWidth,height:measuredHeight}:null;
  if(corners&&pts.length!==4)throw Error("Kies vier hoeken");
  if(!corners&&(pts.length<2||Math.hypot(pts[0][0]-pts[1][0],pts[0][1]-pts[1][1])<10||!Number.isFinite(scale)||scale<=0))throw Error("Kies twee meetpunten op minstens tien beeldpixels afstand en vul de werkelijke maat in.");
  const task=new Worker(new URL("../../lib/scanFrames.worker.js",import.meta.url),{type:"module"});
  worker=task;
  try{
   const image=canvas.getContext("2d").getImageData(0,0,width,height);
   const result=await new Promise((resolve,reject)=>{
    task.onmessage=({data})=>data.error?reject(Error(data.error)):resolve(data);
    task.onerror=()=>reject(Error("Lijnherkenning is afgebroken"));
    task.postMessage({image,scale,threshold,clean,crop},crop?[]:[image.data.buffer])
   });
   check();if(dead||token!==revision)return;
   found=scanRows(result.boxes,result.scale,k,$project.kozijnen);
   if(crop){
    original=image;
    const rect=result.image;
    width=canvas.width=rect.width;height=canvas.height=rect.height;
    canvas.getContext("2d").putImageData(new ImageData(rect.data,width,height),0,0);
    Object.assign(found[0],{width:crop.width,height:crop.height,selected:true})
   }
   automatic=!!found.length;searched=true
  }finally{task.terminate()}
 }
 async function adopt(b){
  check();
  const draft=structuredClone(k),f=draft.frame;
  if(f.outerWidth!==b.width||f.outerHeight!==b.height)throw Error("Kies eerst een merk met dezelfde buitenmaat");
  if(b.shape.shapeType==="round"&&b.width!==b.height)throw Error("Een cirkel vereist gelijke maten");
  f.shape=b.shape.points?{shapeType:"polygon",polygonPoints:b.shape.points.map(([x,y])=>[x*b.width,y*b.height])}:b.shape;
  const parts=JSON.parse(await invoke("preview_parts",{data:JSON.stringify(draft)})),issues=contourIssues(draft,parts);
  check();if(issues.length)throw Error(issues[0]);
  draft.studio??={};draft.studio.scanReview=true;
  if(confirm("Alleen de buitenvorm van "+k.mark+" vervangen?"))await commit([draft])
 }
 async function create(){
  check();
  if(k.frame.shape.shapeType!=="rectangular")throw Error("Kies een rechthoekig rasterkozijn als basis");
  if(found.some(b=>b.selected&&b.shape&&!b.rectangular))throw Error("Controleer eerst de bijzondere buitenvorm");
  const variants=variantsFromScan(found);
  if(!confirm(variants.length+" nieuwe merken aanmaken met de gekozen indeling en profielen van "+k.mark+"? Controleer daarna glas, beslag en plaatsing."))return;
  await invoke("make_series",{source:k.id,data:JSON.stringify(variants)});
  if(dead)return;
  markDirty();await refreshProject()
 }
 let canvas,pdf,page=1,width=1200,height=800,pts=[],reference=1000,kind="L",pending=[],drawn=false;
 onDestroy(()=>{dead=true;worker?.terminate();pdf?.destroy()});
 async function sheet(){
  drawn=false;reset();
  const p=await pdf.getPage(page),v=p.getViewport({scale:1}),vp=p.getViewport({scale:Math.min(3,3500/Math.max(v.width,v.height))});
  width=canvas.width=Math.ceil(vp.width);height=canvas.height=Math.ceil(vp.height);
  await p.render({canvasContext:canvas.getContext("2d"),viewport:vp}).promise;
  reset();drawn=true
 }
 function reset(){pts=[];pending=[];discard()}
 async function file(f){
  if(!f)return;
  filename=f.name;fileVersion++;pdf?.destroy();pdf=null;reset();page=1;drawn=false;
  if(f.size>80000000)throw Error("Kies een bestand tot 80 MB");
  if(/\.pdf$/i.test(f.name)){
   const api=await import("pdfjs-dist"),url=await import("pdfjs-dist/build/pdf.worker.min.mjs?url");
   api.GlobalWorkerOptions.workerSrc=url.default;
   pdf=await api.getDocument({data:new Uint8Array(await f.arrayBuffer()),isEvalSupported:false}).promise;await sheet()
  }else{
   const img=await createImageBitmap(f),ratio=Math.min(1,3500/Math.max(img.width,img.height));
   width=canvas.width=Math.round(img.width*ratio);height=canvas.height=Math.round(img.height*ratio);
   canvas.getContext("2d").drawImage(img,0,0,width,height);img.close();drawn=true
  }
 }
 function point(e){
  const r=e.currentTarget.getBoundingClientRect(),p=[(e.clientX-r.left)*width/r.width,(e.clientY-r.top)*height/r.height];
  if(automatic){
   const index=found.findIndex(b=>p[0]>=b.x&&p[0]<=b.x+b.w&&p[1]>=b.y&&p[1]<=b.y+b.h);
   if(index>=0)toggle(index);
   return
  }
  if(corners){if(pts.length<4)pts=[...pts,p];return}
  if(pts.length<3||kind==="L"){pts=[...pts,p];return}
  pending=[...pending,p];const n=kind==="C"?3:2;
  if(pending.length<n)return;
  const a=pts.at(-1),[b,c,d]=pending;
  const curve=Array.from({length:24},(_,j)=>{
   const t=(j+1)/24,u=1-t;
   return [0,1].map(i=>d?u**3*a[i]+3*u*u*t*b[i]+3*u*t*t*c[i]+t**3*d[i]:u*u*a[i]+2*u*t*b[i]+t*t*c[i])
  });
  pts=[...pts,...curve];pending=[]
 }
 $: shape=corners?[]:pts.slice(2);
 $: scale=pts.length>1?reference/Math.hypot(pts[0][0]-pts[1][0],pts[0][1]-pts[1][1]):0;
 $: xs=shape.map(p=>p[0]);$: ys=shape.map(p=>p[1]);
 $: w=(Math.max(...xs)-Math.min(...xs))*scale;
 $: h=(Math.max(...ys)-Math.min(...ys))*scale;
 async function apply(){
  check();
  if(pending.length||shape.length<3||!(w>0&&h>0)||Math.abs(w-k.frame.outerWidth)>2||Math.abs(h-k.frame.outerHeight)>2)throw Error("Maak eerst een merk met de gemeten buitenmaat (tolerantie 2 mm)");
  const draft=structuredClone(k);
  draft.studio??={};draft.studio.scanReview=true;
  draft.frame.shape={shapeType:"polygon",polygonPoints:shape.map(([x,y])=>[(x-Math.min(...xs))*scale*k.frame.outerWidth/w,(y-Math.min(...ys))*scale*k.frame.outerHeight/h])};
  const parts=JSON.parse(await invoke("preview_parts",{data:JSON.stringify(draft)})),issues=contourIssues(draft,parts);
  check();if(issues.length)throw Error(issues[0]);
  if(confirm("Vervang de buitencontour van "+draft.mark+"? Controleer daarna elk vak."))await commit([draft])
 }
</script>
<article><h3>Gevel overtrekken · {k.mark}</h3>
<input type="file" accept=".pdf,.png,.jpg,.jpeg" on:change={e=>{const f=e.currentTarget.files[0];run(()=>file(f))}}/>
{#if pdf}<input type="number" min="1" max={pdf.numPages} bind:value={page}/><button on:click={()=>run(sheet)}>Pagina tonen</button>{/if}
{#key fileVersion}{#if canvas&&filename}<BookIndex {csv} {pdf} {canvas} {frames} {save} {run} {cfg} {show} {filename}/>{/if}{/key}
{#if drawn}<button on:click={switchMode}>{corners?"Hele pagina meten":"Vier hoeken aanwijzen"}</button>{/if}
{#if corners}
<p>Klik op de buitenhoeken van één kozijn, vanaf linksboven met de klok mee. Vul de maten van de tekening in. Dit corrigeert perspectief en werkt ook bij verschillende schalen op één blad.</p>
<label>Breedte mm<input type="number" bind:value={measuredWidth} on:input={discard}/></label>
<label>Hoogte mm<input type="number" bind:value={measuredHeight} on:input={discard}/></label>
<button on:click={reset}>Opnieuw</button>
<button on:click={()=>{discard();pts=pts.slice(0,-1)}}>Laatste hoek wissen</button>
{:else}
<p>Klik eerst twee eindpunten van een bekende maat. Teken daarna de buitencontour in volgorde. Een boog vraagt een stuurpunt en eindpunt, een kubische curve twee stuurpunten en het eindpunt. De laatste lijn sluit automatisch.</p>
<label>Referentie mm<input type="number" min="1" bind:value={reference} on:input={discard}/></label>
<select bind:value={kind} on:change={()=>pending=[]}><option value="L">Lijn</option><option value="Q">Kwadratische boog</option><option value="C">Kubische Bézier</option></select>
<button on:click={reset}>Opnieuw</button>
<button on:click={()=>{discard();pending=[];pts=pts.slice(0,-1)}}>Laatste punt wissen</button>
{#if shape.length>1}<b>{Math.round(w)} × {Math.round(h)} mm</b>{/if}
<button disabled={shape.length<3||!!pending.length} on:click={()=>run(apply)}>Contour op maat overnemen</button>
{/if}
{#if drawn}
<section>
<h4>Rechthoekige kozijnen herkennen</h4>
{#if !corners}<p>Gebruik een recht gevelaanzicht. Kies twee referentiepunten en zoek horizontale en verticale lijnen. Ook een kader of tabel kan worden gevonden.</p>{/if}
<label><input type="checkbox" bind:checked={clean} on:change={discard}/>Scanruis verminderen</label>
<label>Lijndrempel <input type="range" min="40" max="245" bind:value={threshold} on:input={discard}/> {threshold}</label>
<button disabled={corners?pts.length!==4||!!original:pts.length<2} on:click={()=>run(scan)}>{corners?"Uitsnede herkennen":"Kaders zoeken"}</button>
{#if searched&&!found.length}<p>Geen gesloten kaders gevonden. Pas de lijndrempel aan of trek de contour handmatig over.</p>{/if}
{#if automatic}
{#if corners}<button on:click={reset}>Terug naar blad</button>{:else}<button on:click={discard}>Handmatig overtrekken</button>{/if}
<p>{found.length} voorstellen · {chosen.length} gekozen. Klik op een kader of vink de regel aan. Alle maten en posities zijn in mm.</p>
{/if}
</section>{/if}
<div><canvas bind:this={canvas}></canvas>
{#if drawn}<button class="trace" aria-label="Meetpunten" on:click={point}>
<svg viewBox={"0 0 "+width+" "+height}>
{#each found as b,i}
<rect x={b.x} y={b.y} width={b.w} height={b.h} fill={b.selected?"#00896755":"#f5a40022"} stroke={b.selected?"#006e55":"#cf7500"} stroke-width="3" vector-effect="non-scaling-stroke"/>
{#if overlay&&b.selected}
<svg x={b.x} y={b.y} width={b.w} height={b.h} viewBox={"0 0 "+Math.max(k.frame.outerWidth,originalIfc?.width??0)+" "+Math.max(k.frame.outerHeight,originalIfc?.height??0)} preserveAspectRatio="xMidYMid meet">
{#if originalIfc}
<g stroke="#e54229" stroke-width="8" fill="none">
<rect width={originalIfc.width} height={originalIfc.height}/>
{#each originalIfc.m?.columns??[] as x}<line x1={x} x2={x} y1="0" y2={originalIfc.height}/>{/each}
{#each originalIfc.m?.rows??[] as y}<line x1="0" x2={originalIfc.width} y1={y} y2={y}/>{/each}
</g>{/if}
{#each cache[k.id]??[] as p}<path d={partPath(p,pathData)} fill="none" stroke="#009ecc" vector-effect="non-scaling-stroke"/>{/each}
</svg>
{/if}
{#if b.selected&&b.useScan}
 {#each b.analysis.bars as bar}
 <line x1={bar.x} y1={bar.y} x2={bar.x+bar.w} y2={bar.y+bar.h} stroke="#ff7010" stroke-width="3"/>
 {/each}
 {#each b.analysis.cells as c,j}
 <text x={c.x+c.w/2} y={c.y+c.h/2} font-size={Math.min(c.h*.22,width*.018)} text-anchor="middle" fill="#004563" stroke="white" stroke-width="3" paint-order="stroke">V{j+1}</text>
 {/each}
{/if}
<text x={b.x+3} y={b.y+Math.min(b.h*.35,width*.028)} font-size={Math.min(b.h*.32,width*.025)} fill="#142f3e" stroke="white" stroke-width="2" paint-order="stroke">{i+1}</text>
{/each}
{#if !original}
<polyline points={(corners?pts:pts.slice(0,2)).join(" ")} stroke="#ed451a" stroke-width="3" fill="none"/>
<polygon points={shape.join(" ")} stroke="#007998" stroke-width="3" fill="#33abCC33"/>
{#each [...pts,...pending] as p}<circle cx={p[0]} cy={p[1]} r="4" fill="#f58900"/>{/each}
{/if}
</svg></button>{/if}</div>
<label><input type="checkbox" bind:checked={overlay}/>Blauw · {k.mark} op geselecteerde kaders · {originalIfc?"rood · IFC-maat en raster":"open IFC-selectie voor bronraster"} · passend geschaald, geen meetbewijs · {unit.key}</label>
{#if automatic}
<p>Voorstel naast {k.mark} op dezelfde gevellijn. De basis levert de profielen. Controleer het buitenaanzicht per vak. Zonder duidelijk symbool stellen we vast glas voor. Een hoog draaivak aan de onderzijde wordt als mogelijke deur voorgesteld. Controleer of dit een deur of raam is. Doorgetrokken lijnen staan voor naar buiten draaien, stippellijnen voor naar binnen. Controleer de buitenmaten en de absolute X-, Y- en Z-positie voor je de merken aanmaakt.</p>
<section class="results"><table><thead><tr><th>Nr.</th><th>Merk</th><th>Breedte</th><th>Hoogte</th><th>X</th><th>Y</th><th>Z</th></tr></thead>
<tbody>{#each found as b,i}
<tr><td><label><input type="checkbox" bind:checked={b.selected}/>{i+1}</label></td>
<td><input aria-label={"Scanmerk "+(i+1)} bind:value={b.mark}/></td>
{#each ["width","height","px","py","pz"] as field}<td><input aria-label={field+" "+(i+1)} type="number" step="1" bind:value={b[field]}/></td>{/each}
</tr>{/each}</tbody></table></section>
<button on:click={()=>found=found.map(b=>({...b,selected:true}))}>Alle kaders selecteren</button>
{#each found as b,i}
{#if b.selected}
<fieldset><legend>{i+1} · {b.mark}</legend>
{#if b.shape}
<p>Buitenvorm · {b.shape.shapeType==="arched"?"Toog "+b.shape.archHeight+" mm":b.shape.shapeType==="round"?"Rond":"Vrije contour"}</p>
<button on:click={()=>run(()=>adopt(b))}>Vorm op {k.mark} toepassen</button>
<label><input type="checkbox" bind:checked={b.rectangular}/>Toch een rechthoekig merk aanmaken</label>
{/if}
{#if b.analysis}
<label><input type="checkbox" bind:checked={b.useScan}/>Gevonden vakindeling gebruiken · {b.analysis.cells.length} {b.analysis.cells.length===1?"vak":"vakken"}</label>
{#if b.useScan}
<ScanEdit bind:row={found[i]}/>
{#if b.analysis.bars.length}<p>Hartmaten in mm vanaf de buitenrand. Versleep lijnen in de vakverdeling of vul hartmaten in.</p>{/if}
{#each b.analysis.bars as bar,nIndex}
<label>{bar.vertical?"Tussenstijl vanaf links":"Tussendorpel vanaf boven"} <input type="number" step="1" aria-label={"Hartmaat "+(i+1)+"."+(nIndex+1)} value={bar.pos} on:change={e=>{const el=e.currentTarget,n=el.valueAsNumber;el.value=String(bar.pos);run(()=>updateBar(i,nIndex,n))}}/></label>
{/each}
{#each b.analysis.cells as c,j}
<div>V{j+1}
<select aria-label={"Vaktype "+(i+1)+"."+(j+1)} bind:value={c.kind}><option value="" disabled>Kies vaktype</option>{#each Object.entries(fills) as [id,label]}<option value={id}>{label}</option>{/each}</select>
{#if lateral(c.kind)}<select aria-label={"Scharnieren "+(i+1)+"."+(j+1)} bind:value={c.hinge}><option value="">Kies kant</option><option value="links">Scharnieren links</option><option value="rechts">Scharnieren rechts</option></select>{/if}
{#if c.kind&&c.kind!=="glas"}<select aria-label={"Richting "+(i+1)+"."+(j+1)} bind:value={c.sense}><option value="">Kies richting</option><option value="binnen">Naar binnen</option><option value="buiten">Naar buiten</option></select>{/if}
<small>{c.reason}</small></div>
{/each}
{/if}
{:else}{b.issue}{/if}
{#if !b.useScan}Vakindeling overnemen van {k.mark}{/if}
</fieldset>
{/if}
{/each}
<button disabled={!chosen.length||chosen.length>100} on:click={()=>run(create)}>Gekozen merken aanmaken</button>
{/if}</article>
<style>fieldset{border:1px solid var(--border-color);margin:10px 0;min-width:0}fieldset input[type=number]{width:85px}.results{overflow:auto;max-height:300px}td input:not([type=checkbox]){width:85px;box-sizing:border-box}th{text-align:left}button:disabled{opacity:.55}div{position:relative}canvas,svg{width:100%;display:block}.trace{position:absolute;inset:0;cursor:crosshair;background:transparent;border:none;padding:0;margin:0}input,button,select{background:var(--bg-surface);color:inherit;border:1px solid var(--border-color);border-radius:4px;padding:8px;margin:6px}</style>
