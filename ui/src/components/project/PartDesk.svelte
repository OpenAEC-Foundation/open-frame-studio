<script>
  import OrderReview from "./OrderReview.svelte";
  import {dossier,matchOrder,operations,fileDigest} from "../../lib/partPlan.js";
  import {sheet,description,lockOverlay} from "../../lib/partSheet.js";
  import {updateEdgeConfig} from "../../stores/kozijn.js";
  import {onDestroy,untrack} from "svelte";
  import {zipSync,strToU8} from "fflate";
  let {row,lib,locked,exportFile,planned,revision}=$props();
  let selected=$state(""),qty=$state(untrack(()=>planned)),busy=$state(false),error=$state(""),worker,approve=$state(false);
  import {invoke} from "../../lib/tauri.js";
  let thermal=$state.raw(null),verified=$state(null),checking=$state(false);
  async function verify(file){
    if(!file)return;
    checking=true;error="";approve=false;
    try{verified=(await fileDigest(file))===spec.digest.toLowerCase()}
    catch(e){verified=false;error=String(e)}finally{checking=false}
  }
  $effect(()=>{void lib?.id;void row.k;approve=false});
  $effect(()=>{
    const current=row.k;
    let alive=true;
    thermal=null;
    invoke("calculate_thermal",{id:current.id}).then(result=>{if(alive)thermal=result}).catch(()=>{});
    return ()=>{alive=false};
  });
  const plan=$derived(dossier(row,lib,qty,thermal));
  const cut=$derived(plan.cuts.find(c=>c.pieceId===selected)??plan.cuts.find(c=>c.pieceId===plan.parts[0]?.id)??plan.cuts[0]);
  const part=$derived(plan.parts.find(p=>p.id===cut?.pieceId));
  const stock=$derived(plan.stock);
  const spec=$derived(lib?.process);
  const mismatch=$derived(matchOrder(row,lib));
  const name=v=>String(v).replace(/[^a-zA-Z0-9._-]/g,"_").slice(0,100);
  const valid=$derived(Number.isInteger(qty)&&qty>=1&&qty<=10000);
  const src=$derived(cut&&valid?"data:image/svg+xml;charset=utf-8,"+encodeURIComponent(sheet(plan,cut,revision)):"");
  const euro=n=>n.toLocaleString("nl-NL",{style:"currency",currency:"EUR"});
  const asJSON=()=>JSON.stringify({...plan,revision},null,2);
  function pack(){
    const files={"Controle.json":strToU8(asJSON())};
    plan.cuts.forEach((c,i)=>files[(i+1)+"-"+name(c.pieceId)+".svg"]=strToU8(sheet(plan,c,revision)));
    for(const c of plan.cuts)if(c.supplier?.lock)files[name(c.pieceId)+"-maatcontrole.svg"]=strToU8(lockOverlay(c,revision));
    exportFile(name(plan.mark)+"-bladen.zip",zipSync(files),"application/zip");
  }
  async function apply(){
    if(mismatch||!approve||locked||checking||verified===false)return;
    busy=true;error="";
    try{
      await updateEdgeConfig(3,{hsStudy:JSON.parse(JSON.stringify(spec.hs))},row.k.id);
      approve=false;
    } catch(e){error=String(e)}finally{busy=false}
  }
  let timer;
  function cancel(){
    worker?.terminate();worker=null;busy=false;clearTimeout(timer);
  }
  onDestroy(cancel);
  function step(){
    error="";busy=true;
    const items=JSON.parse(JSON.stringify(plan.parts)),mark=name(plan.mark),manifest=asJSON();
    try{
      worker=new Worker(new URL("../../lib/partStep.worker.js",import.meta.url),{type:"module"});
      worker.onmessage=({data})=>{
        cancel();
        if(data.error){error=data.error;return}
        const files={"Onderdelen.json":strToU8(manifest)};
        data.result.forEach((bytes,i)=>files[(i+1)+"-"+name(items[i].id)+".step"]=bytes);
        exportFile(mark+"-STEP.zip",zipSync(files),"application/zip");
      };
      worker.onerror=e=>{error=e.message||"STEP kon niet starten.";cancel()};
      timer=setTimeout(()=>{cancel();error="STEP-export duurt te lang."},90000);
      worker.postMessage(items);
    }catch(e){cancel();error=String(e)}
  }
