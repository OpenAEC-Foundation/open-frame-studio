<script>
  import {operationKeys} from "../../lib/nativeOperations.js";
  import {orderColumns,orderSet,recordPaths} from "../../lib/orderSet.js";
  import {decodeOrder} from "../../lib/protocolProfile.js";
  import {fileDigest} from "../../lib/partPlan.js";
  let {batch,exportFile}=$props();
  let refs=$state.raw([]),config=$state({}),legacy=$state(false),error=$state(""),busy=$state(false),ticket=0;
  let bos=$derived(batch.model.family==="bos");
  let paths=$derived(recordPaths(refs[0]?.rows??[]));
  let audit=$derived(refs.length?orderSet(batch,refs,config):null);
  function reset(){
    ticket++;refs=[];error="";config={};busy=false;
  }
  async function load(files){
    reset();
    const id=ticket;
    busy=true;
    try{
      if(files.length>100||files.reduce((sum,f)=>sum+f.size,0)>16000000)
        throw Error("Kies maximaal 100 bestanden en 16 MB per set.");
      let count=0;
      const all=[];
      for(const file of files){
        if(file.size>2000000)throw Error(file.name+" is groter dan 2 MB.");
        const {rows,encoding}=decodeOrder(new Uint8Array(await file.arrayBuffer()),legacy?"windows-1252":"utf-8");
        if(id!==ticket)return;
        if((count+=rows.length)>50000)throw Error("Meer dan 50.000 velden in de set.");
        all.push({name:file.name,hash:await fileDigest(file),rows,encoding});
      }
      if(ticket===id)refs=all;
    }catch(e){if(ticket===id)error=e.message}
    finally{if(ticket===id)busy=false}
  }
