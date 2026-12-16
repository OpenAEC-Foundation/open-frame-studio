<script>
  import {drawings} from "../../lib/nemefAudit.js";
  import LockCad from "./LockCad.svelte";
  import {kinds,lockCadCurrent,orderArticle} from "../../lib/lockCad.js";
  import {boltFields,measuredOrder} from "../../lib/boltFit.js";
  import {glassCheck} from "../../lib/sectionAudit.js";
  import {routingCheck,sections,jigs,machiningLeaf,lockCases} from "../../lib/supplierSections.js";
  import {setHingeRouting} from "../../stores/kozijn.js";
  import {toast} from "../../stores/toast.js";
  export let k;
  const previous=k.hingeRouting;
  let side=previous?.side??"left",jig=previous?.jig??"5146000";
  let centres=previous?.centres.join(" ")??"",width=previous?.width,depth=previous?.depth;
  let paired=!!previous?.leafPocket,leafWidth=previous?.leafPocket?.width,leafDepth=previous?.leafPocket?.depth;
  $: profile=sections.get(k.frame.profile.id);
  $: article=profile?.supplierSection;
  let drill=!!previous?.ivana,diameter=previous?.ivana?.diameter,pilot=previous?.ivana?.depth;
  let lock=!!previous?.nemef,model=previous?.nemef?.model??"4139";
  let caseTop=previous?.nemef?.caseTop,plateTop=previous?.nemef?.plateTop,axis=previous?.nemef?.axis;
  const old=previous?.nemef;
  let pin=!!previous?.ivana?.receiverDepth,receiverDepth=previous?.ivana?.receiverDepth;
  let pc=!!old?.spindle,y=old?.spindle?.y,tail=old?.spindle?.tail;
  let face=!!old?.screws,upper=old?.screws?.upper,lower=old?.screws?.lower;
  let bore=old?.screws?.diameter,drillDepth=old?.screws?.depth;
  let cup=!!old?.strike,start=old?.strike?.start,lip=old?.strike?.lip,offset=old?.strike?.offset;
  let sheetId=old?.revision??"",fit=!!old?.bolts;
  let bolts=old?.bolts?.map(b=>({...b}))??[{},{}];
  let firstCup=sheetId?old.strike?.offset+9.5:undefined;
  let lastCup=sheetId?old.strike?.offset+old.strike?.length-9.5:undefined;
  $: revisionId=model==="4139"?sheetId:"";
  $: setA=revisionId==="9413917531_A";
  let secondFromFoot,totalDepth,opening;
  $: measured=measuredOrder({length:lockCases[model]?.[3],secondFromFoot,totalDepth,opening,lower:setA?18:12});
  let stepped=old?.strike==null||old.strike.zEnd!=null,zEnd=old?.strike?.zEnd,template=old?.template??"";
  let cupWidth=old?.strike?.width,cupLength=old?.strike?.length;
  $: verified=model==="4119"||model==="4139";
  $: leaf=machiningLeaf(k);
  let ean=old?.order?.ean??"",lot=old?.order?.lot??"",productionRev=old?.order?.revision??"";
  $: order=ean.trim()||lot.trim()||productionRev.trim()?{ean:ean.trim(),lot:lot.trim(),revision:productionRev.trim()}:null;
  $: articleCode=orderArticle(order,model,setA);
  let useDrawing=old?.drawing??false;
  $: drawing=verified&&useDrawing;
  $: tek=drawings[model];
  function takeDrawing(){
    caseTop=+(plateTop+tek.top).toFixed(4);
    if(pc)y=+(plateTop+tek.spindle).toFixed(4);
    if(face&&Number.isFinite(upper))lower=+(upper+tek.pitch).toFixed(4);
    if(cup&&fit)bolts=bolts.map((b,i)=>{
      const [centre,height,width,throwMm]=tek.bolts[i];
      return {...b,centre,height,width,throwMm};
    });
  }
  let records=old?.cad??[];
  let mismatch="";
  function applyCad(record){
    mismatch="";
    if(order&&articleCode!==record.article){
      mismatch="Niet overgenomen. Controleer het artikel op de tekening en de EAN van de levering.";
      return;
    }
    const other=cad.find(c=>c.kind!==record.kind&&(
      c.article!==record.article||
      (["plate","pilot"].includes(record.kind)&&["plate","pilot"].includes(c.kind)&&
        c.values.slice(0,2).some((n,i)=>Math.abs(n-record.values[i])>=.00001))));
    if(other){
      mismatch="Niet overgenomen. Artikel of schroefharten wijken af van "+other.source+". Controleer de bestanden of ontkoppel de afwijkende meting.";
      return;
    }
    const v=record.values;
    if(record.kind==="pc"){pc=true;y=+(plateTop+v[0]).toFixed(5);tail=v[1]}
    if(record.kind==="plate"||record.kind==="pilot"){
      face=true;upper=v[0];lower=v[1];
      if(record.kind==="pilot"){bore=v[2];drillDepth=v[3]}
    }
    if(record.kind==="bolts"){
      cup=true;fit=true;
      bolts=bolts.map((b,i)=>({...b,centre:v[4*i],height:v[4*i+1],width:v[4*i+2],throwMm:v[4*i+3]}));
    }
    records=[...records.filter(c=>c.kind!==record.kind),record];
  }
  $: draft={...(lock&&leaf?{nemef:{model,caseTop,plateTop,axis,
    ...(drawing?{drawing:true}:{}),...(order?{order}:{}),...(revisionId?{revision:revisionId}:{}),...(cup&&verified&&fit?{bolts}:{}),...(template.trim()?{template:template.trim()}:{}),
    ...(pc&&verified?{spindle:{y,tail}}:{}),...(face?{screws:{upper,lower,diameter:bore,depth:drillDepth}}:{}),
    ...(cup&&verified?{strike:revisionId?{start,lip:1.5,width:22,zEnd:19.5,offset:+(firstCup-9.5).toFixed(3),length:+(lastCup-firstCup+19).toFixed(3)}:stepped?{start,lip,offset:21,width:22,length:150,zEnd:zEnd??0}:{start,lip,offset,width:cupWidth,length:cupLength}}:{})}}:{}),
    ...(paired&&leaf&&drill?{ivana:{diameter,depth:pilot,...(pin?{receiverDepth:receiverDepth??0}:{})}}:{}),...(paired&&leaf?{leafPocket:{width:leafWidth,depth:leafDepth}}:{}),profileId:k.frame.profile.id,jig,side,width,depth,centres:centres.trim().split(/[;\s]+/).map(x=>Number(x.replace(",",".")))};
  $: cad=draft.nemef?records.filter(c=>lockCadCurrent(draft.nemef,c)):[];
  $: proposed=cad.length?{...draft,nemef:{...draft.nemef,cad}}:draft;
  $: check=routingCheck(k,proposed);
  $: current=routingCheck(k);
  async function save(data){
    try{await setHingeRouting(data)}catch(error){toast.error(String(error))}
  }
