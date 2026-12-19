<script>
 import {onDestroy} from "svelte";
 import {indexPage,pdfTokens,compareSchedule} from "../../lib/bookIndex.js";
 export let pdf,canvas,frames,run,save,show,cfg,filename;
 let edited=null;
 let pages=[],progress="",query="",ocr=false,reader,stop=false,dead=false;
 onDestroy(()=>{dead=stop=true;reader?.terminate()});
 async function recognise(image){
  if(!reader){
   const {createWorker}=await import("tesseract.js");
   const dir=new URL("ocr/",document.baseURI).href;
   reader=await createWorker("nld",1,{workerBlobURL:false,workerPath:dir+"worker.min.js",corePath:dir+"tesseract-core-lstm.wasm.js",langPath:dir.slice(0,-1),cacheMethod:"none",errorHandler:()=>{}});
   if(dead){await reader.terminate();throw Error("Afgebroken")}
   await reader.setParameters({tessedit_pageseg_mode:"11"})
  }
  const {data}=await reader.recognize(image,{}, {blocks:true,text:true});
  return (data.blocks??[]).flatMap(b=>b.paragraphs.flatMap(p=>p.lines.flatMap(l=>l.words.map(w=>({x:w.bbox.x0,y:w.bbox.y1,h:w.bbox.y1-w.bbox.y0,text:w.text})))));
 }
 async function index(){
  stop=false;pages=[];edited=null;
  try{
   for(let n=1;n<=(pdf?.numPages||1)&&!stop;n++){
    progress="Blad "+n+" van "+(pdf?.numPages||1);
    const p=pdf?await pdf.getPage(n):null;
    let tokens=p?pdfTokens(p,(await p.getTextContent()).items):[];
    const scan=!tokens.length||ocr;
    if(scan){
     progress+=" · OCR";
     const c=p?document.createElement("canvas"):canvas;
     if(p){
      const size=p.getViewport({scale:1}),viewport=p.getViewport({scale:Math.min(4,3200/Math.max(size.width,size.height))});
      c.width=Math.ceil(viewport.width);c.height=Math.ceil(viewport.height);
      await p.render({canvasContext:c.getContext("2d"),viewport}).promise
     }
     tokens=await recognise(c)
    }
    if(dead||stop)return;
    pages=[...pages,indexPage(tokens,n,scan?"OCR":"PDF")]
   }
  }finally{progress="";if(reader){await reader.terminate();reader=null}}
 }
 $: rows=pages.flatMap(p=>p.rows).map((row,idx)=>({...row,idx,match:compareSchedule(row,frames)}));
 function revise(){
  const target=pages.flatMap(p=>p.rows)[edited.idx];
  if(!edited.mark.trim()||![edited.width,edited.height,edited.qty].every(n=>Number.isSafeInteger(n)&&n>0)||Math.min(edited.width,edited.height)<200||Math.max(edited.width,edited.height)>12000)throw Error("Controleer merk, gehele maten en aantal");
  const original=target.original??{...target};
  Object.assign(target,{mark:edited.mark.trim(),width:edited.width,height:edited.height,qty:edited.qty,view:edited.view,source:"Gecontroleerd",original});
  pages=[...pages];edited=null
 }
 $: needle=query.trim().toLowerCase();
 async function link(){
  const links=rows.filter(r=>!r.match.issues.length&&rows.filter(s=>s.match.id===r.match.id).length===1);
  if(!links.length)throw Error("Geen unieke overeenkomsten");
  await save(c=>{c.sheetLinks??={};for(const r of links)c.sheetLinks[r.match.id]={file:filename,mark:r.mark,width:r.width,height:r.height,qty:r.qty,page:r.page,guids:r.match.guids,source:r.source,original:r.original}})
 }
</script>
<details open><summary>Bladen en merken vergelijken met IFC</summary>
<label><input type="checkbox" bind:checked={ocr}/>Ook tekstlagen via lokale OCR lezen</label>
<button disabled={!!progress} on:click={()=>run(index)}>Bladen doorzoeken</button>
{#if progress}{progress}<button on:click={()=>stop=true}>Stoppen</button>{/if}
{#if pages.length}
<p>{pages.length} {pages.length===1?"blad":"bladen"} · {rows.length} regels · {rows.filter(r=>!r.match.issues.length).length} overeenkomsten. Score op merk, maten (±2 mm), aantal, aanzicht en tekstbron. Controleer de legenda.</p>
{#if edited}
<p>Lees de bronregel na en bevestig het aanzicht. De oorspronkelijke lezing blijft bij de koppeling bewaard.</p>
<label>Merk<input bind:value={edited.mark}/></label>
<label>Breedte<input type="number" bind:value={edited.width}/></label>
<label>Hoogte<input type="number" bind:value={edited.height}/></label>
<label>Aantal<input type="number" bind:value={edited.qty}/></label>
<select aria-label="Aanzicht" bind:value={edited.view}><option>Buiten</option><option>Binnen</option><option>Onbekend</option><option>Gemengd</option></select>
<button on:click={()=>run(revise)}>Bronregel bevestigen</button><button on:click={()=>edited=null}>Annuleren</button>
{/if}
<input placeholder="Zoek tekst of merk" bind:value={query}/>
{#each pages.filter(p=>p.text.toLowerCase().includes(needle)) as p}
<details><summary>Blad {p.page} · {p.view} {p.scale?"1 op "+p.scale:""} · {p.rows.length} regels</summary>{#if pdf}<button on:click={()=>run(()=>show(p.page))}>Toon blad {p.page}</button>
{#if p.scale}<button on:click={()=>run(()=>show(p.page,p.scale))}>Schaal 1 op {p.scale} gebruiken voor dit hele blad</button>{/if}{/if}<pre>{p.text}</pre></details>
{/each}
{#if rows.length}
<div><table><thead><tr><th>Blad</th><th>Merk</th><th>mm</th><th>St.</th><th>Project</th><th>Δ B/H</th><th>Score</th><th>Controle</th></tr></thead>
<tbody>{#each rows.filter(r=>r.mark.toLowerCase().includes(needle)||r.annotation.toLowerCase().includes(needle)) as r}
<tr class:issue={r.match.issues.length}><td>{r.page}</td><td><button on:click={()=>edited={...r}}>{r.mark}</button>{r.source}</td><td>{r.width} × {r.height}</td><td>{r.qty??"?"}</td><td title={r.match.guids?.join(", ")}>{r.match.name??"—"} ({r.match.qty??"—"})</td><td>{r.match.dx??"—"} / {r.match.dy??"—"}</td><td>{r.match.score}/100</td><td>{r.match.issues.join(", ")||"Gelijk"} {cfg.sheetLinks?.[r.match.id]?.file===filename&&!r.match.issues.length&&cfg.sheetLinks[r.match.id].page===r.page&&JSON.stringify(cfg.sheetLinks[r.match.id].guids)===JSON.stringify(r.match.guids)?"· gekoppeld":""}</td></tr>
{/each}</tbody></table></div>
<button disabled={!!progress||!!needle} on:click={()=>run(link)}>Unieke overeenkomsten koppelen aan IFC-posities</button>
{/if}{/if}</details>
<style>div,pre{overflow:auto;max-height:300px}pre{white-space:pre-wrap}td,th{padding:5px;text-align:left;border-bottom:1px solid var(--border-color)}.issue{background:#db840524}button,input,select{color:inherit;background:var(--bg-surface);border:1px solid var(--border-color);padding:6px;margin:5px}summary{cursor:pointer;padding:6px}</style>