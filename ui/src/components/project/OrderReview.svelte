<script>
  import {referenceTests,species,reportHeader} from "../../lib/jointEvidence.js";
  import {glueTrial,glueSource,detailHeader} from "../../lib/jointDetail.js";
  import ToolPath from "./ToolPath.svelte";
  import {cornerTool} from "../../lib/millMotion.js";
  import {durationLabels,grades,woodSource} from "../../lib/penMaterial.js";
  import {daylight,extraRooms,smokeRoutes} from "../../lib/housing.js";
  import {spanCheck,spanOptions} from "../../lib/spanCheck.js";
  import {models} from "../../lib/lineInterface.js";
  import OrderSet from "./OrderSet.svelte";
  import ReferenceCheck from "./ReferenceCheck.svelte";
  import {sampleMill} from "../../lib/profilePaths.js";
  import {sampleJoint} from "../../lib/woodTrial.js";
  import {lineCsv} from "../../lib/lineSetup.js";
  import {lines,linePlan} from "../../lib/linePlan.js";
  import {woodTargets} from "../../lib/woodPost.js";
  import {centralDemand,aggregate,frameAudit,evidence,measured,fasteners,air,passage} from "../../lib/frameAudit.js";
  import {requestFor} from "../../lib/jigRequest.js";
  import {onDestroy} from "svelte";
  import {compareJig,review,gaps,labels,references} from "../../lib/orderReview.js";
  import {drillPost} from "../../lib/drillPost.js";
  import {fileDigest} from "../../lib/partPlan.js";
  let {row,plan,exportFile,revision}=$props();
  const hs=$derived(row.production.hsInstallation);
  const wood=$derived(!!row.k.frame.material?.wood);
  const pane=$derived(row.production.glassList.find(g=>g.pieceId===f.pane));
  const glass=$derived(pane?.thicknessMm);
  let f=$state({}),m=$state({}),error=$state(""),match=$state.raw(null),busy=$state(false);
  let worker,timer,seq=0;
  function cancel(){
    seq++;clearTimeout(timer);worker?.terminate();busy=false;
  }
  onDestroy(cancel);
  async function compare(file){
    if(!file)return;
    cancel();match=null;error="";busy=true;
    const run=seq;
    try{
      const hash=await fileDigest(file),bytes=new Uint8Array(await file.arrayBuffer());
      if(run!==seq)return;
      worker=new Worker(new URL("../../lib/hsCad.worker.js",import.meta.url),{type:"module"});
      worker.onmessage=({data})=>{
        if(seq!==run)return;
        cancel();
        try{
          if(data.error)throw Error(data.error);
          match=compareJig(hs,data.doc,hash);
        }catch(e){error=e.message}
      };
      worker.onerror=()=>{cancel();error="CAD-lezer kon niet starten."};
      timer=setTimeout(()=>{cancel();error="CAD-controle duurt te lang."},90000);
      worker.postMessage({ext:file.name.split(".").at(-1).toLowerCase(),bytes},[bytes.buffer]);
    }catch(e){if(run===seq){cancel();error=String(e)}}
  }
  const request=$derived(requestFor(hs,plan.mark,revision,row.k.frame.profile?.id));
  const openings=$derived(f.housing&&f.calcDay&&f.dayGeometry?[daylight(f.groupGeometry),daylight(f.roomGeometry)]:null);
  const computed=$derived({
    openings,
    span:wood&&f.span?spanCheck(f):null,
    central:f.housing&&f.central?centralDemand(f.areas):null,
    average:f.calcU?aggregate(f.thermalRows,true)?.value:f.average,
    vgDay:openings?openings[0].value:f.calcDay?aggregate(f.groupRows)?.value:f.vgDay,
    vrDay:openings?openings[1].value:f.calcDay?aggregate(f.roomRows)?.value:f.vrDay
  });
  const tests=$derived([...review(wood,glass,{...f,...computed},plan.metrics.uw),...frameAudit(wood,f,plan,pane)]);
  const records=$derived(evidence(wood,f));
  let restoreError=$state("");
  const basis=$derived(JSON.stringify({frame:row.k,revision}));
  async function restore(file){
    if(!file)return;
    try{
      if(file.size>8*1024*1024)throw Error("Rapport groter dan 8 MiB.");
      const data=JSON.parse(await file.text());
      if(data.basis!==basis||data.release!==false)throw Error("Controleer project, kozijn en revisie. De opgeslagen basis wijkt af.");
      for(const obj of [data.inputs,data.machine]){
        if(!obj||typeof obj!=="object"||Array.isArray(obj)||Object.entries(obj).some(([k,v])=>
          ["__proto__","prototype","constructor"].includes(k)||!["number","string","boolean"].includes(typeof v)))
          throw Error("Ongeldige invoer in toetsrapport.");
      }
      cancel();match=null;error="";restoreError="";
      f=data.inputs;m=data.machine;
    }catch(e){restoreError=e.message}
  }
  const batch=$derived(linePlan(plan,m,hs));
  const post=$derived(drillPost(plan.parts,m));
  function download(){
    const report={basis,computed,batch,records,request,frame:plan.frame,mark:plan.mark,revision,units:"mm",release:false,
      scope:"Deelcontrole, geen vrijgave. Opspanning, gereedschapsbaan en resterende eisen open.",
      inputs:f,glass,tests,hardware:hs?.input,jig:match,comparisonError:error,machine:m,post,warnings:plan.warnings};
    exportFile(plan.mark.replace(/[^a-zA-Z0-9_-]/g,"_")+"-toets.json",JSON.stringify(report,null,2),"application/json");
  }
</script>