</script>
{#if article}
  <section>
    <strong>{profile.manufacturer} · {article.detail}</strong>
    <div>{profile.width} × {profile.depth} mm · sponning {profile.sponning.width} × 17</div>
    {#each article.grooves as groove}<div>{groove}</div>{/each}
    {#if leaf&&!leaf.study}
      <p>{leaf.standard?"Deurblad "+leaf.width+" × "+leaf.height+" × "+leaf.thickness+" mm · onderruimte "+leaf.gap+" mm":"Geen tabelmaat. Alleen het kader wordt in 3D getoond. Voorbeeld 1032 × 2190 mm."}</p>
    {:else if !k.interior}
      <p>{profile.id==="provix-bu-4"?"Bovendorpel volgens detail 1.":"Alleen de stijlen volgen detail 6."} Controleer de andere randen afzonderlijk.</p>
    {/if}
    {#each glassCheck(k) as check}<div>{check.ok?"✓":"⚠"} {check.what}</div>{/each}
    <a target="_blank" rel="noreferrer" href={profile.sources[0]}>Brontekening ↗</a>
    {#if profile.id==="provix-bu-6"}
      <p>Detail 6 beschrijft de stijl. Het 3D-deurblad is een pasmodel met proefmaten en staat buiten de bestellijst. Controleer kop en dorpel afzonderlijk.</p>
    {/if}
    {#if article.usage==="door"}
      <details open>
        <summary>Scharniermal · kozijnstijl{leaf?" en deur":""}</summary>
        <label>Mal
          <select bind:value={jig}>
            {#each Object.entries(jigs) as [id,item]}<option value={id}>Urlings {id} · {item.length} mm</option>{/each}
          </select>
        </label>
        <small>Frees Ø{jigs[jig].cutter} · ring Ø{jigs[jig].ring} · R{jigs[jig].radius} · <a target="_blank" rel="noreferrer" href={jigs[jig].url}>Malfiche ↗</a></small>
        <label>Stijl vanaf {k.interior?"zijde A":"buiten"}
          <select bind:value={side}><option value="left">Links</option><option value="right">Rechts</option></select>
        </label>
        <label>Hartmaten vanaf bovenkant kader (mm)
          <input bind:value={centres} placeholder="Scheid met spaties"/>
        </label>
        <label>Freesbreedte vanaf open rand (mm)<input type="number" step=".1" bind:value={width}/></label>
        <label>Freesdiepte in stijl (mm)<input type="number" step=".1" bind:value={depth}/></label>
        {#if leaf}
          <label><input type="checkbox" bind:checked={paired}/> Ook het deurblad frezen</label>
          {#if paired}
            <label>Breedte vanaf open deurrand (mm)<input type="number" step=".1" bind:value={leafWidth}/></label>
            <label>Freesdiepte in deurblad (mm)<input type="number" step=".1" bind:value={leafDepth}/></label>
            {#if check.route?.leafPocket}
              <div>Deur · achterhout {check.route.leafPocket.remaining} mm</div>
              <div>Hart vanaf bovenkant deur · {check.route.leafPocket.localCentres.join(" / ")} mm</div>
            {/if}
          {/if}
        {/if}
        {#if paired&&leaf}
          <label><input type="checkbox" bind:checked={drill}/> Ivana 46679/46680 · voorboren</label>
          {#if drill}
            <a href="https://bouwshop-twente.nl/wp-content/uploads/2016/11/IVANA-VH-KOGELSCHARN-KOB.VERZ_.-89X89X3-MM-ROH-LOS-2863850-technische-tekening.pdf" target="_blank" rel="noreferrer">Gatenpatroon ↗</a>
            <p>4 gaten per scharnierhelft.  Controleer houtsoort en schroef.</p>
            <label>Voorboor Ø (mm)<input type="number" step=".1" bind:value={diameter}/></label>
            <label>Diepte vanaf freesbodem (mm)<input type="number" step=".1" bind:value={pilot}/></label>
            <label><input type="checkbox" bind:checked={pin}/> Dievenklauw op deur · opname in stijl</label>
            {#if pin}
              <label>Boordiepte Ø18 vanaf freesbodem (mm)<input type="number" step=".1" bind:value={receiverDepth}/></label>
              <small>Pen Ø10 · as 14,2 mm · opname 13,25 mm vanaf gesloten rand. Controleer passing.</small>
            {/if}
          {/if}
        {/if}
        {#if leaf}
          <label><input type="checkbox" bind:checked={lock}/> Slotkast en voorplaat aan sluitzijde</label>
          {#if lock}
            <label>Nemef-model<select bind:value={model}>{#each Object.keys(lockCases) as id}<option value={id}>{id}</option>{/each}</select></label>
            <a href="https://bouwshop-twente.nl/wp-content/uploads/2016/08/Montagehandleiding-Nemef-veiligheidsslot-4109-17.pdf" target="_blank" rel="noreferrer">Montageblad en productmatrix ↗</a>
            <label>Bovenkant slotkast vanaf bladkop (mm)<input type="number" step=".1" bind:value={caseTop}/></label>
            <label>Bovenkant voorplaat vanaf bladkop (mm)<input type="number" step=".1" bind:value={plateTop}/></label>
            <label>As vanaf {leaf.study?"buiten":"zijde B"} (mm)<input type="number" step=".1" bind:value={axis}/></label>
            {#if model==="4139"}
              <label>Montageblad 4139/17<select bind:value={sheetId}>
                <option value="">Productmatrix · 19 × 79 · onder Ø12</option>
                <option value="4139-17-12">4139/17 · 18 × 82 · onder Ø12</option>
                <option value="9413917531_A">9413917531_A · 18 × 82 · onder Ø18</option>
              </select></label>
              {#if revisionId==="4139-17-12"}
                <a target="_blank" rel="noreferrer" href="https://cdn.paqt.com/pkmapp-production-public/storage/app/public/product-files/4878/manuals/42-5920-2-1389699628.pdf#page=2">Nemef 4139/17 · figuur 3 Ø12 ↗</a>
              {/if}
              {#if setA}
                <a target="_blank" rel="noreferrer" href="https://static.gamma.nl/dam/392776/147">Nemef figuren 3 en 7 ↗</a>
                <p>Alleen voor de bijbehorende set. Kast Ø18 × 82 en cilinder tweemaal Ø18. Controleer het onderhart opnieuw.</p>
              {/if}
            {/if}
            {#if verified&&Number.isFinite(plateTop)}
              <details open={!!order}>
                <summary>Levering en productierevisie</summary>
                <label>EAN op verpakking<input inputmode="numeric" bind:value={ean} placeholder="13 cijfers"/></label>
                {#if articleCode}<p>Nemef {articleCode} · {model}/17</p>{/if}
                <label>Lot of ordernummer<input maxlength="32" bind:value={lot}/></label>
                <label>Productierevisie leverancier<input maxlength="32" bind:value={productionRev}/></label>
                <small>Gebruik de revisie van de geleverde partij. EAN en montageblad bepalen die niet. Laat alle velden leeg als de gegevens ontbreken.</small>
              </details>
              <label><input type="checkbox" bind:checked={useDrawing}/> Artikeltekening Nauta (TEK) · proef</label>
              {#if drawing}
                <a href={tek.url} target="_blank" rel="noreferrer">Maattekening {model}/17 ↗</a>
                <p>Kast {tek.height} × {tek.depth} × {tek.width} mm. Kruk {tek.spindle} en cilinder {+(tek.spindle+tek.pc).toFixed(2)} vanaf kop. Plaatgaten Ø5,5 op {tek.pitch} mm h.o.h.</p>
                <p>{model==="4139"?"As 51 op tekening, nominaal 50. Kies alleen het montageblad van de levering.":"Proefdiepte 83,3 volgens B + 2. Controleer uitsteek 20,5."}</p>
                <p>Neemt kastpositie en ingeschakelde kruk, schoten en tweede schroef over. Meet het eerste hart, de voorboordiepte en het onderhart apart. Controleer de kom opnieuw. Andere CAD-variant vervalt bij opslaan.</p>
                <button type="button" onclick={takeDrawing}>TEK-maten overnemen</button>
              {/if}
              {#key model+revisionId+String(drawing)}
                <LockCad pocket={check.route?.nemef} {model} {setA} {revisionId} {drawing} apply={applyCad}/>
              {/key}
              {#if mismatch}<p role="alert">{mismatch}</p>{/if}
              {#each records as c}
                <p>{kinds[c.kind]} · {c.article} · {c.revision} · {c.sha256.slice(0,12)} · {cad.includes(c)?"gekoppeld":"afwijkend, vervalt bij opslaan"} <button type="button" onclick={()=>{records=records.filter(r=>r!==c);mismatch=""}}>Ontkoppelen</button></p>
              {/each}
            {/if}
            <label>Ordermal en revisie<input maxlength="40" bind:value={template} placeholder="Nog niet gecontroleerd"/></label>
            <p>Controleer eindvorm en positie op het werkelijke slot. Alle invoer hieronder in mm vanaf de aangegeven rand.</p>
            <details>
              <summary>Meetwaarden omrekenen vanaf de mal</summary>
              <p>Meet het gatbeeld op ware grootte. Gebruik de hoogte van de volledige cilinderopening in de deur, inclusief beide afrondingen.</p>
              <label>Hoogte cilinderopening<input type="number" step=".01" bind:value={opening}/></label>
              <button type="button" disabled={!verified||!pc||!measured.tail} onclick={()=>tail=measured.tail}>Onderhart overnemen {measured.tail??"–"} mm</button>
              <label>Onderste schroefhart vanaf plaatvoet<input type="number" step=".01" bind:value={secondFromFoot}/></label>
              <label>Boordiepte vanaf onbewerkte deurkant<input type="number" step=".01" bind:value={totalDepth}/></label>
              <button type="button" disabled={!face||!measured.second||!measured.pilot} onclick={()=>{lower=measured.second;drillDepth=measured.pilot}}>Plaatkop {measured.second??"–"} · vanaf freesbodem {measured.pilot??"–"} mm overnemen</button>
              <small>Zet de betreffende boring aan. Controleer het resultaat en kies Frezingen toepassen.</small>
            </details>
            {#if verified}
              <label><input type="checkbox" bind:checked={pc}/> Kruk en cilinder · PC{model==="4119"?55:72} · as {drawing?tek.dm:50}</label>
              {#if pc}
                {#if !drawing||model!=="4139"}<a href="https://www.urlings.nl/wp-content/uploads/2022/08/5664000-voorpl-PC-mal.pdf" target="_blank" rel="noreferrer">Urlings PC-mal ↗</a>{/if}
                <label>Kruk vanaf bladkop<input type="number" step=".1" bind:value={y}/></label>
                <label>Hartafstand onderste tot bovenste cilinderboring<input type="number" step=".1" bind:value={tail}/></label>
              {/if}
              <label><input type="checkbox" bind:checked={cup}/> {revisionId?"Meegeleverde kom 4139/17":"VS4000-II"} in sluitstijl</label>
              {#if cup}
                {#if revisionId}
                  <p>Kommodel 192 × 25 controleren. Meet beide buitenste schroefharten vanaf de komkop. Zone C loopt 9,5 mm naar buiten en 10 mm naar binnen vanaf elk hart.</p>
                  <label>Kom boven vanaf bladkop<input type="number" step=".1" bind:value={start}/></label>
                  <label>Bovenste komhart<input type="number" step=".1" bind:value={firstCup}/></label>
                  <label>Onderste komhart<input type="number" step=".1" bind:value={lastCup}/></label>
                {:else}
                <a href="https://www.dexis-nl.nl/Platform/Import/GetFile?perfionID=9bf08ac8-a704-49e2-84fe-644dba9668c2" target="_blank" rel="noreferrer">Productblad 192 × 25 × 24 ↗</a>
                <label>Kom boven vanaf bladkop<input type="number" step=".1" bind:value={start}/></label>
                <label>Diepte rand<input type="number" step=".1" bind:value={lip}/></label>
                <label><input type="checkbox" bind:checked={stepped}/> Nemef D000088056/4 · twee dieptes</label>
                {#if stepped}
                  <a href="https://bouwshop-twente.nl/wp-content/uploads/2025/03/Handleiding-Nemef-VH-sluitkommen-VS-1200-VS-4000-II-VS-4228.pdf" target="_blank" rel="noreferrer">Montageblad · figuur 2 ↗</a>
                  <p>Ø22 · 150 mm vanaf 21 · midden 26 mm diep · uiteinden 10 mm diep. Bevestig de zonegrens op de ordermal.</p>
                  <label>Lengte per eindzone Z (mm)<input type="number" step=".1" bind:value={zEnd}/></label>
                {:else}
                <p>Oude proefcontour · vaste diepte 24 mm</p>
                <label>Uitname vanaf bovenkant kom<input type="number" step=".1" bind:value={offset}/></label>
                <label>Breedte uitname<input type="number" step=".1" bind:value={cupWidth}/></label>
                <label>Lengte uitname<input type="number" step=".1" bind:value={cupLength}/></label>
                {/if}
                {/if}
                <label><input type="checkbox" bind:checked={fit}/> Dag- en nachtschoot meten</label>
                {#if fit}
                  <p>Gesloten deur met 3 mm naad. Meet de vrije rechthoek per komopening en de zijdelingse afwijking tussen de hartlijnen. Positieve afwijking richting binnen of zijde B.</p>
                  {#each bolts as bolt,i}
                    <details open>
                      <summary>{i?"Nachtschoot":"Dagschoot"}</summary>
                      {#each boltFields as field}
                        <label>{field[1]}<input type="number" step=".1" bind:value={bolt[field[0]]}/></label>
                      {/each}
                    </details>
                  {/each}
                {/if}
              {/if}
            {:else}
              <p>PC-mal en sluitkom zijn alleen beschikbaar bij 4119 en 4139. Bij toepassen vervallen deze opties.</p>
            {/if}
            <label><input type="checkbox" bind:checked={face}/> Voorplaat voorboren · ordermaten</label>
            {#if face}
              <label>Eerste hart vanaf plaatkop<input type="number" step=".1" bind:value={upper}/></label>
              <label>Tweede hart vanaf plaatkop<input type="number" step=".1" bind:value={lower}/></label>
              <label>Voorboor Ø<input type="number" step=".1" bind:value={bore}/></label>
              <label>Diepte vanaf freesbodem<input type="number" step=".1" bind:value={drillDepth}/></label>
            {/if}
          {/if}
        {/if}
        {#if check.issue}<small>{check.issue}</small>{:else}
          <div>Achterhout {+check.route.remaining.toFixed(2)} mm · ringcorrectie {check.route.offset} mm</div>
          {#if check.route.nemef}
            <strong>Geen CNC-vrijgave</strong>
            {#if check.route.nemef.audit}
              {@const audit=check.route.nemef.audit}
              <details>
                <summary>Broncontrole /17 · {audit.errors.length} afwijkingen</summary>
                <p>{audit.source} · invoer / referentie in mm</p>
                {#each audit.checks as item}
                  <div>{item.name} · {item.actual??"–"} / {item.expected} · {item.status}</div>
                {/each}
                <p><a href={audit.trade} target="_blank" rel="noreferrer">Handelsmaat nachtschoot ↗</a></p>
                {#if audit.jig}
                  <p><a href={audit.jig.url} target="_blank" rel="noreferrer">U-cassette {audit.jig.sku} ↗</a></p>
                  {#if audit.jig.thickness}<a href="https://www.freesmal.nl/pdf/freesmal/slotkastmal.pdf" target="_blank" rel="noreferrer">Instructie freesmal ↗</a>{/if}
                {/if}
              </details>
            {/if}
            {#each check.route.nemef.holds as reason}<p>{reason}</p>{/each}
          {/if}
          {#each check.notes as note}<p>{note}</p>{/each}
        {/if}
        <button disabled={!!check.issue} onclick={()=>save(proposed)}>Frezingen toepassen</button>
      </details>
    {/if}
  </section>
{/if}
{#if k.hingeRouting}
  <p>{current.issue||("Actief · "+k.hingeRouting.centres.length+" frezingen · "+(k.hingeRouting.side==="left"?"links":"rechts"))}</p>
  <button onclick={()=>save(null)}>Frezingen verwijderen</button>
{/if}
<style>
 section{font-size:12px;line-height:1.55;padding:9px 0}
 label{display:block;margin:7px 0}
 input,select{box-sizing:border-box;width:100%;padding:5px;border:1px solid var(--border-color);border-radius:4px;background:var(--bg-panel);color:inherit}
 input[type="checkbox"]{width:auto}
 summary,button{cursor:pointer;font-weight:600;margin-top:8px}
 button{background:var(--amber);color:#182a36;border:0;border-radius:4px;padding:6px 9px}
 button:disabled{opacity:.55}
 a{color:inherit;text-decoration:underline}
 p{margin:4px 0;font-size:12px}
</style>