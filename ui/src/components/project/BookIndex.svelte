<script>
 import {onDestroy} from "svelte";
 import {reconcile,recoverChoices,fitsSheet} from "../../lib/scheduleLinks.js";
 import {indexPage,pdfTokens} from "../../lib/bookIndex.js";
 export let csv,pdf,canvas,frames,run,save,show,cfg,filename;
 let edited=null,choices={},onlyIssues=false,complete=false;
 function toggle(i,id){
  const before=choices[i]??[];
  choices={...choices,[i]:before.includes(id)?before.filter(v=>v!==id):[...before,id]}
 }
 function report(){
  csv("bladcontrole",["Blad","Bronmerk","Aantal","Projectmerk","Posities","Keuze","Controle"],[
   ...review.results.map(({row,match,frame,picked,manual,issues})=>[row.page,row.mark,row.qty,frame?.mark??match.name??"",picked.join(" "),manual?"Handmatig":"Automatisch",issues.join(" · ")||"Passend"]),
   ...review.unmatched.map(k=>["","","",k.mark,"","","Geen volledige koppeling"])
  ])
 }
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
  stop=false;pages=[];edited=null;choices={};complete=false;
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
   if(!stop&&!dead){
    choices=recoverChoices(numbered(pages),cfg.sheetLinks,filename);
    complete=true
   }
  }finally{progress="";if(reader){await reader.terminate();reader=null}}
 }
 const numbered=book=>book.flatMap(p=>p.rows).map((row,idx)=>({...row,idx}));
 $: rows=numbered(pages);
 $: review=reconcile(rows,frames,choices,filename);
 function revise(){
  const target=pages.flatMap(p=>p.rows)[edited.idx];
  if(!edited.mark.trim()||![edited.width,edited.height,edited.qty].every(n=>Number.isSafeInteger(n)&&n>0)||Math.min(edited.width,edited.height)<200||Math.max(edited.width,edited.height)>12000)throw Error("Controleer merk, gehele maten en aantal");
  const original=target.original??{...target};
  Object.assign(target,{mark:edited.mark.trim(),width:edited.width,height:edited.height,qty:edited.qty,view:edited.view,source:"Gecontroleerd",original});
  choices={...choices,[edited.idx]:[]};pages=[...pages];edited=null
 }
 $: needle=query.trim().toLowerCase();
 async function link(){
  const links=review.links;
  if(!complete||!Object.keys(links).length)throw Error("Geen volledige overeenkomsten");
  if(review.results.some(r=>r.manual&&r.issues.length))throw Error("Controleer eerst de handmatig gekozen posities");
  const changed=Object.keys(links).filter(id=>cfg.sheetLinks?.[id]&&JSON.stringify(cfg.sheetLinks[id])!==JSON.stringify(links[id]));
  if(changed.length&&!confirm("Bestaande bladkoppelingen vervangen voor "+changed.map(id=>links[id].mark).join(", ")+"?"))return;
  await save(c=>{c.sheetLinks={...c.sheetLinks,...links}})
 }
</script>
<details open><summary>Bladen en merken vergelijken met IFC</summary>
<label><input type="checkbox" bind:checked={ocr}/>Ook tekstlagen via lokale OCR lezen</label>
<button disabled={!!progress} on:click={()=>run(index)}>Bladen doorzoeken</button>
{#if progress}{progress}<button on:click={()=>stop=true}>Stoppen</button>{/if}
{#if pages.length}
<p>{pages.length} {pages.length===1?"blad":"bladen"} · {rows.length} regels · {Object.keys(review.links).length} volledig gekoppelde of koppelbare merken. Score op merk, maten (±2 mm), aantal, aanzicht en tekstbron. Controleer de legenda.</p>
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
<label><input type="checkbox" bind:checked={onlyIssues}/>Alleen afwijkingen</label>
<button on:click={report}>Controlelijst CSV</button>
{#if review.unmatched.length}<p>IFC-merken zonder volledige dekking op dit blad of in dit boek · {review.unmatched.map(k=>k.mark).join(", ")}</p>{/if}
<p>Open Posities om regels met een afwijkende naam of deelhoeveelheid toe te wijzen. Controleer de verdieping en coördinaten. Elk exemplaar mag één keer voorkomen. De automatische score blijft zichtbaar.</p>
<div><table><thead><tr><th>Blad</th><th>Merk</th><th>mm</th><th>St.</th><th>Project</th><th>Δ B/H</th><th>Score</th><th>Controle</th></tr></thead>
<tbody>{#each review.results as a}
{@const r=a.row}
{@const id=a.frame?.id}
{#if (!onlyIssues||a.issues.length)&&[r.mark,r.annotation,a.frame?.mark,a.match.name,...a.picked].some(v=>v?.toLowerCase().includes(needle))}
<tr class:issue={a.issues.length}><td>{r.page}</td><td><button on:click={()=>edited={...r}}>{r.mark}</button>{r.source}</td><td>{r.width} × {r.height}</td><td>{r.qty??"?"}</td><td>{a.frame?.mark??a.match.name??"—"} ({a.frame?.studio.ifcInstances.length??a.match.qty??"—"})</td><td>{a.match.dx??"—"} / {a.match.dy??"—"}</td><td>{a.match.score}/100</td>
<td>{a.issues.join(", ")||(a.manual?"Handmatig verdeeld":"Gelijk")}
{#if !a.issues.length&&id&&review.links[id]&&JSON.stringify(cfg.sheetLinks?.[id])===JSON.stringify(review.links[id])} · opgeslagen{/if}
<details><summary>Posities · {a.picked.length} van {r.qty??"?"}</summary>
{#each frames.filter(k=>fitsSheet(r,k)) as k}
{#each k.studio.ifcInstances as pos}
<label class="pos"><input type="checkbox" checked={choices[r.idx]?.includes(pos.guid)??false} on:change={()=>toggle(r.idx,pos.guid)}/>
{k.mark} · {pos.level||"Geen niveau"} · XYZ {[pos.placement.x,pos.placement.y,pos.placement.z].map(Math.round).join(" / ")} mm · {pos.guid}</label>
{/each}
{:else}Geen IFC-positie binnen de maattolerantie.{/each}
{#if a.manual}<button on:click={()=>choices={...choices,[r.idx]:[]}}>Automatisch vergelijken</button>{/if}
</details></td></tr>
{/if}
{/each}</tbody></table></div>
<button disabled={!complete||!!progress||!!needle||onlyIssues||!!edited||!Object.keys(review.links).length} on:click={()=>run(link)}>Volledige koppelingen opslaan</button>
{/if}{/if}</details>
<style>.pos{display:block;min-width:220px;overflow-wrap:anywhere}div,pre{overflow:auto;max-height:300px}pre{white-space:pre-wrap}td,th{padding:5px;text-align:left;border-bottom:1px solid var(--border-color)}.issue{background:#db840524}button,input,select{color:inherit;background:var(--bg-surface);border:1px solid var(--border-color);padding:6px;margin:5px}summary{cursor:pointer;padding:6px}</style>