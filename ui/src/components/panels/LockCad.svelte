<script>
  import {onDestroy} from "svelte";
  import {articles,kinds,lockCadValues,compareCase} from "../../lib/lockCad.js";
  export let model;
  export let pocket;
  export let setA;
  export let revisionId;
  export let drawing;
  export let apply;
  let kind="plate",article="",revision="",origin=0,reverse=false,layer="",doc=null;
  let error="",busy=false,worker,timer,seq=0,source="",sha256="";
  function cancel(){
    seq++; clearTimeout(timer); worker?.terminate(); worker=null; busy=false;
  }
  onDestroy(cancel);
  async function load(file){
    cancel();doc=null;error="";layer="";origin=0;reverse=false;article="";revision="";
    if(!file)return;
    const run=seq;
    if(file.size<1||file.size>64*1024*1024){error="Kies een gevuld CAD-bestand tot 64 MB.";return}
    busy=true;source=file.name;
    try{
      const bytes=new Uint8Array(await file.arrayBuffer());
      const sum=await crypto.subtle.digest("SHA-256",bytes);
      if(run!==seq)return;
      sha256=Array.from(new Uint8Array(sum),v=>v.toString(16).padStart(2,"0")).join("");
      worker=new Worker(new URL("../../lib/hsCad.worker.js",import.meta.url),{type:"module"});
      worker.onmessage=({data})=>{
        if(run!==seq)return;
        cancel();
        if(data.error)error=data.error;else doc=data.doc;
      };
      worker.onerror=()=>{if(run===seq){error="CAD-lezer kon niet starten.";cancel()}};
      timer=setTimeout(()=>{if(run===seq){error="Selecteer een kleiner detail.";cancel()}},90000);
      worker.postMessage({ext:file.name.split(".").at(-1).toLowerCase(),bytes},[bytes.buffer]);
    }catch(e){if(run===seq){error=String(e);cancel()}}
  }
  function extract(d,options){
    try{
      if(options.kind==="pc"&&options.drawing&&!options.pocket)throw Error("Controleer eerst de slotkastpositie.");
      if(options.kind==="case"){
        if(!options.pocket)throw Error("Vul eerst de slotkastpositie en overige freesmaten correct in.");
        const m=compareCase(d,options.pocket,options);
        const [lo,hi]=d.bodies[0];
        const x=options.reverse?options.origin-hi[0]:lo[0]-options.origin;
        return {comparison:m,values:[+x.toFixed(5),m.height,m.width,m.depth]};
      }
      return {values:lockCadValues(d,options)}
    }catch(e){return {error:e.message}}
  }
  $: result=doc?extract(doc,{model,setA,kind,origin,reverse,layer,pocket,drawing}):null;
  $: allowed=articles(model,setA);
  $: layers=doc&&!doc.bodies?[...new Set(doc.rows.filter(r=>r.kind==="CIRCLE"||r.kind==="POLYGON").map(r=>r.layer))]:[];
  function take(){
    apply({source,sha256,article,revision:revision.trim(),variant:model+"/"+(revisionId||"matrix")+(drawing?"/TEK":""),kind,values:result.values});
  }
</script>
<details>
  <summary>Beslagmaten uit CAD</summary>
  <p>Gebruik een apart detail op ware grootte. X loopt vanaf de plaatkop naar beneden. Y=0 op de plaatas, Y={drawing&&model==="4139"?51:50} op de boormal. Z loopt het hout in vanaf de onbewerkte kant.</p>
  <input aria-label="CAD-bestand deurslot" type="file" accept=".dxf,.dwg,.stp,.step" onchange={e=>load(e.currentTarget.files?.[0])}/>
  {#if busy}Geometrie lezen…{/if}
  {#if error}<p>{error}</p>{/if}
  {#if doc}
    <label>Artikel op tekening<select bind:value={article}><option value="">Kies artikel</option>{#each allowed as a}<option value={a}>{a}</option>{/each}</select></label>
    <label>Tekening en revisie<input maxlength="60" bind:value={revision}/></label>
    <label>Meetgroep<select bind:value={kind}>{#each Object.entries(kinds) as [id,title]}<option value={id}>{title}</option>{/each}</select></label>
    {#if layers.length}
      <label>Laag<select bind:value={layer}><option value="">Alle cirkels</option>{#each layers as name}<option value={name}>{name}</option>{/each}</select></label>
    {/if}
    <label>Plaatkop X in mm<input type="number" step="any" bind:value={origin}/></label>
    <label><input type="checkbox" bind:checked={reverse}/> Naar negatieve X</label>
    {#if kind==="pilot"}<p>STEP van hout met twee blinde cilindrische gaten vanaf de freesbodem Z=4. Alleen vlakke boorbodems. Controleer de boorpunt apart.</p>{/if}
    {#if kind==="bolts"}<p>STEP met de twee uitstekende schootdelen als losse volumes, vanaf Z=0 richting −Z. Controleer de omhullende maten en vul de kommetingen in.</p>{/if}
    {#if kind==="outline"}<p>Twee gesloten convexe polylijnen, X vanaf plaatkop en Y vanaf plaatas. De uitsteek blijft de afzonderlijke schootmeting. De doorsnede blijft constant.</p>{/if}
    {#if kind==="case"}
      <p>Alleen kastromp, zonder plaat of uitstekende delen. Voorzijde kast op Z=4, plaatkop op de gekozen X. Bij overnemen wordt de meting vastgelegd. De freesdiepte blijft die van het montageblad.</p>
      {#if result?.comparison}
        {@const m=result.comparison}
        <p>Hoogte × breedte {m.height} × {m.width} mm. Diepte vanaf deurkant {m.depth} mm.</p>
        <p>Ruimte boven / onder / per zijde / achter in mm</p>
        <strong>{m.margins.join(" / ")}</strong>
        <p>{m.conflict?"CONFLICT · kast steekt buiten de uitsparing.":"Binnen de modelgrenzen. Controleer toleranties, afrondingen en montage."}</p>
      {/if}
    {/if}
    {#if result?.error}<p>{result.error}</p>{:else if result?.values}
      {#if kind!=="outline"&&kind!=="case"}<p>{{plate:"Harten vanaf kop",pilot:"Harten, Ø en diepte",pc:"Kruk vanaf kop en onderhartafstand",bolts:"Per schoot hart, hoogte, breedte en uitsteek"}[kind]} in mm</p>
      <strong>{result.values.join(" / ")}</strong>{/if}
      <p>Controleer artikel en oriëntatie. Overgeslagen objecten · {doc.skipped}. De bestandscontrole bevestigt geen herkomst.</p>
      <button type="button" disabled={!allowed.includes(article)||!revision.trim()} onclick={take}>Maten overnemen</button>
    {/if}
  {/if}
</details>
<style>
  summary{cursor:pointer;font-weight:600}details{margin:8px 0;padding:7px;border:1px solid var(--border-color)}
  label{display:block;margin:6px 0}select,input:not([type=checkbox]){width:100%;min-width:0;box-sizing:border-box;padding:4px}
  button{cursor:pointer;padding:7px;background:var(--amber);border:0}button:disabled{opacity:.55}
</style>
