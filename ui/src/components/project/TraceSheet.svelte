<script>
 import {onDestroy} from "svelte";
 import {commit} from "../../lib/editFrames.js";
 import {invoke} from "../../lib/tauri.js";
 import {contourIssues} from "../../lib/contourDesk.js";
 export let k,run,check;
 let canvas,pdf,page=1,width=1200,height=800,pts=[],reference=1000,kind="L",pending=[],drawn=false;
 onDestroy(()=>pdf?.destroy());
 async function sheet(){
  const p=await pdf.getPage(page),v=p.getViewport({scale:1}),vp=p.getViewport({scale:Math.min(3,3500/Math.max(v.width,v.height))});
  width=canvas.width=Math.ceil(vp.width);height=canvas.height=Math.ceil(vp.height);
  await p.render({canvasContext:canvas.getContext("2d"),viewport:vp}).promise;
  reset();drawn=true
 }
 function reset(){pts=[];pending=[]}
 async function file(f){
  if(!f)return;
  pdf?.destroy();pdf=null;reset();page=1;drawn=false;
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
 $: shape=pts.slice(2);
 $: scale=pts.length>1?reference/Math.hypot(pts[0][0]-pts[1][0],pts[0][1]-pts[1][1]):0;
 $: xs=shape.map(p=>p[0]);$: ys=shape.map(p=>p[1]);
 $: w=(Math.max(...xs)-Math.min(...xs))*scale;
 $: h=(Math.max(...ys)-Math.min(...ys))*scale;
 async function apply(){
  check();
  if(pending.length||shape.length<3||!(w>0&&h>0)||Math.abs(w-k.frame.outerWidth)>2||Math.abs(h-k.frame.outerHeight)>2)throw Error("Maak eerst een merk met de gemeten buitenmaat (tolerantie 2 mm)");
  const draft=structuredClone(k);
  draft.frame.shape={shapeType:"polygon",polygonPoints:shape.map(([x,y])=>[(x-Math.min(...xs))*scale*k.frame.outerWidth/w,(y-Math.min(...ys))*scale*k.frame.outerHeight/h])};
  const parts=JSON.parse(await invoke("preview_parts",{data:JSON.stringify(draft)})),issues=contourIssues(draft,parts);
  check();if(issues.length)throw Error(issues[0]);
  if(confirm("Vervang de buitencontour van "+draft.mark+"? Controleer daarna elk vak."))await commit([draft])
 }
</script>
<article><h3>Gevel overtrekken · {k.mark}</h3>
<input type="file" accept=".pdf,.png,.jpg,.jpeg" on:change={e=>{const f=e.currentTarget.files[0];run(()=>file(f))}}/>
{#if pdf}<input type="number" min="1" max={pdf.numPages} bind:value={page}/><button on:click={()=>run(sheet)}>Pagina tonen</button>{/if}
<p>Klik eerst twee eindpunten van een bekende maat. Teken daarna de buitencontour in volgorde. Een boog vraagt een stuurpunt en eindpunt, een kubische curve twee stuurpunten en het eindpunt. De laatste lijn sluit automatisch.</p>
<label>Referentie mm<input type="number" bind:value={reference}/></label>
<select bind:value={kind} on:change={()=>pending=[]}><option value="L">Lijn</option><option value="Q">Kwadratische boog</option><option value="C">Kubische Bézier</option></select>
<button on:click={reset}>Opnieuw</button>
<button on:click={()=>{pending=[];pts=pts.slice(0,-1)}}>Laatste punt wissen</button>
{#if shape.length>1}<b>{Math.round(w)} × {Math.round(h)} mm</b>{/if}
<button disabled={shape.length<3||!!pending.length} on:click={()=>run(apply)}>Contour op maat overnemen</button>
<div><canvas bind:this={canvas} {width} {height}></canvas>
{#if drawn}<button class="trace" aria-label="Meetpunten" on:click={point}>
<svg viewBox={"0 0 "+width+" "+height}>
<polyline points={pts.slice(0,2).join(" ")} stroke="#ed451a" stroke-width="3" fill="none"/>
<polygon points={shape.join(" ")} stroke="#007998" stroke-width="3" fill="#33abCC33"/>
{#each [...pts,...pending] as p}<circle cx={p[0]} cy={p[1]} r="4" fill="#f58900"/>{/each}
</svg></button>{/if}</div></article>
<style>div{position:relative}canvas,svg{width:100%;display:block}.trace{position:absolute;inset:0;cursor:crosshair;background:transparent;border:none;padding:0;margin:0}input,button,select{background:var(--bg-surface);color:inherit;border:1px solid var(--border-color);border-radius:4px;padding:8px;margin:6px}</style>
