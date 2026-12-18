<script>
 import {onMount,tick} from 'svelte';
 import {invoke} from '../../lib/tauri.js';
 import {cellToVulling,vullingLabel} from '../../lib/layout.js';
 import {vullingSymbols} from '../../lib/vullingSymbols.js';
 import {openingPath} from '../../lib/contour2d.js';
 import {amount} from '../../lib/ifcSession.js';
 import {project} from '../../stores/project.js';
 export let frames,close;
 let dialog,book,drawings=[],error="",busy=true;
 const info=$project.projectInfo||{},key="ofs.kozijnstaat.v1";
 let saved={};
 try{saved=JSON.parse(localStorage.getItem(key)||"{}")}catch{}
 let paper=saved.paper||'A3',landscape=saved.landscape??true,number=saved.number||4,logo=saved.logo||'',company=saved.company||'';
 let title=info.name||'',code=info.number||'',client=info.client||'',sheet="K-01",revision="A",date=new Date().toLocaleDateString('sv-SE');
 $: size=paper==='A3'?[297,420]:[210,297];
 $: width=size[landscape?1:0];$: height=size[landscape?0:1];
 $: per=Math.min(12,Math.max(1,Math.floor(number||1)));
 $: columns=Array.from({length:per},(_,i)=>i+1).sort((a,b)=>score(a,per,width,height)-score(b,per,width,height))[0];
 $: rows=Math.ceil(per/columns);
 $: pages=Array.from({length:Math.ceil(drawings.length/per)},(_,i)=>drawings.slice(i*per,(i+1)*per));
 function score(c,n,w,h){const r=Math.ceil(n/c);return Math.abs(Math.log((w-16)*r/((h-51)*c)))+(r*c-n)*.34}
 function filling(k,c){
  if(c.vulling)return c.vulling;
  const v=cellToVulling(k.cells[c.cellIndex]);
  const hinge=k.studio?.cells?.[c.cellIndex]?.hinge||k.cells[c.cellIndex]?.openingDirection;
  if(['left','right'].includes(hinge)&&['deur','raam'].includes(v.type))v.hingeSide=hinge==='left'?'links':'rechts';
  return v
 }
 function unknown(k,v){
  return k.studio?.ifcInstances?.length && !v.hingeSide &&
    (v.type==='deur'||(v.type==='raam'&&!['valraam','uitzet'].includes(v.openType)))
 }
 function shape(k,g){
  const w=k.frame.outerWidth,h=k.frame.outerHeight,t=k.frame.frameWidth;
  const cells=g.cellRects.map(c=>({...c,v:filling(k,c)}));
  const types=[...new Set(cells.map(c=>vullingLabel(c.v)))].join(' · ');
  return {k,g,w,h,t,cells,types,unit:Math.max(w,h)/95}
 }
 onMount(()=>{
  dialog.showModal();
  (async()=>{
    try{
      const data=[];
      for(const k of frames){
       if(!dialog?.open)return;
       const g=await invoke('preview_frame',{data:JSON.stringify(k)});
       data.push(shape(k,g))
      }
      drawings=data
    }catch(e){error=String(e)}finally{busy=false}
  })()
 });
 function remember(){
  try{localStorage.setItem(key,JSON.stringify({paper,landscape,number:per,logo,company}));error=""}catch{error="Opslaan van de onderhoek mislukt"}
 }
 function image(e){
   const f=e.target.files[0];if(!f)return;
   if(!["image/png","image/jpeg"].includes(f.type)||f.size>1000000){error="Kies een PNG of JPEG tot 1 MB";return}
   const r=new FileReader();r.onload=()=>{logo=r.result;error=""};r.readAsDataURL(f)
 }
 async function print(){
   remember();await tick();
   const iframe=document.createElement('iframe');
   iframe.style.cssText="position:fixed;left:-200vw;top:0;width:"+width+"mm;height:"+height+"mm";
   document.body.append(iframe);
   const doc=iframe.contentDocument;
   const css=document.createElement('style');
   css.textContent="@page{size:"+width+"mm "+height+"mm;margin:0}body{margin:0}article{width:"+width+"mm;height:"+(height-.5)+"mm;padding:8mm;box-sizing:border-box;display:grid;grid-template-rows:10mm 1fr 24mm;font:9pt Arial;color:#192637;background:white;print-color-adjust:exact}article+article{break-before:page}";
   doc.head.append(css);
   for(const node of book.querySelectorAll('article')){
    const page=node.cloneNode(true);page.style.height=(height-.5)+"mm";
    function copy(from,to){
      if(from!==node){
       const cs=getComputedStyle(from);
       for(const prop of ['font-size','font-weight','display','align-items','justify-content','grid-template-columns','grid-template-rows','flex-direction','gap','overflow','background-color','color','padding','border','border-left','border-top','border-bottom','border-right','min-height','min-width','box-sizing','text-overflow','white-space','object-fit','max-height','max-width']){
        if(from.namespaceURI!=='http://www.w3.org/2000/svg')to.style.setProperty(prop,cs.getPropertyValue(prop))
       }
      }
      if(from.tagName==='svg')return;
      [...from.children].forEach((el,i)=>copy(el,to.children[i]))
    }
    copy(node,page);
    page.querySelector('.tiles').style.cssText+=";grid-template-columns:repeat("+columns+",minmax(0,1fr));grid-template-rows:repeat("+rows+",minmax(0,1fr))";
    doc.body.append(page)
   }
   await Promise.all([...doc.images].map(i=>i.decode().catch(()=>{})));
   const win=iframe.contentWindow;win.onafterprint=()=>setTimeout(()=>iframe.remove(),50);win.focus();win.print()
 }
