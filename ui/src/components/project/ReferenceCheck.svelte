<script>
  import {decodeOrder,signature,saveProfile,useProfile,roundTrip} from "../../lib/protocolProfile.js";
  import {expectedFields,compareFields} from "../../lib/lineInterface.js";
  import {fileDigest} from "../../lib/partPlan.js";
  let {batch,exportFile}=$props();
  let reference=$state.raw(null),error=$state(""),part=$state(""),keys=$state([]),ticket=0;
  let items=$derived(batch.billets.filter(b=>b.setup));
  let item=$derived(items.find(b=>b.id===part));
  let comparison=$derived(item&&reference?compareFields(expectedFields(item,batch),reference.rows,keys):[]);
  let legacy=$state(false),base=$state.raw(null),result=$state.raw(null),scope=$state("");
  let current=$derived(item&&reference?signature(item,batch,reference):"");
  let active=$derived(current===scope);
  function reset(){
    ticket++;keys=[];base=null;result=null;error="";scope="";
  }
  async function load(file){
    reset();
    const id=++ticket;
    error="";reference=null;keys=[];
    if(!file)return;
    try{
      if(file.size>2000000)throw Error("Bestand groter dan 2 MB.");
      const data=decodeOrder(new Uint8Array(await file.arrayBuffer()),legacy?"windows-1252":"utf-8"),hash=await fileDigest(file);
      if(id===ticket)reference={hash,name:file.name,...data};
    }catch(e){if(id===ticket)error=e.message}
  }
  function save(){
    try{
      error="";
      const profile=saveProfile(item,batch,reference,keys);
      exportFile("OFS-veldprofiel.json",JSON.stringify(profile),"application/json");
    }catch(e){error=e.message}
  }
  async function restore(file){
    if(!file)return;
    reset();
    const id=ticket,context=current;
    try{
      if(file.size>16000000)throw Error("Veldprofiel te groot.");
      const data=JSON.parse(await file.text());
      if(ticket!==id||context!==current)return;
      base=useProfile(data,item,batch,reference);
      scope=current;keys=[...base.keys];
    }catch(e){if(id===ticket)error=e.message}
  }
  function simulate(){
    result=null;error="";
    try{
      result={...roundTrip(item,batch,reference,keys),basis:JSON.stringify(comparison)};
    }catch(e){error=e.message}
  }
  function report(){
    const {name,hash}=reference;
    exportFile("OFS-referentievergelijking.json",JSON.stringify({
      release:false,model:batch.model.name,line:batch.line,version:batch.version,order:item.orderKey,
      name,hash,encoding:reference.encoding,comparison,holds:batch.holds,
      baseline:base,simulation:result&&result.basis===JSON.stringify(comparison)?result:null},null,2),"application/json");
  }
</script>
<details>
  <summary>Vergelijk met een bestaande machineorder</summary>
  <p>Vergelijk velden uit een bekende proeforder van dezelfde installatie. Kies XML of een tekstbestand met secties en sleutel=waarde. Koppel alleen velden met dezelfde eenheid, asrichting en oorsprong. Deze controle leest geen binaire machineprogramma’s.</p>
  <label><input type="checkbox" bind:checked={legacy} onchange={()=>{reset();reference=null}}/> Windows-1252 voor bestanden zonder bytevolgordemarkering (standaard UTF-8, UTF-16 met markering)</label>
  <label>Referentiebestand<input type="file" onchange={e=>{load(e.currentTarget.files[0]);e.currentTarget.value=""}}/></label>
  {#if error}<p role="alert">{error}</p>{/if}
  {#if reference}
    <p>{reference.name} · {reference.encoding} · {reference.rows.length} velden · SHA-256 {reference.hash.slice(0,16)}…</p>
    <label>Onderdeel<select bind:value={part} onchange={reset}><option value="">Kies</option>{#each items as b}<option>{b.id}</option>{/each}</select></label>
    {#if item}
      <label>Veldprofiel uit eerdere proef laden<input type="file" accept=".json" onchange={e=>{restore(e.currentTarget.files[0]);e.currentTarget.value=""}}/></label>
      {#if !active&&scope}
        <p role="alert">Opstelling of protocol gewijzigd. Koppel de velden opnieuw.</p>
        <button onclick={reset}>Koppelingen wissen</button>
      {:else}
      {#if base}
        <p>{base.different?"Andere bronwaarden dan in eerste order":"Geen tweede afwijkende order aangetoond"} · eerste vergelijking {base.baselineEqual?"volledig gelijk volgens profiel":"onvolledig of afwijkend"} · {base.changed.length} gewijzigde ongekoppelde velden</p>
        {#each base.changed as path}<div>{path}</div>{/each}
      {/if}
      <p>{comparison.filter(c=>c.status==="gelijk").length} van {comparison.length} gelijk. Niet gekoppelde velden blijven open.</p>
      <datalist id="machine-paths">{#each reference.rows as r}<option value={r.path}>{r.value.slice(0,60)}</option>{/each}</datalist>
      <div class="scroll"><table>
        <thead><tr><th>OFS</th><th>Doel</th><th>Pad in bron</th><th>Bron</th><th>Resultaat</th></tr></thead>
        <tbody>{#each comparison as c,i}<tr>
          <td>{c.name}</td><td>{c.target??"—"}</td>
          <td><input aria-label={c.name} list="machine-paths" bind:value={keys[i]} oninput={()=>{scope=current;base=null;result=null;ticket++}}/></td>
          <td>{c.value??"—"}</td><td>{c.status}</td>
        </tr>{/each}</tbody>
      </table></div>
      <p>Het profiel bevat ook de oorspronkelijke veldwaarden. Bewaar dit lokaal. De terugleesproef vereist een volledige koppeling en controleert alleen de tekstvelden. De proeftekst staat uitsluitend in het JSON-rapport.</p>
      <button onclick={save}>Veldprofiel bewaren ↓</button>
      <button onclick={simulate}>Terugleesproef</button>
      <button onclick={report}>Vergelijking JSON ↓</button>
      {#if result&&result.basis===JSON.stringify(comparison)}<p>{result.rows.length} velden teruggelezen. Machinevrijgave geblokkeerd.</p>{/if}
      {/if}
    {/if}
  {/if}
</details>
<style>
  details{margin:12px 0}
  summary,button{cursor:pointer;font-weight:600}
  .scroll{overflow:auto;max-height:360px;margin:10px 0}
  td,th{text-align:left;padding:4px;border-bottom:1px solid var(--border-subtle);max-width:240px;overflow-wrap:anywhere}
  input,select,button{background:var(--bg-surface-alt);color:inherit;border:1px solid var(--border-subtle);padding:6px;max-width:100%}
</style>
