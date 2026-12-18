<script>
  import {onDestroy} from "svelte";
  import {fitTrace,tracedPath} from "../../lib/trace.js";
  let {frame,apply}=$props();
  let dialog,svg,url=$state(""),nodes=$state([]),index=$state(-1),drag=-1;
  let smooth=$state(false),ratio=$state(1),notice=$state("");
  const fitted=$derived.by(()=>{
    try{return {points:fitTrace(nodes,frame.outerWidth,frame.outerHeight)}}catch(e){return {error:e.message}}
  });
  function release(){if(url)URL.revokeObjectURL(url);url=""}
  onDestroy(release);
  function openFile(file){
    if(!file)return;
    if(file.size>24*1024*1024){notice="Kies een foto tot 24 MB.";return}
    release();notice="";nodes=[];index=-1;
    url=URL.createObjectURL(file);
    const img=new Image();
    img.onload=()=>{if(img.src===url)ratio=img.naturalWidth/img.naturalHeight};
    img.onerror=()=>{if(img.src===url){notice="Onleesbare afbeelding.";release()}};
    img.src=url;
  }
  function locate(e){
    const p=new DOMPoint(e.clientX,e.clientY).matrixTransform(svg.getScreenCTM().inverse());
    return {x:Math.min(1000,Math.max(0,p.x)),y:Math.min(1000/ratio,Math.max(0,p.y))};
  }
  function press(e){
    if(e.button!==0)return;
    const pick=e.target.getAttribute("data-node");
    if(pick===null){
      if(nodes.length>=32)return;
      index=nodes.length;
      nodes.push({...locate(e),smooth});
    }else index=Number(pick);
    drag=index;
    svg.setPointerCapture(e.pointerId);
  }
  function undo(){nodes.pop();index=nodes.length-1}
  async function accept(){
    try{await apply(fitted.points);dialog.close()}catch(e){notice=String(e)}
  }
</script>
<button type="button" onclick={()=>{if(!url)ratio=frame.outerWidth/frame.outerHeight;dialog.showModal()}}>Vrij tekenen of foto overtrekken</button>
<dialog bind:this={dialog} aria-label="Buitencontour tekenen">
  <header><strong>Buitencontour · {frame.outerWidth} × {frame.outerHeight} mm</strong><button type="button" onclick={()=>dialog.close()}>Sluiten ×</button></header>
  <div class="grid">
    <svg role="application" aria-label="Klik voor punten en versleep om aan te passen" bind:this={svg} viewBox={"0 0 1000 "+1000/ratio}
      onpointerdown={press} onpointermove={e=>{if(drag>=0)Object.assign(nodes[drag],locate(e))}}
      onpointerup={()=>drag=-1} onpointercancel={()=>drag=-1}>
      {#if url}<image href={url} width="1000" height={1000/ratio}/>{/if}
      <polygon points={tracedPath(nodes).map(p=>p.join(",")).join(" ")} fill="#0b827933" stroke="#068779" vector-effect="non-scaling-stroke" stroke-width="3"/>
      {#each nodes as p,i}<circle data-node={i} cx={p.x} cy={p.y} r={Math.max(10,12/ratio)} fill={index===i?"#f59d31":p.smooth?"#087974":"#18394a"} stroke="white" stroke-width="2"/>{/each}
    </svg>
    <div>
      <label>Foto als onderlegger<input type="file" accept="image/png,image/jpeg,image/webp" onchange={e=>openFile(e.currentTarget.files[0])}/></label>
      <p>Klik langs de buitenrand. Versleep een punt om te corrigeren. Gebruik een recht van voren genomen foto.</p>
      <label><input type="checkbox" bind:checked={smooth}/> Nieuwe punten vloeiend</label>
      {#if index>=0}
        <label><input type="checkbox" bind:checked={nodes[index].smooth}/> Punt {index+1} vloeiend</label>
        <button type="button" onclick={()=>{nodes.splice(index,1);index=nodes.length-1}}>Punt verwijderen</button>
      {/if}
      <button type="button" disabled={!nodes.length} onclick={undo}>Laatste terug</button>
      <button type="button" onclick={()=>{nodes=[];index=-1}}>Wissen</button>
      <p>De omtrek wordt passend gemaakt op de buitenmaat. Alleen de contourpunten worden opgeslagen. Controleer de maatvoering op locatie.</p>
      <p>{notice||fitted.error||fitted.points.length+" contourpunten"}</p>
      <button type="button" class="use" disabled={!fitted.points} onclick={accept}>Contour toepassen</button>
    </div>
  </div>
</dialog>
<style>
  dialog{width:min(960px,92vw);margin:auto;padding:18px;border:0;border-radius:10px;background:var(--bg-surface);color:var(--text-primary);font:14px/1.5 system-ui}
  dialog::backdrop{background:#12232db0}
  header{display:flex;justify-content:space-between;align-items:center;margin-bottom:12px}
  .grid{display:grid;grid-template-columns:minmax(0,1fr) 235px;gap:15px}
  svg{display:block;width:100%;height:65vh;background:#e6edef;touch-action:none;cursor:crosshair}
  circle{cursor:grab}
  button{font:inherit;padding:7px;border-radius:4px;border:1px solid var(--border-subtle);color:inherit;background:var(--bg-surface-alt);cursor:pointer}
  button:disabled{opacity:.5}
  .use{background:#087974;color:white}
  label,p{display:block;margin:10px 0}
  input[type=file]{max-width:100%}
  @media(max-width:680px){.grid{grid-template-columns:1fr}svg{height:44vh}}
</style>