</script>
<dialog bind:this={dialog} onclose={close}>
 <header><strong>Grafische kozijnstaat</strong><button onclick={close}>Sluiten</button></header>
 <main>
 <aside>
  <h3>Bladindeling</h3>
  <label>Papier<select bind:value={paper}><option>A3</option><option>A4</option></select></label>
  <label>Richting<select bind:value={landscape}><option value={true}>Liggend</option><option value={false}>Staand</option></select></label>
  <label>Merken per blad<input type="number" min="1" max="12" bind:value={number}/></label>
  <h3>Onderhoek</h3>
  <label>Bedrijf<input bind:value={company}/></label>
  <label>Bedrijfslogo<input type="file" accept="image/png,image/jpeg" onchange={image}/></label>
  {#if logo}<button onclick={()=>logo=""}>Logo wissen</button>{/if}
  <label>Project<input bind:value={title}/></label><label>Projectnummer<input bind:value={code}/></label>
  <label>Opdrachtgever<input bind:value={client}/></label>
  <label>Tekeningnummer<input bind:value={sheet}/></label><label>Datum<input type="date" bind:value={date}/></label>
  <label>Revisie<input bind:value={revision}/></label>
  <button onclick={remember}>Onthoud opmaak en logo</button>
  <button class="print" disabled={busy||!pages.length||number!==per} onclick={print}>Afdrukken / PDF</button>
  {#if error}<p role="alert">{error}</p>{/if}
 </aside>
 <div class="book" bind:this={book}>
  {#if busy}Aanzichten berekenen…{/if}
  {#each pages as page,index}
   <article style:width={width+"mm"} style:height={height+"mm"}>
   <div class="heading"><b>KOZIJNSTAAT</b><span>Buitenaanzicht · maten in mm · {paper} · blad {index+1} / {pages.length}</span></div>
   <div class="tiles" style:grid-template-columns={"repeat("+columns+",minmax(0,1fr))"} style:grid-template-rows={"repeat("+rows+",minmax(0,1fr))"}>
   {#each page as item}
    {@const {k,g,w,h,t,cells,types,unit:u}=item}
    <section>
      <div class="caption"><b>Merk {k.mark}</b><b>{amount(k)}×</b></div>
      <svg width="100%" height="100%" viewBox={[-u*14,-u*3,w+u*19,h+u*16].join(" ")} role="img" aria-label={"Buitenaanzicht "+k.mark}>
       <g fill="#f3f5f6" stroke="#1b2b38" stroke-width={u*.46}>
       {#if ['round','elliptical'].includes(k.frame.shape?.shapeType)}
        <ellipse cx={w/2} cy={h/2} rx={w/2} ry={h/2}/>
       {:else if g.trapezoidOuter?.length}
        <polygon points={g.trapezoidOuter.join(" ")}/>
       {:else if g.framePolygons?.length}
        {#each g.framePolygons as p}<polygon points={p.join(" ")}/>{/each}
       {:else}
        {#each g.frameRects as r}<rect {...r}/>{/each}
       {/if}
       {#if g.archBand?.length}<polygon points={g.archBand.join(" ")}/>{/if}
       {#each [...g.vDividers,...g.hDividers] as r}<rect {...r}/>{/each}
       {#each cells as c}
         {@const r=c.openingBounds||c.rect}
         <path d={openingPath(c.openingContour,r)} fill={['deur','paneel'].includes(c.v.type)?'#e5e3dd':'#e5f2fa'}/>
         {#if unknown(k,c.v)}
          <text x={r.x+r.width/2} y={r.y+r.height/2} text-anchor="middle" fill="#905100" stroke="none" font-size={u*7}>?</text>
         {:else}
         {#each vullingSymbols(c.v,r) as sym}<path d={sym.d} stroke-width={u*.45} stroke-dasharray={sym.solid?null:u*2+' '+u} fill="none"/>{/each}
         {/if}
       {/each}
       </g>
       <g fill="none" stroke="#455667" stroke-width={u*.29}>
        <path d={`M0 ${h+u*2}v${u*5} M${w} ${h+u*2}v${u*5} M0 ${h+u*5}H${w} M${-2*u} 0h${-5*u} M${-2*u} ${h}h${-5*u} M${-5*u} 0V${h}`}/>
       </g>
       <g text-anchor="middle" fill="#192637" font-family="Arial" font-size={u*5}>
        <text x={w/2} y={h+11*u}>{Math.round(w)}</text>
        <text transform={`translate(${-8*u} ${h/2}) rotate(-90)`}>{Math.round(h)}</text>
       </g>
      </svg>
      <div class="meta">{types} · {Math.round(w)} × {Math.round(h)} mm</div>
      <div class="meta">{cells.some(c=>unknown(k,c.v))?"? Draairichting controleren · ":""}Binnen {k.frame.colorInside} · Buiten {k.frame.colorOutside}</div>
    </section>
   {/each}
   </div>
   <footer>
    <div>{#if logo}<img src={logo} alt="Logo"/>{/if}<b>{company||"Open Frame Studio"}</b></div>
    <div><b>{title}</b><span>{code} · {client}</span></div>
    <div><b>Tekening {sheet}</b><span>{date} · Rev. {revision} · {index+1}/{pages.length}</span></div>
   </footer>
   </article>
  {/each}
 </div>
 </main>
</dialog>
<style>
 dialog{margin:auto;background:#202733;color:white;border:1px solid #536474;width:95vw;height:92vh;padding:14px}dialog::backdrop{background:#0009}
 header,.heading,.caption{display:flex;align-items:center;justify-content:space-between}header{font-size:16px;margin-bottom:8px}main{display:grid;grid-template-columns:240px minmax(0,1fr);height:calc(100% - 44px);gap:14px}aside,.book{overflow:auto}aside{padding-right:10px}label,button{display:block;margin:5px 0}input,select,button{box-sizing:border-box;padding:6px;border:1px solid #677381;color:white;background:#2e3948;border-radius:4px}input,select{display:block;width:100%}button:hover{border-color:orange}.print{background:#ffb433;color:#151c27;font-weight:bold;width:100%}
 article{box-sizing:border-box;padding:8mm;margin:0 auto 15px;display:grid;grid-template-rows:10mm 1fr 24mm;font:9pt Arial,sans-serif;background:#fff;color:#192637}
 .heading b{font-size:14pt}.tiles{display:grid;border-top:1px solid #27394b;border-left:1px solid #27394b;min-height:0}
 section{display:grid;grid-template-rows:6mm minmax(0,1fr) 4mm 4mm;min-height:0;padding:2mm 3mm;border-right:1px solid #27394b;border-bottom:1px solid #27394b;overflow:hidden}
 .caption{font-size:10pt}.meta{font-size:8pt;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
 footer{border-top:1px solid #27394b;display:grid;grid-template-columns:28% 42% 30%;border-left:1px solid #27394b}
 footer div{display:flex;flex-direction:column;justify-content:center;gap:1mm;overflow:hidden;padding:2mm 3mm;border-right:1px solid #27394b;border-bottom:1px solid #27394b}
 img{max-height:12mm;max-width:38mm;object-fit:contain}
</style>