</script>
<div class="desk">
  <div class="top">
    <label>Onderdeel
      <select value={cut?.pieceId} onchange={e=>selected=e.currentTarget.value}>
        {#each plan.cuts as c}<option value={c.pieceId}>{c.pieceId} · {c.profileName}</option>{/each}
      </select>
    </label>
    <label>Exemplaren<input type="number" min="1" max="10000" bind:value={qty}/></label>
    {#if cut?.supplier?.lock}
      <button disabled={!valid} onclick={()=>exportFile(name(cut.pieceId)+"-maatcontrole.svg",lockOverlay(cut,revision),"image/svg+xml")}>Maatcontrole 1:1 ↓</button>
    {/if}
    <button disabled={!valid||!cut} onclick={()=>exportFile(name(cut.pieceId)+".svg",sheet(plan,cut,revision),"image/svg+xml")}>A3-blad ↓</button>
    <button disabled={!valid||!cut} onclick={pack}>Alle bladen ↓</button>
    <button disabled={!valid} onclick={()=>exportFile(name(plan.mark)+"-controle.json",asJSON(),"application/json")}>Bewerkingen JSON ↓</button>
    {#if plan.parts.length}
      <button class="accent" disabled={busy||!valid} onclick={step}>{busy?"Bezig…":"4 schuifdelen STEP ↓"}</button>
    {/if}
  </div>
  {#if error}<p role="alert">{error}</p>{/if}
  {#if !valid}<p>Vul 1 tot 10.000 exemplaren in.</p>{/if}
  {#key row.k}
    {#if row.k.interior}
      <p>Binnenkozijn · referentiezijde A. Geveltoetsing is hier niet van toepassing. Beoordeel de eisen aan de binnenwand en deur afzonderlijk.</p>
    {:else}
      <OrderReview {plan} {row} {revision} {exportFile}/>
    {/if}
  {/key}
  <div class="layout">
    <div>
      {#if src}<img {src} alt={"Onderdeelblad "+cut.pieceId}/>{/if}
      {#if part}
        <p>{plan.datum} STEP bevat de rechthoekige proefdoorsneden met beslagbewerkingen. Geen profielkamers of CNC-vrijgave.</p>
        <table>
          <thead><tr><th>Bewerking</th><th>X / Y / Z</th><th>Maat</th><th>Diep</th></tr></thead>
          <tbody>{#each part.ops as op}<tr><td>{operations[op.kind]}</td><td>{op.origin.join(" / ")}</td><td>{description(op)}</td><td>{op.depth}</td></tr>{/each}</tbody>
        </table>
      {/if}
    </div>
    <aside>
      <h3>Werkstand · {plan.mark}</h3>
      <p>{lib?lib.supplier+" · "+lib.version:"Koppel een versie in Fabrieksbibliotheek voor de raming."}</p>
      {#if spec}
        <p>{spec.source} · {spec.digest?.slice(0,16)}</p>
        {#if spec.digest}
          <label>Vergelijk lokaal bronbestand<input style="display:block;max-width:100%" type="file" disabled={checking} onchange={e=>verify(e.currentTarget.files[0])}/></label>
          {#if verified!==null}<p class:warning={!verified}>{verified?"SHA-256 komt overeen.":"Ander bestand. Controleer de revisie."}</p>{/if}
        {/if}
        {#if spec.hs}
          {#if mismatch}<p>{mismatch}</p>{:else}
            <p>{spec.hs.mount.jig.reference} · {spec.hs.mount.jig.drills.length} boringen</p>
            <label><input type="checkbox" bind:checked={approve}/> Ik heb de profielmaten en order gecontroleerd. Vervang de beslagset en mal op {row.k.mark}.</label>
            <button disabled={busy||locked||!approve||checking||verified===false} onclick={apply}>Versie toepassen</button>
          {/if}
        {/if}
        {#if plan.mass!=null}<p>Schuifdeel {plan.mass.toFixed(1)} kg · maximum {spec.maxMass} kg</p>{/if}
        {#if stock}
          <h3>Raming zaagwerk · {euro(stock.total)}</h3>
          <p>{stock.bars.length} staven × {spec.stock} mm · {euro(stock.material)}<br/>{stock.pieces} stukken × {spec.minutes} min · {euro(stock.labour)}</p>
          <p>Eén tarief per meter. Exclusief glas, beslag, btw en uitgesloten delen. Zaagsnede tussen stukken.</p>
          <details><summary>Zaagplan per profiel</summary>
            {#each stock.bars as bar,i}
              <p>{i+1} · {bar.profile}<br/>{bar.items.map(c=>c.id+" ("+c.length+")").join(" + ")}<br/>Rest {+bar.left.toFixed(2)} mm</p>
            {/each}
          </details>
        {:else}<p>Geen zaagplan. Controleer profiel, buitencontour en aantal (maximaal 20.000 zaagstukken).</p>{/if}
      {/if}
      <h3>Ontwerptoets</h3>
      <p>Uw indicatief {plan.metrics.uw??"—"} W/m²K<br/>Zichtbare glasoppervlakte schuifpui {plan.metrics.day??"—"} m²<br/>Ingevoerde ventilatie {plan.metrics.vent??"—"} dm³/s</p>
      <p>De vergelijking gebruikt eigen projecteisen. Een zichtbare glasmaat is geen wettelijke daglichttoets.</p>
      <h3>Controlepunten · {plan.warnings.length}</h3>
      {#each plan.warnings as warning}<p class="warning">{warning}</p>{/each}
    </aside>
  </div>
</div>
<style>
  .top{display:flex;flex-wrap:wrap;gap:8px;align-items:end;margin:16px 0}
  .layout{display:grid;grid-template-columns:minmax(0,2fr) minmax(260px,1fr);gap:18px}
  aside{background:var(--bg-surface-alt);padding:16px;overflow-wrap:anywhere}
  h3{margin:0 0 8px;font-size:15px}
  img{width:100%;display:block}
  button,select,input[type=number]{background:var(--bg-surface-alt);color:inherit;border:1px solid var(--border-subtle);font:inherit;padding:8px;border-radius:4px}
  button,summary{cursor:pointer}
  button:disabled{opacity:.5}
  .accent{background:var(--amber);color:#201705}
  select,input[type=number]{display:block;margin-top:4px;max-width:290px}
  input[type=number]{width:75px}
  table{width:100%;border-collapse:collapse}
  th,td{text-align:left;padding:6px;border-bottom:1px solid var(--border-subtle)}
  p,label{line-height:1.55}
  .warning,[role=alert]{border-left:3px solid var(--amber);padding-left:9px}
  @media(max-width:850px){.layout{grid-template-columns:1fr}}
</style>