{#snippet yesNo(key,title)}
  <label>{title}<select bind:value={f[key]}><option value="">Kies</option><option value="ja">Ja</option><option value="nee">Nee</option></select></label>
{/snippet}
{#snippet fields(target,list)}
  <div class="fields">
    {#each list as [key,title]}
      <label>{title}<input type="number" min="0" step="any" bind:value={target[key]}/></label>
    {/each}
  </div>
{/snippet}
<details class="review">
  <summary>Ordercontrole · KVT, Bbl en boorsimulatie</summary>
  <p>Deeltoets voor {plan.mark}. Invoer geldt voor deze sessie en dit detail. Bewaar het rapport vóór wisselen. Productievrijgave geblokkeerd.</p>
  <label>Order, detail en bewijsstuk<input bind:value={f.source}/></label>
  {#if hs}
    <h4>{references[hs.input.system]}</h4>
    {#if request}
      <p>{request.limit} <a href={request.url} target="_blank" rel="noreferrer">Bronblad ↗</a></p>
      <button onclick={()=>exportFile(hs.input.system+"-malverzoek.txt",request.text,"text/plain")}>Conceptaanvraag ordermal ↓</button>
    {/if}
    {#if hs.input.mount?.jig && hs.installed}
      <label>Herlees de oorspronkelijke mal met automatische laagkeuze
        <input type="file" accept=".dxf,.dwg,.step,.stp" onchange={e=>{compare(e.currentTarget.files[0]);e.currentTarget.value=""}}/>
      </label>
      {#if busy}Vergelijken…{/if}
      {#if error}<p role="alert">{error}</p>{/if}
      {#if match}
        <p>{match.cad.drills.length} boringen · {match.cad.axes.length} assen · {match.cad.pockets.length} groeven</p>
        {#each match.issues as issue}<p class="issue">{issue}</p>{:else}Herkende maten en SHA-256 komen overeen. Controleer herkomst en revisie.{/each}
      {/if}
    {:else}<p class="issue">Ordermal ontbreekt of montage ongeldig. Koppel de bron in de beslagstudie.</p>{/if}
  {/if}
  {#if wood}
    <h4>KVT · hout · maten in mm</h4>
    {#if plan.shape?.shapeType&&plan.shape.shapeType!=="rectangular"}{@render fields(f,[["areaShape","Werkelijk oppervlak m²"]])}{/if}
    <details>
      <summary>KVT 30 · maximale overspanning tussenstijl of tussendorpel</summary>
      <label><input type="checkbox" bind:checked={f.span}/> Overspanning berekenen</label>
      {#if computed.span}
        <p>Beoordeel één onderdeel per rapport. Kies de profielvorm uit <a href="https://kvt-online.nl/het-eindproduct/30-toelaatbare-afmetingen-van-kozijnen/" target="_blank" rel="noreferrer">katern 30</a>. Bij afwijkende profilering geldt de grotere sponning. Controleer de stuwdruk met NB.4 van de nationale bijlage NEN-EN 1991-1-4.</p>
        <label>Tabel<select bind:value={f.table}><option value="">Kies</option>{#each spanOptions as opt}<option value={opt[0]}>{opt[1]}</option>{/each}</select></label>
        {@render fields(f,[["memberWidth","Hout in aanzicht"],["memberDepth","Houtdiepte"],["adjacentA","Vak links of onder"],["adjacentB","Vak rechts of boven"],["spanLength","Overspanning in de dag"],["wind","Stuwdruk kN/m²"],["glassLoad","Glasgewicht kg/m²"]])}
        <label><input type="checkbox" bind:checked={f.spanBasis}/> Hout minimaal C24, profielvorm en uitgangspunten van KVT 12, 15 en 18 gecontroleerd</label>
        <p>Gemiddelde vakmaat {computed.span.mean??"—"} mm · tabel {computed.span.published??"—"} mm · ontwerpgrens {computed.span.limit??"—"} mm</p>
        {#if computed.span.note}<p>{computed.span.note}</p>{/if}
        {#if computed.span.issue}<p class="issue">{computed.span.issue}</p>{/if}
        {#each computed.span.points as point}<div>{point.mean} mm · {point.wind} kN/m² → {point.mm} mm{point.design!==point.mm?" · ontwerp "+point.design+" mm":""}</div>{/each}
      {/if}
    </details>
    <div class="fields">
      <label>Ruit<select bind:value={f.pane} onchange={()=>{for(const key of ["height","width","back","bearing","tape","clearance"])delete f[key]}}><option value="">Kies ruit</option>{#each row.production.glassList as g}<option value={g.pieceId}>{g.pieceId} · {g.thicknessMm} mm</option>{/each}</select></label>
      <label>Beglazing<select bind:value={f.side}><option value="">Kies</option><option>binnen</option><option>buiten</option></select></label>
    </div>
    {@render fields(f,[["height","Sponninghoogte"],["back","Achterhout"],["width","Sponningbreedte"],["bearing","Glaslatoplegging"],["tape","Band totaal"],["clearance","Omtrekspeling min."]])}
    <details>
      <summary>KVT 12 · bevestiging en beluchting per glasvlak</summary>
      <label>Glaslat<select bind:value={f.fix}><option value="">Kies</option><option>nagel</option><option>schroef</option></select></label>
      {#if f.fix}{@render fields(f,fasteners)}{/if}
      {#if f.side==="binnen"}
        <label>Beluchting raam of (hef)schuifdeur<select bind:value={f.air}><option value="">Kies</option><option value="gat">Rond gat</option><option value="slot">Rechthoekige sleuf</option></select></label>
        {#if f.air}
          {@render fields(f,air)}
          {@render fields(f,f.air==="gat"?[["airW","Gat Ø"],["spacing","Grootste h.o.h."]]:[["airW","Sleufbreedte"],["airL","Sleuflengte"]])}
          <p>Identieke vrije openingen. Controleer laagste punt en uitmonding boven het watervoerende vlak.</p>
        {/if}
      {:else if f.side==="buiten"}<p>Controleer de uitmonding van de beluchting afzonderlijk.</p>{/if}
    </details>
    <details>
      <summary>KVT 12.3 en 12.9 · latlengten en steunblokjes</summary>
      <label><input type="checkbox" bind:checked={f.detail}/> Latten en steunblokjes toetsen</label>
      {#if f.detail}
        {@render fields(f,[["rebateWidth","Sponningmaat horizontaal"],["hBead","Horizontale glaslat"],["beadH","Hoogte aan glaszijde"]])}
        {#if f.side==="binnen"}{@render fields(f,[["rebateHeight","Sponningmaat verticaal"],["bead","Glaslatdikte"],["vBead","Verticale glaslat"]])}
        {:else if f.side==="buiten"}
          {@render fields(f,[["noseLength","Neuslatlengte"],["noseGap","Aansluiting verticale lat"],["airGap","Vrij boven dorpel"],["projection","Vrij voor dorpel"]])}
          <label>Neuslatbevestiging<select bind:value={f.noseFix}><option value="">Kies</option><option>nagel</option><option>bolkopschroef</option></select></label>
          {@render fields(f,[["noseDia","Diameter"],["noseT","Neuslatdikte"],["noseFast","Lengte bevestiger"],["noseA","Eindafstand A"],["noseB","Eindafstand B"],["nosePitch","Grootste h.o.h."]])}
        {/if}
        <label>Steunblokjes · kies de belaste ruitrand<select bind:value={f.edge}><option value="">Kies</option><option>onder</option><option>zijkant</option></select></label>
        <label>Materiaal steunblokje<select bind:value={f.blockMaterial}><option value="">Kies</option><option>kunststof</option><option>rubber</option></select></label>
        <p>Gebruik de steunreactie en effectieve contactoppervlakte van het zwaarst belaste blokje. Controleer materiaalsoort, verenigbaarheid en ondersteuning van alle glasbladen. Vanaf 5 m² is de tabel voor bloklengte niet toepasbaar.</p>
        {@render fields(f,[["blockWidth","Blokbreedte"],["blockThickness","Blokdikte"],["blockGap","Lokale speling"],["shore","Shore A"],["reaction","Steunreactie N"],["contact","Contactoppervlak mm²"]])}
        {@render fields(f,[["blockLength","Lengte steunblokje"],["blockA","Hoek tot blok A"],["blockB","Hoek tot blok B"]])}
      {/if}
    </details>
    <details>
      <summary>KVT 63 · nameting van het gerede product</summary>
      <label><input type="checkbox" bind:checked={f.bay}/> Vak nameten</label>
      {#if f.bay}{@render fields(f,[["bayW","Dagmaat breedte"],["measuredW","Gemeten breedte vak"],["bayH","Dagmaat hoogte"],["measuredH","Gemeten hoogte vak"]])}{/if}
      {@render fields(f,measured)}
      {#if !plan.shape?.shapeType||plan.shape.shapeType==="rectangular"}{@render fields(f,[["d1","Diagonaal A"],["d2","Diagonaal B"]])}{/if}
      <label><input type="checkbox" bind:checked={f.leaf}/> Beweegbaar deel meten</label>
      {#if f.leaf}{@render fields(f,[["lw","Vleugelbreedte"],["lh","Vleugelhoogte"],["leafTwist","Scheluwte vleugel"],["ld1","Vleugeldiagonaal A"],["ld2","Vleugeldiagonaal B"]])}{/if}
    </details>
    <details>
      <summary>KVT 12.9 · stelblokjes en neuslatblokjes</summary>
      <label><input type="checkbox" bind:checked={f.setting}/> Stelblokjes rond de gekozen ruit controleren</label>
      {#if f.setting}
        <label>Materiaal<select bind:value={f.setMaterial}><option value="">Kies</option><option>kunststof</option><option>rubber</option></select></label>
        {@render fields(f,[["setL","Lengte"],["setW","Breedte"],["setT","Dikte"],["setGap","Lokale speling"],["setShore","Shore A"]])}
        <p>Controleer verenigbaarheid met de beglazing. Toets bij een dragende functie ook als steunblokje.</p>
      {/if}
      {#if f.side==="buiten"}
        <label>Neuslatblokje<select bind:value={f.noseBlock}><option value="">Kies</option><option>blok</option><option>schijf</option></select></label>
        {#if f.noseBlock}
          {@render fields(f,[["noseShore","Shore A"],["noseBlockT","Dikte"]])}
          {@render fields(f,f.noseBlock==="schijf"?[["noseBlockD","Diameter"]]:[["noseBlockL","Lengte"],["noseBlockW","Breedte"]])}
          <p>Controleer kunststof of CR-rubber en het dragende vlak van de neuslat.</p>
        {/if}
      {/if}
    </details>
    <label>Naden bij afhangen<select bind:value={f.type} onchange={()=>{for(let i=0;i<4;i++)delete f["gap"+i]}}>
      <option value="">Beslagspecifiek / overig</option>{#each Object.keys(gaps) as type}<option>{type}</option>{/each}
    </select></label>
    {#if gaps[f.type]}{@render fields(f,labels(f.type).map((title,i)=>["gap"+i,title]))}{/if}
  {/if}
  <h4>Bbl · toepassingsgebied</h4>
  <label><input type="checkbox" bind:checked={f.housing} onchange={()=>{delete f.replacement;delete f.u}}/> Nieuwbouw woonfunctie · reguliere thermische schil</label>
  {#if f.housing}
    <details>
      <summary>Bbl 4.17–4.18 · niet-bezwijken bij brand</summary>
      <p>Toets de dragende constructie. Beoordeel brand- en rookwering van het kozijn afzonderlijk.</p>
      {@render yesNo("fireRouteLoad","Vloer, trap of hellingbaan boven of onder vluchtroute bij brand in ander subbrandcompartiment, uitgezonderd buitenvloer art. 4.175?")}
      {#if f.fireRouteLoad==="ja"}{@render fields(f,[["fireRouteTime","Aangetoonde tijd route in minuten"]])}{/if}
      {@render yesNo("fireStructure","Bezwijkrisico door ander brandcompartiment volgens lid 2, na uitzondering voor aangrenzend subbrandcompartiment of buitenruimte?")}
      {#if f.fireStructure==="ja"}
        {@render fields(f,[["fireFloorHeight","Hoogste vloer verblijfsgebied boven meetniveau in mm"],["fireMinutes","Aangetoonde tijd constructie in minuten"]])}
        {#if f.fireFloorHeight<=7000}
          {@render fields(f,[["firePermanent","Permanente vuurbelasting MJ/m² voor eventuele verkorting"]])}
          <label>Rapport NEN 6090<input bind:value={f.fireLoadDoc}/></label>
        {/if}
      {/if}
      {#if f.fireRouteLoad==="ja"||f.fireStructure==="ja"}<label>Rapport brandcombinaties en bepalingsmethode<input bind:value={f.fireStabilityDoc}/></label>{/if}
    </details>
    <details>
      <summary>Bbl 4.12–4.14 · constructieve veiligheid</summary>
      <p>Neem per geval de maatgevende ontwerpwaarden uit de berekening over. Gebruik voor Ed en Rd dezelfde eenheid. Leg eenheid, ontwerplevensduur en combinatie vast in de rapportverwijzing.</p>
      {@render yesNo("collapse","Kan bezwijken een andere constructie buiten de directe nabijheid doen bezwijken?")}
      {@render yesNo("impactScope","Onderdeel van dak of vloerafscheiding?")}
      {#each [["fund","Fundamenteel"],["collapse","Buitengewoon"],["impactScope","Stootbelasting"]] as [key,title]}
        {#if key==="fund"||f[key]==="ja"}
          {@render fields(f,[[key+"Ed",title+" · Ed"],[key+"Rd",title+" · Rd"]])}
          <label>{title} · rapport<input bind:value={f[key+"Doc"]}/></label>
        {/if}
      {/each}
      <label>Rapport bepalingsmethode · hout volgens NEN-EN 1995<input bind:value={f.frameMethod}/></label>
      {@render yesNo("structGlass","Constructief glas binnen NEN 2608?")}
      {#if f.structGlass==="ja"}<label>Rapport glas<input bind:value={f.glassMethod}/></label>{/if}
    </details>
    <p>Vul waarden uit de berekeningen in. Ae is de equivalente daglichtoppervlakte volgens NEN 2057. Gebruik de ventilatiecapaciteit volgens NEN 1087.</p>
    <label><input type="checkbox" bind:checked={f.cooking}/> Kookopstelplaats in deze ruimte en dit gebied</label>
    {@render fields(f,[["u","U element"],["vg","Gebied m²"],["vgVent","Gebied dm³/s"],["vr","Ruimte m²"],["vrVent","Ruimte dm³/s"]])}
    <label><input type="checkbox" bind:checked={f.calcU}/> Gebouwgemiddelde uit de elementstaat berekenen</label>
    {#if f.calcU}
      <p>Plak alle meetellende ramen, deuren en kozijnen. Eén regel per type, gescheiden door tab of puntkomma. Controleer toepasselijkheid en eventuele uitzonderingen vooraf.</p>
      <label>Aantal · oppervlakte per stuk m² · U volgens NTA 8800<textarea bind:value={f.thermalRows} placeholder="2;1,8;1,3"></textarea></label>
      {#if computed.average==null}<p>Vul alle drie de kolommen per regel in.</p>{/if}
    {:else}{@render fields(f,[["average","U gemiddeld gebouw"]])}{/if}
    <label><input type="checkbox" bind:checked={f.calcDay}/> Ae optellen per daglichtopening</label>
    {#if f.calcDay}
      <label><input type="checkbox" bind:checked={f.dayGeometry}/> Bbl 4.147 · bereken Ad uit rechthoekige verticale daglichtopeningen</label>
      {#if openings}
        <p>Per regel met puntkomma’s of tabs. Vul vrije breedte, onderkant en bovenkant vanaf vloer en afstand vanaf buitenkant gevel tot perceelgrens in mm in. Meet waar van toepassing tot het hart van openbare weg, water of groen. Daarna volgen de kleinste toegepaste α in graden, Cb en Cu uit de NEN 2057-berekening.</p>
        <div class="fields">
          <label>Gebied · b, onder, boven, afstand, α, Cb, Cu<textarea bind:value={f.groupGeometry} placeholder="1200;400;2100;2500;20;0,7;1"></textarea></label>
          <label>Ruimte · b, onder, boven, afstand, α, Cb, Cu<textarea bind:value={f.roomGeometry} placeholder="1200;400;2100;2500;20;0,7;1"></textarea></label>
        </div>
        {#each openings as study,i}
          <p>{i?"Ruimte":"Gebied"} · {study.issue??("Ae "+study.value.toFixed(4)+" m²")}</p>
          {#each study.rows??[] as r}<div>#{r.line} · Ad {r.ad.toFixed(4)} m² · Ae {r.ae.toFixed(4)} m² {r.reason}</div>{/each}
        {/each}
      {:else}
      <p>Per opening één regel met doorlaat Ad in m², belemmeringsfactor Cb en reductiefactor Cu volgens NEN 2057. Scheid door tab of puntkomma.</p>
      <div class="fields">
        <label>Gebied · Ad, Cb, Cu<textarea bind:value={f.groupRows} placeholder="2;0,7;1"></textarea></label>
        <label>Ruimte · Ad, Cb, Cu<textarea bind:value={f.roomRows} placeholder="2;0,7;1"></textarea></label>
      </div>
      {/if}
      {#if computed.vgDay==null||computed.vrDay==null}<p>Controleer alle regels en factoren voor gebied en ruimte.</p>{/if}
    {:else}{@render fields(f,[["vgDay","Ae gebied m²"],["vrDay","Ae ruimte m²"]])}{/if}
    <details>
      <summary>Bbl · gevarenzone, spuivoorziening, bereikbaarheid en vocht</summary>
      {@render yesNo("stair","Deur op gemeenschappelijke vluchtroute naar trappenhuis van woongebouw")}
      {#if f.stair==="ja"}{@render yesNo("against","Draait tegen de vluchtrichting in")}{/if}
      <label>Geopend boven<select bind:value={f.road}><option value="">Kies</option><option value="auto">Weg open voor motorvoertuigen</option><option value="strook">Aangrenzende strook van 600 mm</option><option value="overig">Weg gesloten voor motorvoertuigen</option><option value="geen">Buiten deze zones</option></select></label>
      {#if f.road&&f.road!=="geen"}
        <label>Onderdeel in geopende stand<select bind:value={f.roadPart}><option value="">Kies</option><option value="raam">Raam</option><option value="deur">Deur</option><option value="nooddeur">Nooddeur</option></select></label>
        {@render fields(f,[["roadHeight","Laagste onderzijde boven weg of strook mm"],["roomArea","Vloeroppervlakte ruimte bij deur m²"]])}
      {/if}
      {@render fields(f,[["spuiCount","Te openen ramen en deuren naar eigen buitenruimte samen per verblijfsruimte"]])}
      <p>Tel alle te openen ramen mee. Voor deuren telt alleen een deur naar een buitenruimte die bij de woning hoort.</p>
      <label>Bereikbaar volgens NEN 5087 in niet-gemeenschappelijke ruimte<select bind:value={f.reachable}><option value="">Kies</option><option value="ja">Ja</option><option value="nee">Buiten toepassingsgebied</option></select></label>
      <label>Onderbouwing bereikbaarheid en eventuele klassering<input bind:value={f.reachRef}/></label>
      {#if f.reachable==="ja"}{@render fields(f,[["resistance","Weerstandsklasse NEN 5096"]])}{/if}
      <label>Uitwendige scheiding verblijfsgebied, toilet of badruimte<select bind:value={f.envelope}><option value="">Kies</option><option value="ja">Ja</option><option value="nee">Buiten lid 1</option></select></label>
      <label>Rapport waterdichtheid NEN 2778 of motivatie<input bind:value={f.waterRef}/></label>
    </details>

    <details>
      <summary>Bbl 4.122–4.128 · centrale ventilatie en toevoer</summary>
      <label><input type="checkbox" bind:checked={f.central}/> Centrale voorziening voor meerdere verblijfsgebieden</label>
      {#if f.central}
        <label>Alle aangesloten gebieden, één per regel. Vul oppervlakte in m² en kookplaats (1 ja, 0 nee) in, gescheiden door puntkomma of tab.<textarea bind:value={f.areas} placeholder="25;1"></textarea></label>
        {#if computed.central}<p>Som {+computed.central.sum.toFixed(3)} dm³/s · zwaarste gebied {+computed.central.peak.toFixed(3)} dm³/s</p>
        {:else}<p>Vul alle aangesloten gebieden in.</p>{/if}
        {@render fields(f,[["centralFlow","Centrale capaciteit dm³/s"]])}
      {/if}
      <details>
        <summary>Bbl 4.125 · ventilatie overige ruimten</summary>
        <p>Selecteer de aanwezige ruimten. Geef per type de maatgevende ruimte op volgens NEN 1087. Toets overige ruimten en bijzondere luchtstromen afzonderlijk.</p>
        {#each extraRooms as [key,title]}
          <label><input type="checkbox" bind:checked={f[key+"Active"]}/> {title}</label>
          {#if f[key+"Active"]}
            {@render fields(f,[[key+"Area","Vloer m²"],[key+"Flow","Capaciteit dm³/s"]])}
            {@render yesNo(key+"Fixed","Niet-afsluitbaar")}
            {#if key==="hall"||key==="waste"}
              {@render yesNo(key+"In","Rechtstreekse toevoer van buiten")}
              {@render yesNo(key+"Out","Rechtstreekse afvoer naar buiten")}
            {/if}
          {/if}
        {/each}
      </details>
      <label>Sanitaire ruimte<select bind:value={f.wet}><option value="">Kies</option><option value="geen">Geen</option><option value="wc">Toiletruimte</option><option value="bad">Badruimte, eventueel met toilet</option></select></label>
      {#if f.wet==="wc"||f.wet==="bad"}{@render fields(f,[["wetFlow","Capaciteit sanitair dm³/s"]])}{@render yesNo("wetOut","Rechtstreekse afvoer naar buiten")}{/if}
      <label>Toevoer gekozen verblijfsgebied<select bind:value={f.supply}><option value="">Kies</option><option value="standen">Natuurlijk met vaste standen</option><option value="traploos">Natuurlijk traploos</option><option value="mechanisch">Mechanisch</option><option value="anders">Overig · regelbaarheid apart toetsen</option></select></label>
      {#if f.supply!=="mechanisch"}<label><input type="checkbox" bind:checked={f.mechanical}/> Mechanisch ventilatiesysteem aanwezig</label>{/if}
      {#if f.supply==="mechanisch"||f.mechanical}{@render yesNo("manualOff","Handmatig uit te schakelen bij externe calamiteit")}{/if}
      {#if f.supply}
        <p>Gebruik de capaciteiten van de volledige voorziening in dm³/s en waarden volgens NEN 1087. Controleer luchtstromingsrichting en de toepasselijke uitzonderingen apart.</p>
        <label><input type="checkbox" bind:checked={f.transfer}/> Overstroom toegestaan tussen niet-gemeenschappelijke ruimten van dezelfde woonfunctie</label>
        {@render fields(f,[["fresh","Direct van buiten"],["velocity","Luchtsnelheid leefzone m/s"],["dilution","Verdunningsfactor"]])}
        {#if f.cooking}{@render fields(f,[["exhaust","Directe kookafvoer"]])}{/if}
        <label><input type="checkbox" bind:checked={f.facade}/> Verplichte gevelopeningen · loodrechte afstand tot grens of hart openbare weg, water of groen</label>
        {#if f.facade}{@render fields(f,[["inDistance","Toevoer mm"],["outDistance","Afvoer mm"]])}{/if}
        {#if f.supply!=="anders"}{@render fields(f,[["low","Laagste stand"],["high","Hoogste stand"]])}{/if}
        {#if f.supply==="mechanisch"}
          <label>Dichtstand aanwezig<select bind:value={f.shut}><option value="">Kies</option><option value="ja">Ja</option><option value="nee">Nee</option></select></label>
          {@render fields(f,[["middleM","Extra regelstand dm³/s"]])}
        {/if}
        {#if f.supply==="standen"}{@render fields(f,[["middleA","Instelstand A"],["middleB","Instelstand B"]])}{/if}
      {/if}
    </details>
    <details>
      <summary>Brand, rook en vluchten · reguliere woning</summary>
      <p>Tabel 4.212 rij 1d. Controleer de vereiste weerstand van de volledige scheiding apart. Gebruik bij zorg en kamergewijze verhuur een projectspecifieke beoordeling.</p>
      {@render yesNo("autoEscape","Automatische deur of toegangs- of uitgangscontrole op vluchtroute")}
      {#if f.autoEscape==="ja"}{@render yesNo("escapeClear","Vluchten blijft onbelemmerd")}{/if}
      {@render yesNo("pressureDoor","Deur naar overdruktrappenhuis")}
      {#if f.pressureDoor==="ja"}
        {@render yesNo("slidingEscape","Schuifdeur")}
        {#if f.slidingEscape==="nee"}{@render yesNo("pushSign","Aanduiding aanwezig dat hard duwen nodig kan zijn")}{/if}
      {/if}
      <details>
        <summary>Bbl 4.43–4.44 · brand- en rookklasse reguliere woonfunctie</summary>
        <p>Toets per oppervlak van een raam, deur of kozijn. Beoordeel vrijstellingen, zorgfuncties en hoogbouw afzonderlijk. Voer de hoofdklasse en rookklasse afzonderlijk in.</p>
        {@render yesNo("insideClass","Grenst aan binnenlucht")}
        {#if f.insideClass==="ja"}
          <label>Binnenoppervlak<select bind:value={f.classElement}><option value="">Kies</option><option value="deurblad">Beweegbaar deurblad</option><option value="overig">Kozijn of raam</option></select></label>
          <label>Route<select bind:value={f.classRoute}><option value="">Kies</option><option value="extra">Extra beschermd</option><option value="beschermd">Beschermd</option><option value="overig">Overig</option></select></label>
          {#if f.classRoute==="beschermd"}{@render yesNo("apartment","Woonfunctie in woongebouw")}{/if}
          {#if f.classElement==="deurblad"&&f.classRoute==="extra"}
            {@render yesNo("innerDoorException","Inwendige deur op verbinding uit 4.43 lid 3a of 3b")}
            {#if f.innerDoorException==="ja"}<label>Onderbouwing route<input bind:value={f.doorRouteDoc}/></label>{/if}
          {/if}
          <label>Brandklasse binnen<input bind:value={f.innerFire} placeholder="B"/></label>
          <label>Rookklasse binnen<input bind:value={f.innerSmoke} placeholder="s2"/></label>
          <label>Classificatierapport binnen<input bind:value={f.innerDoc}/></label>
        {/if}
        {@render yesNo("outsideClass","Grenst aan buitenlucht")}
        {#if f.outsideClass==="ja"}
          <label>Brandklasse buiten<input bind:value={f.outerFire} placeholder="D"/></label>
          {@render fields(f,[["topClass","Bovenkant onderdeel boven meetniveau mm"]])}
          <label>Classificatierapport buiten<input bind:value={f.outerDoc}/></label>
          {#if f.topClass>30000}<label>Projecttoets hoogbouw<input bind:value={f.highDoc}/></label>{/if}
        {/if}
      </details>
      {@render yesNo("spread","Bbl 4.53 · traject vanuit een brandcompartiment van een reguliere woning")}
      {#if f.spread==="ja"}
        <label>Bestemming<select bind:value={f.spreadTo}><option value="">Kies</option><option value="compartiment">Ander brandcompartiment</option><option value="extra">Besloten extra beschermde vluchtroute</option><option value="veiligheid">Niet-besloten veiligheidsvluchtroute</option><option value="lift">Liftschacht volgens lid 1</option></select></label>
        {@render fields(f,[["spreadMinutes","WBDBO traject in minuten"],["spreadHeight","Hoogste vloer verblijfsgebied in gebouw boven meetniveau mm"],["spreadLoad","Permanente vuurbelasting MJ/m²"]])}
        <label>Rapport NEN 6090 traject<input bind:value={f.spreadLoadDoc}/></label>
        <label>NEN 6068 en aanvullende hoogbouweisen<input bind:value={f.spreadDoc}/></label>
        {@render yesNo("mirrorPlot","Aangrenzend perceel volgens 4.54 lid 2")}
        {#if f.mirrorPlot==="ja"}
          <p>Alleen voor evenwijdige grenzen en loodrechte afstanden. Controleer het volledige brandtraject in het rapport.</p>
          <label>Spiegelas<select bind:value={f.mirrorAxis}><option value="">Kies</option><option value="grens">Perceelsgrens</option><option value="hart">Hart weg, water, groen of perceel volgens lid 2</option></select></label>
          {#if f.mirrorAxis==="hart"}{@render fields(f,[["plotWidth","Breedte tussen grenzen mm"]])}{/if}
          {@render fields(f,[["plotDistance","Eigen gevel tot grens mm"],["mirrorDistance","Rapportafstand tot spiegelgevel mm"],["ownMinutes","Aandeel eigen gevel min"],["mirrorMinutes","Aandeel spiegelgevel min"]])}
        {/if}
      {/if}
      {@render yesNo("compartment","Scheiding met eisen volgens Bbl 4.60–4.62, tabel 4.56 rij 1c")}
      {#if f.compartment==="ja"}
        <p>Vink per richting alle toepasselijke trajecten aan. Gebruik de NEN 6075-classificatie van de complete scheiding. Een productklasse van alleen de deur is onvoldoende.</p>
        {#each smokeRoutes as [key,title,article,limit]}
          <label><input type="checkbox" bind:checked={f[key+"Apply"]}/> {title} · {limit}</label>
          {#if f[key+"Apply"]}
            <label>{article} · aangetoond<select bind:value={f[key+"Class"]}><option value="">Onbekend</option><option>Ra</option><option>R200</option><option value="geen">Onvoldoende</option></select></label>
            <label>NEN 6075-rapport en richting<input bind:value={f[key+"Report"]}/></label>
          {/if}
        {/each}
        {#if f.intoProtectedApply}
          {@render fields(f,[["fireSeal","Branddoorslag op vlamdichtheid in minuten"]])}
          <label>NEN 6068-rapport branddoorslag<input bind:value={f.fireSealRef}/></label>
        {/if}
        {@render yesNo("protectedInside","Beschermd subbrandcompartiment naar andere ruimte in hetzelfde brandcompartiment")}
        {#if f.protectedInside==="ja"}
          {@render fields(f,[["wbdbo","WBDBO in minuten"]])}
          <label>NEN 6068-rapport WBDBO<input bind:value={f.wbdboRef}/></label>
        {/if}
      {/if}
      {@render yesNo("firePart","Beweegbaar deel in inwendige scheiding met eis aan branddoorslag, WBDBO of rookdoorgang")}
      {#if f.firePart==="ja"}
        {@render yesNo("entrance","Toegangsdeur van de woonfunctie")}
        <label>Zelfsluiting<select bind:value={f.closing}><option value="">Kies</option><option value="geen">Geen</option><option value="altijd">Ook bij normaal gebruik</option><option value="brand">Alleen bij brand in woning of woongebouw</option></select></label>
        <label>Rapport deur- of raamset en aansturing<input bind:value={f.closureRef}/></label>
      {/if}
    </details>
    <details>
      <summary>Wateropname · Bbl 4.120</summary>
      {@render yesNo("wetSurface","Te toetsen scheiding aan zijde toilet- of badruimte")}
      {#if f.wetSurface==="ja"}
        <p>Neem waarden voor de volledige vereiste zone over uit het onderzoek volgens NEN 2778 in kg/(m²·√s).</p>
        {@render fields(f,[["absMean","Gemiddelde opname"],["absPeak","Hoogste lokale opname"],["waterHeight","Hoogte zone vanaf vloer mm"]])}
        {@render yesNo("bathZone","Bij opstelplaats bad of douche")}
        {#if f.bathZone==="ja"}{@render fields(f,[["bathLength","Lengte zone mm"],["bathHeight","Hoogte zone vanaf vloer mm"]])}{/if}
      {/if}
    </details>
    <details>
      <summary>Spuien, luchtdichtheid en gevelgeluid</summary>
      <p>Gebruik NEN 1087 voor het spuidebiet, NEN 2686 voor de totale luchtvolumestroom en NEN 5077 voor de karakteristieke gevelwering. Meet de afstand loodrecht tot de perceelsgrens of het hart van openbaar groen, weg of water.</p>
      {@render fields(f,[["spuiG","Spui gebied dm³/s"],["spuiR","Spui ruimte dm³/s"],["boundary","Afstand opening mm"],["leak","Luchtstroom totaal m³/s"],["soundG","Gevel gebied dB"]])}
      <label><input type="checkbox" bind:checked={f.noise}/> Gezamenlijk geluid vastgesteld</label>
      {#if f.noise}
        <label>Gevel volgens projectbesluit<select bind:value={f.specialFacade}>
          <option value="">Regulier</option><option value="nietgevoelig">Niet-geluidgevoelig</option>
          <option value="maatregelen">Niet-geluidgevoelig met bouwkundige maatregelen</option>
        </select></label>
        {#if f.specialFacade==="maatregelen"}
          {@render yesNo("openParts","Te openen delen buiten gemeenschappelijke doorgangen")}
          {#if f.openParts==="ja"}
            <p>Toets per geluidbron de openingen direct aan een verblijfsgebied of niet-gemeenschappelijke verkeersruimte. Gebruik per rapport dezelfde bron en grootheid.</p>
            {@render fields(f,[["openNoise","Hoogste geluid na maatregelen dB"],["openLimit","Toepasselijke grens Bkl 5.78u dB"]])}
            <label>Besluit en akoestisch rapport<input bind:value={f.openRef}/></label>
          {/if}
        {/if}
        {@render fields(f,[["jointNoise","Gezamenlijk geluid dB"],["soundR","Gevel ruimte dB"]])}
        <label><input type="checkbox" bind:checked={f.separate}/> Activiteit buiten het gezamenlijke geluid</label>
        {#if f.separate}{@render fields(f,[["activity","Toegestaan dB(A)"],["activityG","Wering gebied dB(A)"],["activityR","Wering ruimte dB(A)"]])}{/if}
      {/if}
    </details>
    <details>
      <summary>Bbl 4.104 · luchtvaartgeluid</summary>
      <label>Gebied volgens besluit<select bind:value={f.airport}><option value="">Kies</option><option value="geen">Buiten zone</option><option value="militair">Militaire Ke-zone</option><option value="burger">Aangewezen gebied Schiphol of burgerluchthaven</option></select></label>
      {#if f.airport==="militair"||f.airport==="burger"}
        {#if f.airport==="militair"}
          {@render fields(f,[["ke","Belasting Ke (tabel vanaf 36)"]])}
        {:else}
          {@render fields(f,[["airInside","Karakteristiek binnenniveau gebied dB"],["airRequired","Vereiste wering gebied volgens rapport dB"]])}
        {/if}
        {@render fields(f,[["airG","Wering gebied dB"],["airR","Wering ruimte dB"]])}
        <label>Zonebesluit en NEN 5077-rapport<input bind:value={f.airRef}/></label>
      {/if}
    </details>
    <details>
      <summary>Vaste vloerafscheiding · reguliere woning</summary>
      <label>Situatie<select bind:value={f.barrier}><option value="">Kies</option><option value="raam">Borstwering bij raam</option><option value="vloer">Reguliere vloerrand</option></select></label>
      {#if f.barrier}
        {@render fields(f,[["drop","Hoogteverschil mm"]])}
        {#if f.drop>1000}{@render fields(f,[["guard","Vaste hoogte mm"],["opening","Grootste passerende bol tot 700 mm"],["upperOpening","Grootste passerende bol boven 700 mm"],["edgeGap","Vloerrandafstand mm"],["breakWidth","Onderbreking bovenregel mm"],["steps","Aantal opstapmogelijkheden 200–700 mm"]])}{/if}
      {/if}
    </details>
    <details>
      <summary>Buitenroute, helling en gemeenschappelijke verkeersruimte</summary>
      <label>Route van openbare weg naar hoofdtoegang<select bind:value={f.pathType}>
        <option value="">Kies</option><option value="woning">Verhard pad naar afzonderlijke woning buiten woongebouw</option>
        <option value="gebouw">Verhard pad naar woongebouw</option><option value="direct">Direct aan openbare weg</option>
        <option value="geen">Buiten deze toets</option>
      </select></label>
      {#if ["woning","gebouw"].includes(f.pathType)}
        <p>Toets een pad met maximaal één hoogteovergang. Controleer steigers, meerdere hellingen en vluchtroutes afzonderlijk. Maten in mm.</p>
        {@render yesNo("paved","Pad is verhard")}
        {@render fields(f,[["pathWidth","Smalste padbreedte"],["pathRise","Hoogteverschil buitenroute"]])}
        {@render yesNo("pathGate","Aparte doorgang op het pad")}
        {#if f.pathGate==="ja"}{@render fields(f,[["gateW","Vrije doorgangsbreedte buiten"],["gateH","Vrije doorgangshoogte buiten"]])}{/if}
        {#if f.pathRise>20}{@render fields(f,[["rampWidth","Breedte hellingbaan"],["pathRun","Horizontale lengte helling"],["guideLeft","Doorlopende geleiderand links"],["guideRight","Doorlopende geleiderand rechts"]])}{/if}
        {#if f.pathRise>=30}{@render fields(f,[["landingW","Breedte bovenzijde bordes"],["landingL","Lengte bovenzijde bordes"]])}{/if}
      {/if}
      {@render yesNo("commonRoute","Gemeenschappelijke verkeersruimte in woongebouw buiten de trap")}
      {#if f.commonRoute==="ja"}
        {@render fields(f,[["corridorW","Vrije breedte ruimte mm"],["corridorH","Vrije hoogte ruimte mm"]])}
        {@render yesNo("turning","Direct achter hoofdtoegang, vóór lift of keren nodig om terrein te bereiken")}
        {#if f.turning==="ja"}{@render fields(f,[["turnW","Keerbreedte mm"],["turnL","Keerlengte mm"]])}{/if}
      {/if}
    </details>
    <label>Toegang onder de doorgangseis, woning behalve woonwagen
      <select bind:value={f.access}><option value="">Niet geselecteerd</option><option value="route">Alleen doorgang</option><option value="hoofd">Hoofdtoegang</option><option value="tuin">Aangewezen toegang verplichte privébuitenruimte</option><option value="berging">Aangewezen toegang buitenberging</option><option value="gedeeld">Aangewezen toegang gedeelde buitenruimte</option></select>
    </label>
    {#if f.access}
      {@render fields(f,f.access==="route"?passage.slice(0,2):passage)}
      {#if f.access==="hoofd"}{@render fields(f,[["terrain","Hoogteverschil terrein (mm)"]])}{/if}
      {#if f.access!=="route"}
        {#each passage.slice(2) as [key,title]}
          {#if f[key]>20}
            <label>{title} · overbrugging<select bind:value={f[key+"Method"]}><option value="">Geen aangetoond</option><option value="ramp">Eén hellingbaan</option>{#if f.access==="gedeeld"}<option value="lift">Lift</option>{/if}</select></label>
            {#if f[key+"Method"]==="ramp"}
              {@render fields(f,[[key+"W","Hellingbreedte"],[key+"Run","Horizontale lengte"],[key+"Left","Doorlopende geleiderand links"],[key+"Right","Doorlopende geleiderand rechts"]])}
              {#if f[key]>=30}{@render fields(f,[[key+"TopW","Bordesbreedte"],[key+"TopL","Bordeslengte"]])}{/if}
            {:else if f[key+"Method"]==="lift"&&f.access==="gedeeld"}
              <label>Onderbouwing toegankelijke liftroute<input bind:value={f[key+"Lift"]}/></label>
            {/if}
          {/if}
        {/each}
      {/if}
      <p>Meet vanaf de afgewerkte vloer in mm. Beoordeel overgang en buitenroute afzonderlijk.</p>
    {/if}
  {:else}
    <label><input type="checkbox" bind:checked={f.replacement}/> Verbouw · vervanging raam, deur of kozijn in thermische schil</label>
    {#if f.replacement}{@render fields(f,[["u","U nieuw element"],["legalU","U rechtens verkregen"]])}{/if}
  {/if}
  <table>
    <thead><tr><th>Controle</th><th>Waarde</th><th>Grens</th><th>Uitkomst</th></tr></thead>
    <tbody>{#each tests as test}<tr class:issue={test.status==="afwijking"||test.status==="beoordelen"}><td>{test.name}</td><td>{test.value??"—"}</td><td>{test.limit}</td><td>{test.status}</td></tr>{/each}</tbody>
  </table>
  <details>
    <summary>Handmatige beoordeling · {records.filter(r=>r.status==="open").length} van {records.length} open · {records.filter(r=>r.status==="afwijking").length} afwijkingen</summary>
    <p>Noteer per onderwerp het bewijsstuk of de reden voor uitsluiting. Een beoordeling vervangt geen meting. Bbl-nummers hieronder zijn volgnummers.</p>
    {#each records as item}
      <div class="fields">
        <a href={item.url} target="_blank" rel="noreferrer">{item.key} · {item.title}</a>
        <select aria-label={item.key} bind:value={f["choice"+item.key]}><option value="">open</option><option>beoordeeld</option><option>afwijking</option><option>n.v.t.</option></select>
        <input aria-label={"Onderbouwing "+item.key} placeholder="Rapport, blad of reden" bind:value={f["ref"+item.key]}/>
        <span>{item.status}</span>
      </div>
    {/each}
  </details>
  <details>
    <summary>Productielijn · onderdelen en overmaten</summary>
    <label>Lijn<select bind:value={m.line}><option value="">Kies</option>{#each lines as line}<option>{line}</option>{/each}</select></label>
    {#if batch}
      <label>Besturing en protocolversie<input bind:value={m.version}/></label>
      {#if m.line===lines[0]||m.line===lines[1]}
        <label>Uitvoering<select bind:value={m.variant}><option value="">Kies de machine</option>
          {#each models.filter(model=>model.family===(m.line===lines[0]?"bos":"nexus")) as model}<option>{model.name}</option>{/each}
        </select></label>
        {#if batch.model}
          <label>Installatiecode van de referentieorder<input bind:value={m.installation}/></label>
          {#if m.line===lines[0]}
            <label>Bos-opstelling volgens installatie (1–4)<input type="number" min="1" max="4" step="1" bind:value={m.bosLayout}/></label>
          {/if}
          <p>Standaarduitvoering volgens <a href={batch.model.url} target="_blank" rel="noreferrer">specificatieblad</a>. Verifieer de geleverde opties, lengtecyclus en werkstukligging op de installatie.</p>
          {#if m.line===lines[1]}
            <p>Referentie uit 2015. Controle met breedte over de profieldiepte en hoogte over het aanzicht. Vul de totale bruto toeslagen per richting in.</p>
            <label><input type="checkbox" bind:checked={m.dual}/> Dubbele bezetting controleren</label>
            <label><input type="checkbox" bind:checked={m.exchange}/> Wisselbaar gereedschap</label>
            {@render fields(m,[["cxLength","Lengte plus mm"],["cxWidth","Breedte plus mm"],["cxHeight","Hoogte plus mm"],["toolMass","Gereedschap kg"],["toolLength","HSK tot punt mm"],["toolDiameter","Diameter mm"]])}
          {/if}
          {#key batch.model.name}<ReferenceCheck {batch} {exportFile}/><OrderSet {batch} {exportFile}/>{/key}
        {/if}
        {#if m.line===lines[0]&&batch.model}
        <label>Bos-zijboring op V− bij Y = 0<select bind:value={m.sideMode}><option value="">Geen veldvertaling</option><option value="wmc">WMC · diepte in D</option><option value="classic">Klassiek · diepte in Y</option></select></label>
        <p>Controleer oorsprong, bladhoogte en C-as op de installatie. Bekijk de vertaling in de referentievergelijking.</p>
          <label><input type="checkbox" bind:checked={m.bosClamp}/> Controle klembare lengte uit machine-instellingen</label>
          {#if m.bosClamp}
            {@render fields(m,[["projectionA","Uitsteek begin"],["projectionB","Uitsteek einde"],["minGrip","Minimaal klembaar"],["extendGrip","Verlengmaat"]])}
          {/if}
        {/if}
        <div class="fields">
          <label>Ligging<select bind:value={m.orientation}><option value="">Kies</option><option>buiten onder</option><option>buiten boven</option></select></label>
          <label>Aanslag<select bind:value={m.stop}><option value="">Kies</option><option>begin</option><option>einde</option></select></label>
        </div>
        {#if wood}
          <details>
            <summary>Hout · buitensponning en dubbele pen-gatverbinding</summary>
            <p>Maatstudie voor haakse standaardkozijnen met doorlopende dorpels en vaste vleugels met doorlopende stijlen. De vaste vleugel gebruikt een eigen proefprofiel. Geen vervanging van ingestelde hoekdetails.</p>
            <label><input type="checkbox" bind:checked={m.profileTrial}/> Profielproef inschakelen</label>
            {#if m.profileTrial}
              <label><input type="checkbox" bind:checked={m.simulateMill}/> Langsopspanning en freesbanen simuleren</label>
              {#if m.simulateMill}
                <button onclick={()=>Object.assign(m,sampleMill)}>Vul simulatiematen in</button>
                {@render fields(m,[["millD","Freesdiameter"],["millReach","Nuttige snijlengte"],["layer","Maximale laagdikte"],["stepOver","Zijstap"],["longPad","Klemdiepte over V"],["longMargin","Vrije rand naast sponning"]])}
                {@render fields(m,[["holderD","Houderdiameter"],["holderL","Houderlengte"],["stickout","Freestip tot houder"],["clampRise","Uitsteek klem"],["approach","Vrije hoogte boven vlak"],["clearance","Minimale vrije afstand"],["cornerBevel","Afschuining pen 45°"]])}
                <label><input type="checkbox" bind:checked={m.centreCut}/> Axiaal insteken mogelijk volgens gereedschapgegevens</label>
                <div class="fields">
                  <label>Gereedschapcode<input bind:value={m.millCode}/></label>
                  <label>Houdercode<input bind:value={m.holderCode}/></label>
                  <label>Profielmacro<input bind:value={m.profileMacro}/></label>
                </div>
                <label><input type="checkbox" bind:checked={m.squareStops}/> Gestopte sponningen haaks afwerken op aparte werkbank</label>
                {#if m.squareStops}
                  <label><input type="checkbox" bind:checked={m.catalogueChisel}/> Lie-Nielsen 3/8″ hoekbeitel voor nabewerking</label>
                  {#if m.catalogueChisel}
                    <p><a href={cornerTool.source} target="_blank" rel="noreferrer">Fabrikantgegevens</a> · A2 · zijde 9,525 mm · blad circa 146 mm. Meet het bruikbare bereik afzonderlijk.</p>
                  {:else}{@render fields(m,[["cornerEdge","Proefbeitel · zijde gelijk aan freesradius"]])}{/if}
                  {@render fields(m,[["cornerReach","Effectief bereik beitel"]])}
                  <label>Meetrapport proefhoek en bruikbaar bereik<input bind:value={m.benchReport}/></label>
                {/if}
                <details>
                  <summary>Wissels en haakse hoeken · proefplan</summary>
                  {#each batch.billets.filter(b=>b.mill?.motion) as b}
                    {#each b.mill.motion.changes as c}
                      <p>{c.id} · {c.kind} · {c.from} → {c.to} · parkeren {c.retract[1].join(" / ")} · hervatten {c.resume?.[0].join(" / ")??"handmatig"}</p>
                    {/each}
                    {#each b.mill.motion.stops??[] as s}
                      <p>{b.id} · {s.face} · hoek U/V/W {s.corner.join(" / ")} tot W {s.bottom} mm · restvolume vóór steken {s.volume} mm³</p>
                    {/each}
                  {/each}
                </details>
                <details>
                  <summary>Sterkte dubbele pen · voorcontrole per hoek</summary>
                  <label>Gesorteerd massief constructiehout
                    <select bind:value={m.woodGrade}><option value="">Onbekend</option>{#each Object.keys(grades) as grade}<option value={grade}>{grade}</option>{/each}</select>
                  </label>
                  {#if batch.strength.material}
                    {@const mat=batch.strength.material}
                    <p><a href={woodSource} target="_blank" rel="noreferrer">Swedish Wood · karakteristieke waarden</a> · trek {mat.grade.tension} · druk {mat.grade.compression} · buiging {mat.grade.bending} N/mm².</p>
                    <label>Partij, sorteerbewijs en rekenrapport<input bind:value={m.woodReport}/></label>
                    <label>Klimaatklasse<select bind:value={m.serviceClass}><option value="">Kies</option>{#each [1,2,3] as n}<option value={n}>{n}</option>{/each}</select></label>
                    <label>Belastingsduur windcombinatie<select bind:value={m.windDuration}><option value="">Kies</option>{#each durationLabels as name,i}<option value={i}>{name}</option>{/each}</select></label>
                    {@render fields(m,[["woodGamma","Materiaalfactor γM uit projectberekening"]])}
                    <label><input type="checkbox" bind:checked={m.axialCase}/> Gelijke verdeling over twee pennen, F langs de vezel en M om de gezamenlijke as evenwijdig aan de pendikte</label>
                    <p>Gebruik positieve F voor trek, negatieve F voor druk en de absolute waarde van M. Afschuiving, verbinding en lijm vereisen aparte onderbouwing.</p>
                    {#each Object.entries(mat.cases) as [key,c]}
                      <p>{key} · kmod {c.kmod} · trek {c.ft.toFixed(2)} · druk {c.fc.toFixed(2)} · buiging {c.fm.toFixed(2)} N/mm²</p>
                    {/each}
                  {/if}
                  <p>G omvat glas en eigen gewicht. G+W en G-W omvatten ook winddruk en windzuiging. Gebruik per geval de ontwerpwaarden voor de hele verbinding. Lineaire voorcontrole |F|/R + M/Mr ≤ 1. Laat de interactie, lijm, hout, splijten en ontvanger beoordelen.</p>
                  <button disabled={!!m.strengthRows} onclick={()=>m.strengthRows=batch.strength.template}>Vul lege regels per hoek in</button>
                  <label>Detailcode, geval, F (N), R (N), M (Nmm), Mr (Nmm), rapport · scheid met puntkomma<textarea bind:value={m.strengthRows}></textarea></label>
                  <details>
                    <summary>Pencontrole · afschuiving, splijting, lijm en lokale druk</summary>
                    <p>Per pen en belastingsgeval. Gebruik V in de breedterichting, de effectieve breedte in procenten en de aangetoonde splijtweerstand uit het rapport. Vul de effectieve lijmvlakken op de brede wangen en het drukvlak op de smalle zijde in. Voer per vlak de onderbouwde verhouding tussen piekspanning en gemiddelde spanning in (minimaal 1). Beoordeel interactie afzonderlijk.</p>
                    {#if batch.strength.detail.geometry}
                      {@const geo=batch.strength.detail.geometry}
                      <p>Maximaal per pen · lijm {+geo.bondMax.toFixed(2)} mm² · contact {+geo.bearingMax.toFixed(2)} mm²</p>
                    {/if}
                    <details>
                      <summary>Proefrapporten en rekenwaarden</summary>
                      <p>Deze gemeten gemiddelden betreffen andere verbindingen. Ze worden uitsluitend getoond ter vergelijking.</p>
                      {#each referenceTests as r}
                        <p><a href={r.source} target="_blank" rel="noreferrer">{r.test}</a> · {r.mean} {r.unit} · n = {r.n}</p>
                      {/each}
                      <label>Houtsoort<input list="wood-names" bind:value={m.species}/></label>
                      <datalist id="wood-names">{#each species as v}<option value={v}></option>{/each}</datalist>
                      <label>Houtpartij<input bind:value={m.woodLot}/></label>
                      {#if !m.glueStudy}<label>Lijmproduct<input bind:value={m.adhesive}/></label>{/if}
                      <label>Toepassingsklasse<input bind:value={m.exposure} placeholder="3.1, 3.2 of 3.3"/></label>
                      {#if batch.strength.detail.evidence.certificate}
                        <p><a href={batch.strength.detail.evidence.certificate.source} target="_blank" rel="noreferrer">{batch.strength.detail.evidence.certificate.version} · dubbele pen buitenkozijn</a> · klasse {batch.strength.detail.evidence.certificate.grade??"onbekend"} · {batch.strength.detail.evidence.certificate.status}. Controleer actuele geldigheid en passende uitvoering.</p>
                      {/if}
                      <label><input type="checkbox" bind:checked={m.useReports}/> Gebruik rapportwaarden per pen</label>
                      {#if m.useReports}
                        <p>Gebruik alleen verklaarde ontwerpwaarden uit een passend rapport. Laat de twee weerstanden in de penregels leeg of vul identieke waarden in.</p>
                        <button disabled={!!m.testRows} onclick={()=>m.testRows=batch.strength.detail.evidence.template}>Maak rapportregels</button>
                        <label>{reportHeader}<textarea rows="5" bind:value={m.testRows}></textarea></label>
                        <p>{batch.strength.detail.evidence.accepted.length} gekoppelde rapportregels · handmatige bewijscontrole vereist.</p>
                      {/if}
                    </details>
                    <button disabled={!!m.detailRows} onclick={()=>m.detailRows=batch.strength.detail.template}>Maak lege penregels</button>
                    <label>{detailHeader}<textarea rows="6" bind:value={m.detailRows}></textarea></label>
                    {#each batch.strength.results as joint}
                      {#each joint.rows as row}
                        {#each row.details as d}
                          {#if d.ratios}
                            <p class:issue={d.status!=="bewijs beoordelen"}>{joint.key} · {row.load} · pen {d.pen} · {d.status} · piek lijm {d.peakBond.toFixed(3)} en druk {d.peakPressure.toFixed(3)} N/mm² · {Object.entries(d.ratios).map(([k,v])=>k+" "+(v?.toFixed(3)??"open")).join(" · ")}</p>
                          {/if}
                        {/each}
                      {/each}
                    {/each}
                  </details>
                  <label><input type="checkbox" bind:checked={m.glueStudy}/> Frencken 0819 SLS (historisch) of C20 SLS Hybrid · procescontrole buitenkozijn</label>
                  {#if batch.strength.detail.glue}
                    <label><input type="checkbox" bind:checked={m.c20}/> C20 SLS Hybrid volgens 20942/26</label>
                    {#if m.c20}
                      <p><a href={batch.strength.detail.glue.source} target="_blank" rel="noreferrer">Certificaat 20942/26</a> · voor dubbele pen in het buitenkozijn. Controleer het gewaarmerkte verwerkingsvoorschrift en bevestig het toepassingsgebied voor het project.</p>
                      {@render fields(m,[["actualGap","Grootste gemeten voeg mm"],["pressSeconds","Perstijd s"],["pressBar","Persdruk bar"]])}
                      <label><input type="checkbox" bind:checked={m.glueBead}/> Enkelzijdig met extra ril op peneinden bij slis</label>
                      <label>Procesrapport C20<input bind:value={m.c20Doc}/></label>
                    {:else}
                    <p><a href={glueSource} target="_blank" rel="noreferrer">Verwerkingsvoorschrift</a> · verifieer productversie, houtsoort en verbindingstype. De controle geldt voor de kozijnstudie. Voor de vaste vleugel is apart bewijs nodig.</p>
                    <button onclick={()=>Object.assign(m,glueTrial)}>Probeer 26 mm lengte, 13 mm dikte en 0,2 mm bodemruimte</button>
                    {/if}
                    {@render fields(m,[["glueTemp","Temperatuur °C"],["glueRH","Relatieve vochtigheid %"],["glueMinutes","Tijd tot sluiten min"]])}
                    <p>Open tijd volgens tabel · {batch.strength.detail.glue.minutes??"onbekend"} min. Geen interpolatie.</p>
                    {#if !m.c20}
                    {@render fields(m,[["glueSeconds","Druk afgelaten na sluiten in s"]])}
                    <label><input type="checkbox" bind:checked={m.glueBoth}/> Beide delen verlijmd</label>
                    <label><input type="checkbox" bind:checked={m.gluePin}/> Borging door beide pennen aangetoond</label>
                    <label>Procesrapport<input bind:value={m.glueDoc}/></label>
                    {/if}
                    {#each batch.strength.detail.glue.checks as [name,ok]}<p>{name} · {ok===null?"open":ok?"bewijs beoordelen":"afwijking"}</p>{/each}
                  {/if}
                  {#each batch.strength.errors as e}<p class="issue">{e}</p>{/each}
                  {#each batch.strength.results as j}
                    <p>{j.key} · {j.area??"—"} mm² netto · {j.loss?.toFixed(2)??"—"}% verlies · {j.rows.map(r=>r.load+" "+(r.ratio?.toFixed(3)??"")+" "+r.status+(r.timber?" (hout "+r.timber.ratio.toFixed(3)+")":"")).join(" · ")}</p>
                  {/each}
                </details>
                <p>Parkeren en herstarten zijn lokale proefposities. Transport, omspannen, nulpunt en proefstuk vereisen controle op de installatie. De houder en de klemmen zijn vereenvoudigd. Controleer de werkelijke vormen, axiale snijmogelijkheid en sterkte van afgeschuinde pennen apart.</p>
                <p>{batch.pairs.filter(j=>j.profile?.fits).length} van {batch.pairs.length} paren geometrisch passend na afschuining. {batch.billets.filter(b=>b.mill?.motion?.hitCount).length} onderdelen met afstandsconflicten.</p>
              {/if}
              <button onclick={()=>Object.assign(m,sampleJoint)}>Vul OFS-proefmaten in</button>
              {@render fields(m,[["tongue","Penlengte"],["tenonFace","Penbreedte"],["tenonThick","Pendikte"],["edge","Afstand buitenrand tot pen"],["firstZ","Hart pen 1 vanaf buiten"],["secondZ","Hart pen 2 vanaf buiten"],["fitGap","Extra gatbreedte totaal"],["bottomGap","Bodemruimte"],["rebateH","Sponninghoogte"],["rebateW","Sponningbreedte"]])}
              <p>De penlengtes vervangen voor deze delen de handmatige toesteek. De langsbewerking vraagt een afzonderlijke opspanning. De oranje zones gelden voor kop- en beslagwerk.</p>
              <p>{batch.pairs.filter(j=>j.valid).length} van {batch.pairs.length} pen-gatparen passend in de maatproef.</p>
              {#each batch.billets.filter(b=>b.shortage>0) as part}
                <p class="issue">{part.id} · bruto {part.blank} mm · proefmaat {part.fit.stock.length} mm · tekort {part.shortage} mm</p>
              {/each}
            {/if}
          </details>
        {/if}
        <p>U langs het afgewerkte deel vanaf de aanslag, V over het aanzicht, W door de diepte. Begin is onder bij stijlen en links bij regels. Klemzones zijn een lengtecontrole, zonder gereedschap of houder.</p>
        <label><input type="checkbox" bind:checked={m.autoClamps}/> Bereken per artikel twee vrije klemzones binnen het volle oplegvlak</label>
        {@render fields(m,[["travel","Lengtebereik"],["pad","Klembreedte"],["margin","Marge per kant"]])}
        {#if !m.autoClamps}{@render fields(m,[["clampA","Begin klem 1"],["clampB","Begin klem 2"]])}{/if}
        <p>Lengteproef met 1 mm extra afstand tot de berekende bewerkingsgrenzen bij automatische plaatsing. Controleer bereik, oplegdruk, doorbuiging en botsingen op de installatie.</p>
        {#if batch.billets.some(item=>item.setup)}
          <p>{batch.billets.filter(b=>b.setup?.zones.length===2).length} van {batch.billets.length} artikelen met twee klemzones. Groen toont de klemzone inclusief marge, oranje het bewerkingsbereik. Een profiel zonder bewerkingen blijft ter beoordeling.</p>
          <button onclick={()=>exportFile("OFS-"+(m.line===lines[0]?"Bos":"Nexus")+"-controle.csv",lineCsv(batch),"text/csv")}>Bewerkingen per vlak ↓</button>
          {#each batch.billets.filter(item=>item.setup) as item}
            {@const s=item.setup}
            <details><summary>{item.id} · {item.role} · {s.mitre?"45°":"90°"} · {item.geometryOnly?"alleen geometrie · ":""}{item.setup.steps.length} bewerkingen {item.nexus?" · "+item.nexus.groups.length+" vlakgroepen":""}</summary>
              <p>Basismaat zonder pennen × aanzicht × diepte {s.size.join(" × ")} mm · zaaglijst netto {item.net} mm · bruto {item.blank} mm</p>
              <svg width="100%" viewBox={"-5 -5 "+(s.size[0]+10)+" "+(s.size[1]+10)} role="img" aria-label={"Contour en klemzones "+item.id}>
                <polygon points={s.contour.map(([x,y])=>x+","+(s.size[1]-y)).join(" ")} fill="#91a2ae" stroke="currentColor" stroke-width="2"/>
                {#each s.zones as z}<rect x={z[0]} y="0" width={z[1]-z[0]} height={s.size[1]} fill="#12865d"/>{/each}
                {#each s.steps.filter(o=>o.phase!=="langs") as op}
                  {#if op.footprint}
                    <polygon points={op.footprint.map(([x,y])=>x+","+(s.size[1]-y)).join(" ")} fill="#e67622"/>
                  {:else}
                    <rect x={op.interval[0]} y="0" width={Math.max(1,op.interval[1]-op.interval[0])} height={s.size[1]} fill="#e67622" opacity=".8"/>
                  {/if}
                {/each}
              </svg>
              {#if item.joinery}
                {@const j=item.joinery.params}
                <p>{item.joinery.basis} · {item.joinery.host?"ontvangend deel":"pendeel"} · doorsnede vanaf buitenzijde</p>
                <svg width="100%" style="max-height:150px" viewBox={"-3 -3 "+(s.size[2]+6)+" "+(s.size[1]+6)} role="img" aria-label="Doorsnede met sponning en penprojectie">
                  <path d={"M0 0 H"+s.size[2]+" V"+s.size[1]+" H"+j.rebateW+" v-"+j.rebateH+" H0 Z"} fill="#cfa670" stroke="currentColor" stroke-width=".6"/>
                  {#each [j.firstZ,j.secondZ] as z}
                    <rect x={z-j.tenonThick/2} y={j.edge} width={j.tenonThick} height={j.tenonFace} fill="#185d75" opacity=".8"/>
                  {/each}
                </svg>
                <p>Penprojectie in het aansluitende pendeel · hartlijnen {j.firstZ} en {j.secondZ} mm · pen {j.tongue} × {j.tenonFace} × {j.tenonThick} mm</p>
              {/if}
              {#if item.mill}
                {@const mill=item.mill}
                <p>{mill.paths.length} freesvlakken · {mill.paths.reduce((n,p)=>n+p.passes.length,0)} lagen · {mill.clamps.length} langsklemmen</p>
                {#if mill.motion}
                  {@const motion=mill.motion}
                  {#if item.setup?.size}<ToolPath {mill} size={item.setup.size}/>{/if}
                  <p class:issue={motion.hitCount>0}>{motion.entries} inlopen en terugtrekbewegingen · {motion.links} verplaatsingen · kleinste berekende afstand {motion.minGap} mm · {motion.hitCount} conflicten</p>
                  {#each motion.hits.slice(0,4) as hit}<div>{hit.path} · {hit.stage} · {hit.label} · {hit.gap} mm</div>{/each}
                {/if}
                {#each mill.issues as issue}<p class="issue">{issue}</p>{/each}
                {#if mill.paths.length}
                  <svg width="100%" viewBox={"-5 -5 "+(s.size[0]+10)+" "+(s.size[1]+10)} role="img" aria-label="Langsklemmen en sponningbanen">
                    <rect width={s.size[0]} height={s.size[1]} fill="#cbd7de"/>
                    {#each mill.clamps as c}<rect x={c.u[0]} y={s.size[1]-c.v[1]} width={c.u[1]-c.u[0]} height={c.v[1]-c.v[0]} fill="#12865d"/>{/each}
                    <polyline points={mill.paths.at(-1).passes[0].points.map(([u,v])=>u+","+(s.size[1]-v)).join(" ")} fill="none" stroke="#ad4812" stroke-width="2"/>
                  </svg>
                  {#each mill.clamps as c}<div>{c.face} · U {c.u.join("–")} · V {c.v.join("–")} mm</div>{/each}
                  {#each mill.paths as p}<div>{p.label} · {p.face} · {p.passes.length} lagen · {p.finish.corners} binnenhoeken · {p.finish.remainingArea} mm² hoekrest</div>{/each}
                {/if}
              {/if}
              <p>Volle oplegging {s.bearing.join("–")} mm · klemzones {s.zones.map(z=>z.join("–")).join(" / ")||"ontbreken"}</p>
              {#if item.geometryOnly}<p class="issue">Materiaal niet bevestigd voor deze houtlijn. Alleen maatstudie.</p>{/if}
              {#each item.fit?.issues??[] as issue}<p class="issue">{issue}</p>{/each}
              {#each s.steps as op}<p>{op.index} · {op.kind} {op.corner??""} · {op.face} · {(op.footprint??op.coords).map(p=>p.join(" / ")).join(" → ")} mm {op.contact.length?"· raakt klemzone":""}</p>{/each}
            </details>
          {/each}
        {/if}
      {/if}
      {#if m.line===lines[0]}
        <label><input type="checkbox" bind:checked={m.through}/> Proefberekening zonder toesteek · bij verstek vanaf de lange zijde</label>
        {#if !m.through}
          <label><input type="checkbox" bind:checked={m.counter}/> Contramal · neem de netto lengte als dagmaat voor deze proef</label>
          {#if m.counter}{@render fields(m,[["tenonA","Toesteek begin"],["tenonB","Toesteek einde"]])}{/if}
        {/if}
        <label><input type="checkbox" bind:checked={m.headA}/> Kopovermaat zijde 1</label>
        <label><input type="checkbox" bind:checked={m.headB}/> Kopovermaat zijde 2</label>
        {#if m.headA||m.headB}{@render fields(m,[["headExtra","Omfreesovermaat per zijde"]])}{/if}
        <label><input type="checkbox" bind:checked={m.cutBead}/> Extra maat voor glaslat</label>
        {#if m.cutBead}{@render fields(m,[["beadExtra","Glaslatovermaat"]])}{/if}
        {@render fields(m,[["extra","Overlengte totaal"],["first","Overmaat zijde 1"],["last","Overmaat zijde 2"]])}
      {/if}
      <p>Neutrale onderdelenlijst in het rapport. Geen invoerbestand voor de machine.</p>
      <table><thead><tr><th>Stuk</th><th>Aantal</th><th>Netto</th><th>Proefstuk L × B × H</th></tr></thead><tbody>
        {#each batch.billets as item}<tr><td>{item.id}</td><td>{item.quantity}</td><td>{item.net}</td><td>{item.fit?.stock||item.trialStock?Object.values(item.fit?.stock??item.trialStock).join(" × "):"—"}</td></tr>{/each}
      </tbody></table>
      {#each batch.holds as hold}<p class="issue">{hold}</p>{/each}
    {/if}
  </details>
  {#if plan.parts.length}
    <h4>Boorsimulatie per opspanning · geen machinebestand</h4>
    <label>Besturing<select bind:value={m.target}><option value="">Kies</option><option>LinuxCNC</option><option>Grbl 1.1</option>{#each woodTargets as target}<option>{target}</option>{/each}</select></label>
    {#if m.target}
      {#if m.target===woodTargets[1]}<label>Model<select bind:value={m.model}><option value="">Kies</option><option>HOMAG</option><option>WEEKE</option></select></label>{/if}
      {#if m.target===woodTargets[2]}{@render fields(m,[["tool","Boornummer"]])}{/if}
      {#if woodTargets.includes(m.target)}<p>Offline formaatproef. Boorbeeld wordt teruggelezen. Voeding en vrijloop zijn geen instellingen in de macro. {m.target===woodTargets[0]?"CIX meet Y vanaf de achterrand.":""}</p>{/if}
      <label>Machine en gereedschapsnummer<input bind:value={m.machine}/></label>
      {@render fields(m,[["x","X slag"],["y","Y slag"],["z","Z slag"],["safe","Vrijloop Z"],["reach","Boorbereik"],["diameter","Boor Ø"],["feed","Voeding mm/min"]])}
      <p>Nulpunt linksvoor op bovenvlak. Alleen boringen met één diameter. Controleer opspanning, klemmen en gereedschap apart.</p>
      {#each post.errors as msg}<p class="issue">{msg}</p>{/each}
      {#each post.warnings as msg}<p class="issue">{msg}</p>{/each}
      {#each post.excluded as msg}<div>Buiten simulatie · {msg}</div>{/each}
      {#each post.setups as setup}<p>{setup.id} · {setup.face} · {setup.size.join(" × ")}</p>{#each setup.groups as group}<p>Profielcilinder · 2 × Ø20 · h.o.h. 16 mm · overlap 4 mm volgens {group.source}. Gereedschap en volgorde apart toetsen.</p>{/each}<pre>{setup.blocks.join("\n")}</pre>{/each}
    {/if}
  {/if}
  <button disabled={busy} onclick={download}>Toetsrapport JSON ↓</button>
  <label>Eerdere invoer terugzetten en opnieuw toetsen. Controleer de mal opnieuw.
    <input type="file" accept=".json" onchange={e=>{restore(e.currentTarget.files[0]);e.currentTarget.value=""}}/>
  </label>
  {#if restoreError}<p role="alert">{restoreError}</p>{/if}
</details>
<style>
  .review{padding:12px;border:1px solid var(--border-subtle);overflow-wrap:anywhere;margin:10px 0}
  details{margin:12px 0}
  textarea{display:block;width:100%;min-height:75px;box-sizing:border-box;font:inherit;color:inherit;background:var(--bg-surface-alt)}
  pre{max-height:300px;overflow:auto}
  a{color:inherit}
  summary,button{cursor:pointer;font-weight:600}
  .fields{display:grid;grid-template-columns:repeat(auto-fit,minmax(140px,1fr));gap:8px;margin:10px 0}
  input:not([type=checkbox]),select,button{display:block;box-sizing:border-box;max-width:100%;padding:7px;background:var(--bg-surface-alt);color:inherit;border:1px solid var(--border-subtle);border-radius:4px}
  input[type=number]{width:100%}
  h4{margin:16px 0 8px}
  table{width:100%;margin-top:12px;border-collapse:collapse}
  th,td{padding:5px;text-align:left;border-bottom:1px solid var(--border-subtle)}
  .issue{font-weight:bold;border-left:3px solid var(--amber);padding-left:6px}
</style>