</script>
<details>
  <summary>Volledige artikellijst met bronorders vergelijken</summary>
  <p>Gebruik één regel per artikel met de totale hoeveelheid, een unieke barcode en maten in mm. Kies één of meer bestanden met dezelfde opbouw. Gebruik bij herhaalde XML-elementen in alle velden dezelfde [*] in plaats van de recordindex. Beoordeel orders met een barcode per kopie apart.</p>
  <label><input type="checkbox" bind:checked={legacy} onchange={reset}/> Windows-1252 bij ontbrekende bytevolgordemarkering</label>
  <label>Bronorders voor artikelcontrole<input type="file" multiple onchange={e=>{load(Array.from(e.currentTarget.files));e.currentTarget.value=""}}/></label>
  {#if busy}<p>Bronorders worden ingelezen…</p>{/if}
  {#if error}<p role="alert">{error}</p>{/if}
  {#if audit}
    {#if bos}
      <label><input type="checkbox" bind:checked={config.originalV1}/> Oorspronkelijke WindowMaster-versie 1 bevestigd · zeven cijfers</label>
      <label><input type="checkbox" bind:checked={config.ics}/> Vergelijk invoercontrole met model en order</label>
      {#if config.ics}
        <label>Per meetregel barcode, brutolengte, breedte en hoogte in mm. Gebruik een tab of puntkomma. Exacte vergelijking zonder machine­tolerantie.
          <textarea rows="3" maxlength="500000" bind:value={config.scanRows} placeholder="0001234;2190;68;93"></textarea>
        </label>
      {/if}
      <p>Machinehoogte is de netto hoogte inclusief toepasselijke kopovermaten. Controleer uitsteek en zuignappen afzonderlijk.</p>
    {:else}
      <label><input type="checkbox" bind:checked={config.repos}/> Conturex-II repos-easy met sponningklemmen</label>
      {#if config.repos}
        <label>Verwachte modus 2 of 3<input bind:value={config.mode} maxlength="1"/></label>
        <label>Bronpad sponningklemmodus<input bind:value={config.modePath} list="set-paths"/></label>
      {/if}
      <p>Kies voor deze proef het barcodeveld uit [DRUCK]. Controleer de indeling voor uw eigen Nexus-versie.</p>
    {/if}
    <label><input type="checkbox" bind:checked={config.verifyFiles}/> Originele bestanden vergelijken met onafhankelijke leverancierslijst</label>
    {#if config.verifyFiles}
      <label>Herkomst, installatie en uitgifte<input bind:value={config.origin}/></label>
      <label>Bestandsnaam en SHA-256 per regel, gescheiden door puntkomma<textarea bind:value={config.manifest}></textarea></label>
      <p>Een gelijke hash bevestigt bestandsinhoud. Controleer de herkomst van de lijst apart.</p>
    {/if}
    <label><input type="checkbox" bind:checked={config.detailFields}/> {bos?"Uitsteek per artikel in mm controleren":"Richting en aantal vlakgroepen per artikel controleren"}</label>
    {#if config.detailFields}
      <p>Koppel alleen velden met dezelfde betekenis en eenheid volgens de installatiedocumentatie.</p>
      {#if bos}
        <label>Bronpad uitsteek begin<input list="set-paths" bind:value={config.startProjection}/></label>
        <label>Bronpad uitsteek einde<input list="set-paths" bind:value={config.endProjection}/></label>
      {:else}
        <label>Bronpad schuifrichting<input list="set-paths" bind:value={config.handing}/></label>
        <label>Code links<input bind:value={config.leftCode}/></label>
        <label>Code rechts<input bind:value={config.rightCode}/></label>
        <label>Bronpad aantal vlakgroepen<input list="set-paths" bind:value={config.groupCount}/></label>
      {/if}
    {/if}
    <label><input type="checkbox" bind:checked={config.checkHeader}/> {bos?"Opstelling WindowMaster controleren":"Opdrachtnummer Conturex-II vergelijken met database-uitgifte"}</label>
    {#if config.checkHeader}
      <label>Exact veldpad orderkop per bestand<input bind:value={config.headerPath} list="set-paths"/></label>
      {#if bos}
        <p>Variant volgens Matrix. 1 voor/links, 2 achter/links, 3 voor/rechts, 4 achter/rechts. Controleer aanvoer, afvoer en nulpunten bij de installatie.</p>
      {:else}
        <label>Referentie van de onafhankelijke database-uitgifte<input bind:value={config.dbRef}/></label>
        <p>Gebruik één opdracht per set. Het nummer wordt letterlijk vergeleken. De software reserveert geen nieuwe nummers.</p>
      {/if}
      <label>{bos?"Verwachte opstelling 1–4":"Uitgegeven opdrachtnummer"}<input bind:value={config.headerValue}/></label>
    {/if}
    <label><input type="checkbox" bind:checked={config.operations}/> {bos?"Bos zijboringen per artikel vergelijken":"Nexus vlakgroepen in bestandsvolgorde vergelijken"}</label>
    {#if config.operations}
      <p>Gebruik # voor het volgnummer vanaf 1. Neem paden en veldnamen uit de installatiedocumentatie. De voorbeelden zijn fictief.</p>
      <label>Herhaald pad<input bind:value={config.operationRoot} placeholder={bos?"/Order/Part[*]/Pilot[#]":"[Groep#]"}/></label>
      {#each operationKeys(bos,batch.interfaceRef?.sideMode) as k}
        <label>Relatief bronveld voor {k}<input bind:value={config["op"+k]} placeholder={bos?"@"+k:k}/></label>
      {/each}
      {#if !bos}<label>Broncode voor groep zonder fase<input bind:value={config.noPhase}/></label>{/if}
    {/if}
    <label>Onafhankelijke etikettenlijst · één artikelnummer en barcode per regel, gescheiden door tab of puntkomma
      <textarea rows="3" maxlength="500000" bind:value={config.labels} placeholder="P1-V1-L-RSL;0001234"></textarea>
    </label>
    <datalist id="set-paths">{#each paths as path}<option value={path}></option>{/each}</datalist>
    {#each orderColumns as [key,title]}
      {#if bos||key!=="netHeight"}<label>{title}<input aria-label={"Orderveld "+key} list="set-paths" bind:value={config[key]}/></label>{/if}
    {/each}
    <p>{refs.length} bestanden · {audit.records.length} regels · {audit.records.filter(r=>r.errors.length).length} regels met afwijkingen · {audit.issues.length} orderproblemen</p>
    {#each audit.issues.slice(0,30) as issue}<div>{issue}</div>{/each}
    {#each audit.records.filter(r=>r.errors.length).slice(0,30) as r}
      <p>{r.name} · {r.row.article??"—"} · {r.errors.join(" ")}</p>
    {/each}
    <p>Maximaal 30 meldingen per lijst zichtbaar. Het rapport bevat alle controles en de nog openstaande machineblokkades. Geen productievrijgave.</p>
    <button onclick={()=>exportFile("OFS-artikelcontrole.json",JSON.stringify(audit,null,2),"application/json")}>Artikelcontrole JSON ↓</button>
  {/if}
</details>
<style>
  summary,button{cursor:pointer;font-weight:600}
  details{margin:12px 0;overflow-wrap:anywhere}
  label{display:block;margin:6px 0}
  textarea{display:block;width:95%}
  textarea,input,button{max-width:100%;padding:5px;background:var(--bg-surface-alt);color:inherit;border:1px solid var(--border-subtle)}
</style>
