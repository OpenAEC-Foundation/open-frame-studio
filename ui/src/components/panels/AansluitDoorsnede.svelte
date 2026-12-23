<script module>
  import { invoke } from "../../lib/tauri.js";
  const geometries = new WeakMap();
  function geometry(k) {
    if (!geometries.has(k)) geometries.set(k,invoke("get_kozijn_geometry",{id:k.id}));
    return geometries.get(k);
  }
</script>
<script>
  import { _ } from "svelte-i18n";
  import { hatchOf, patternDefs, patternId } from "../../lib/hatches.js";
  import { allProfiles } from "../../stores/profiles.js";
  import { aansluitDoorsnede, aansluitSvg, edgeFields } from "../../lib/aansluitDoorsnede.js";
  import { carrierOf, overigOf } from "../../lib/edgeLatten.js";
  import { detailDefaults } from "../../lib/timberSection.js";
  import { updateEdgeConfig, updateFrameProfile } from "../../stores/kozijn.js";
  import { hostFileRef } from "../../stores/project.js";
  import { toast } from "../../stores/toast.js";
  import { sillControlDxf } from "../../lib/sillCad.js";

  let { kozijn, side } = $props();
  let enlarged = $state(false);
  let zoom = $state(1);
  let cells = $state.raw([]), chosen = $state(0);
  let busy=$state(false);
  let dts=$state.raw(null);
  async function selectDts(id,fastener=null,slideLeft=edge?.slideLeft??false){
    busy=true;
    try { await updateEdgeConfig(3,{dtsArticle:id||null,sillFastener:fastener,slideLeft},kozijn.id); }
    catch(e){toast.error(String(e));}
    finally{busy=false;}
  }
  const jamb=$derived(dts?.supplier==="HAUTAU"?56:67);
  async function setLocks(extraLocks){
    busy=true;
    try{await updateEdgeConfig(3,{extraLocks},kozijn.id);}
    catch(e){toast.error(String(e));}
    finally{busy=false;}
  }
  async function fitDepth(depth){
    busy=true;
    try { await updateFrameProfile("wood-custom-"+jamb+"x"+depth,"Hout "+jamb+" × "+depth,jamb,depth,null,"wood",kozijn.frame.material.wood,kozijn.id); }
    catch(e){toast.error(String(e));}
    finally{busy=false;}
  }
  import {sectionArea} from "../../lib/partStep.js";
  let exporting=$state(false),stepError=$state("");
  $effect(()=>{
    const source=dts;
    stepError="";exporting=false;
    return ()=>{profileWorker?.terminate();clearTimeout(timeout)};
  });
  let profileWorker,timeout;
  function profileStep(){
    const file=kozijn.mark+"-"+dts.article+"-basisprofiel.step";
    exporting=true;stepError="";
    function finish(message=""){
      profileWorker?.terminate();clearTimeout(timeout);exporting=false;stepError=message;
    }
    try{
      profileWorker=new Worker(new URL("../../lib/partStep.worker.js",import.meta.url),{type:"module"});
      profileWorker.onmessage=({data})=>{
        if(data.error)return finish(data.error);
        const url=URL.createObjectURL(new Blob(data.result,{type:"model/step"}));
        Object.assign(document.createElement("a"),{href:url,download:file}).click();
        setTimeout(()=>URL.revokeObjectURL(url),2000);
        finish();
      };
      profileWorker.onerror=()=>finish("STEP-module niet beschikbaar.");
      timeout=setTimeout(()=>finish("STEP-export duurt te lang."),60000);
      profileWorker.postMessage({cad:dts.cad,length:dts.length});
    }catch(e){finish(String(e))}
  }
  function cadFile(){
    const url=URL.createObjectURL(new Blob([sillControlDxf(dts)],{type:"application/dxf"}));
    Object.assign(document.createElement("a"),{href:url,download:kozijn.mark+"-"+dts.article+"-controle.dxf"}).click();
    URL.revokeObjectURL(url);
  }
  function drillList(){
    const rows=[["Controlelijst "+dts.supplier+" "+dts.article,"Artikel","X vanaf links (mm)","Z vanaf buiten (mm)","Status"]];
    for (const msg of dts.releaseHolds) rows.push(["STOP",dts.article,"","",msg]);
    if(dts.cad)rows.push(["Bron",dts.article,"","",dts.cad.source+" / "+dts.cad.sha]);
    if(dts.hardware){
      const h=dts.hardware;
      for(const item of h.items)rows.push(["Onderdeel",item,"","","Controle"]);
      for(const [v,diam] of h.bore)rows.push(["Greep",dts.article,h.handleX,"","Ø"+diam+" op "+v+" vanaf vleugelonderkant"]);
      for(const v of h.bolts)rows.push(["Sluitpen",dts.article,"","","Ø10 op "+v+" boven LS23"]);
      rows.push(["Kom","246227",h.handleX,"","26x92, 14 diep, GH "+h.gh],["Kast",h.size,h.handleX,"","22 breed, 62 diep, controleer mal"]);
      for(const [i,row] of h.drainSample.entries())rows.push(["Los proefstuk 500300","Rij "+(i+1),"","","D8 lokaal "+row.map(x=>+x.toFixed(2)).join(" / ")+" · geen booropdracht"]);
    }
    for(const b of dts.blocks) if(!b.axes.length&&!dts.hardware)rows.push(["Neut",b.article,"","","Boormal nodig"]);
    if(dts.track){
      const t=dts.track;
      rows.push([t.direction,t.source,t.span.join(" – "),t.axis,t.fixing],
        ["Afschot",dts.article,"","",dts.hardware?t.drainage:"H"+dts.runoff[1][0].toFixed(2)+" naar H"+dts.runoff[0][0].toFixed(2)+" · "+t.drainage]);
    }
    const drawing=dts.lift?"1399":"1353";
    for(const b of dts.blocks) for(const [x,z] of b.axes){
      if(dts.isostone)rows.push(["Onderwand",b.article,x,z,"Ø18,5 alleen onderwand · "+drawing+" D01 · controleren"],
        ["Bovenwand",b.article,x,z,"Ø8,5 bovenwand · Ø12 neut · controle "+drawing+" D01 en neutblad"]);
      rows.push(["Neut",b.article,x,z,dts.fixing+" · "+(dts.lift && !dts.cad?"controleer HS-boormal":dts.pilot?"hout Ø"+dts.pilot+" controleren met actuele mal":"hout niet voorboren")]);
      for(const op of dts.bores) rows.push([op.part,op.part==="Neut"?b.article:op.part==="Dorpel"?dts.article:"",x,z,
        "Referentie 20676/24 · Ø"+op.diameter+" · "+(op.part==="Hout"?"min. 75 diep":"tot H "+op.top+" binnen materiaal")]);
    }
    for(const x of dts.anchors) rows.push([dts.supplier==="BUVA IsoStone"?"Spouwlat":"Anker","",x,"","Type en diepte projectafhankelijk"]);
    for(const x of dts.drain?.positions??[]) rows.push(["Afvoer",dts.article,x,dts.drain.inlet[1],"Ø10 · 20° · H"+dts.drain.inlet[0]+" naar H"+dts.drain.outlet[0].toFixed(1)+" op Z0 · referentie 20676/24"]);
    for(const text of dts.instructions) rows.push(["Controle",dts.article,"","",text]);
    const csv=rows.map(row=>row.map(v=>typeof v==="number"? String(Math.round(v*1000)/1000).replace(".",","):v).join(";")).join("\r\n");
    const url=URL.createObjectURL(new Blob(["\uFEFF"+csv],{type:"text/csv;charset=utf-8"}));
    Object.assign(document.createElement("a"),{href:url,download:kozijn.mark+"-"+dts.supplier+"-"+dts.article+".csv"}).click();
    URL.revokeObjectURL(url);
  }
  let edge=$derived(kozijn.frame.edges?.[side]);
  let settings=$derived({...detailDefaults,...edge?.timberDetail});
  let profileId=$derived(kozijn.id);
  $effect(()=>{ void profileId; chosen=0; cells=[]; });
  async function change(values){
    if(busy || $hostFileRef?.readOnly) return;
    busy=true;
    try {
      await updateEdgeConfig(side,{timberDetail:values ? {...settings,...values} : null},kozijn.id);
    } catch (e) { toast.error(String(e)); }
    finally {busy=false;}
  }
  function numeric(e,key){
    const el=e.currentTarget;
    if(el.checkValidity()) change({[key]:el.value==="" ? null : el.valueAsNumber});
    else {el.reportValidity(); el.value=settings[key]??"";}
  }
  function measure(el) {
    if(!el.reportValidity()) return;
    const measuredGaps={...settings.measuredGaps};
    if(el.value==="") delete measuredGaps[section.joint.key];
    else measuredGaps[section.joint.key]=el.valueAsNumber;
    change({measuredGaps});
  }
  $effect(()=>{
    let active=true;
    dts=null;
    geometry(kozijn).then(g=>{if(active){cells=g?.cellRects||[];dts=g?.dts;}}).catch(()=>{if(active)cells=[];});
    return ()=>{active=false;};
  });
  let fields=$derived(edgeFields(kozijn.frame,cells,side,dts));

  // the same reading of older projects as the panel has
  let section = $derived(aansluitDoorsnede(kozijn, side, {
    profiles: $allProfiles,
    dts,
    field: fields[chosen] ?? fields[0],
    carrier: carrierOf(kozijn.frame.edges?.[side]) || null,
    overig: overigOf(kozijn.frame.edges?.[side]),
  }));
  let box = $derived(section.box);
  const path = (points, closed) => "M " + points.map(([x, y]) => `${x} ${y}`).join(" L ") + (closed ? " Z" : "");
  // The section as a file for print, 1:5 on paper, with its legend.
  function download() {
    const rows = section.legend.map((item) =>
      `${item.n}  ${$_("edge.legend." + item.kind)}, ${item.detail}${item.delivery ? " (" + $_("edge.delivery." + item.delivery) + ")" : ""}`);
    rows.push(...section.notes.map(note => $_("edge.sectionNote." + note)));
    const title = `${kozijn.mark} ${kozijn.name} — ${$_("edge.side." + section.name)} · 1:5 · mm${section.moving?" · "+$_("detail.principle"):""}`;
    const svg = aansluitSvg(section, { material: kozijn.frame.material, title, outside: $_("edge.outside"), rows });
    const url = URL.createObjectURL(new Blob([svg], { type: "image/svg+xml" }));
    const name = `${kozijn.mark}-aansluiting-${section.name}-V${(fields[chosen]?.cellIndex??0)+1}.svg`.replace(/[^\w.-]+/g, "_");
    const link = Object.assign(document.createElement("a"), { href: url, download: name });
    link.click();
    URL.revokeObjectURL(url);
  }
</script>

<div class="doorsnede" class:enlarged>
  {#if side===3 && (kozijn.frame.material?.wood || edge?.dtsArticle)}
    <div class="dts">
      <label>Onderdorpel · stijl {kozijn.frame.frameWidth} × {kozijn.frame.frameDepth} mm
        <label>Neutset DTS · kiest bijbehorende H67-dorpel
          <select disabled={busy || $hostFileRef?.readOnly} value={edge?.dtsArticle||""} onchange={e=>selectDts(e.currentTarget.value)}>
            <option disabled value="">Links / tussen 67 / rechts</option>
            <option value="464400">BI51 · 464410 / 464414 / 464411</option>
            <option value="464401">BI57 · 464412 / 464416 / 464413</option>
            <option value="464405">BU67 · 464420 / 464425 / 464421</option>
            <option value="464406">BU72 · 464550 / 464554 / 464551</option>
          </select>
        </label>
        <select aria-label="Leveranciersprofiel onderdorpel" disabled={busy || $hostFileRef?.readOnly} value={edge?.dtsArticle??""} onchange={e=>selectDts(e.currentTarget.value)}>
          <option value="">Eigen kozijnprofiel</option>
          <optgroup label="Hefschuif · beide richtingen">
            <option value="ATRIUM HS330 TT2.1">HAUTAU ATRIUM HS330 · TT2.1 · hout 68/28 · 164 mm</option>
            {#each [["Premax HS114","Holonite",114],["Premax HS139","Holonite",139],["PS0714","BUVA",114],["PS0700","BUVA",139],["464454","DTS",122],["4644601","DTS",139],["464460","DTS",144]] as model}
              <option value={model[0]}>{model[1]} {model[0]} · {model[2]} mm</option>
            {/each}
          </optgroup>
          <optgroup label="Holonite · KAI, hybride en andere dieptes">
            {#each ["Premax KAI51","Premax KAI57","Trimax Hybride BU72","Trimax Hybride LBI52","Premax MBI51 D90","Premax MBI51 D102","Premax MBI51 D139","Premax MBI57 D139","Premax BI51 D139"] as model}
              <option value={model}>{model}</option>
            {/each}
          </optgroup>
          <optgroup label="DTS · wisselneut">
            {#each ["464405 BI-BU","464405 BU-BI","464406 BI-BU","464406 BU-BI"] as model}
              <option value={model}>{model.startsWith("464405")?"BU67":"BU72"} · {model}</option>
            {/each}
          </optgroup>
          <optgroup label="Holonite Premax · CAD">
            {#each ["BI51","BI57","BI51 hoog","MBI51","MBI57","DBI57","LBI51","LBI52","LBI57","BU67","BU67 hoog","BU69","BU72","FOCUS BI51","FOCUS BI57","FOCUS BU67"] as model}
              <option value={"Premax "+model}>Premax {model}</option>
            {/each}
          </optgroup>
          <optgroup label="Holonite Trimax · CAD">
            {#each ["DBI57","LBI52","LBI57","BU67","BU72"] as model}
              <option value={"Trimax "+model}>Trimax {model}</option>
            {/each}
          </optgroup>
          <optgroup label="BUVA IsoStone · CAD">
            {#each [["PS0100","BI51"],["PS0200","BI57"],["PS1100","BI67"],["PS0300","BU72"],["PS0400","BU67"]] as model}
              <option value={model[0]}>BUVA {model[0]} · {model[1]}</option>
            {/each}
          </optgroup>
          <optgroup label="DTS · bemaatte tekeningen">
            <option value="464407">DTS KVT BU67 · 464407</option>
            {#each [["464400","BI51"],["464401","BI57"],["464405","BU67"],["464406","BU72"]] as model}
              <option value={model[0]}>DTS {model[1]} · H67 · {model[0]}</option>
              <option value={model[0]+"5"}>DTS {model[1]} · H67 loodsponning · {model[0]}5</option>
              {#if model[1].startsWith("BU")}
                <option value={model[0]+"1"}>DTS {model[1]} · H52 · {model[0]}1</option>
              {/if}
            {/each}
          </optgroup>
        </select>
      </label>
      {#if dts?.lift}
        <label>Hefschuif · buitenaanzicht
          <select aria-label="Schuifzijde" value={dts.slideLeft?"left":"right"} disabled={busy || $hostFileRef?.readOnly} onchange={e=>selectDts(dts.article,edge.sillFastener,e.currentTarget.value==="left")}>
            <option value="right">Vast links / schuif rechts</option>
            <option value="left">Schuif links / vast rechts</option>
          </select>
        </label>
      {/if}
      {#if dts?.issue}
        <strong role="alert">{dts.issue} Het basisprofiel blijft in beeld.</strong>
        {#if kozijn.frame.material?.wood && dts.depth && (dts.depth!==kozijn.frame.frameDepth || kozijn.frame.frameWidth!==jamb)}
          <button type="button" class="save" disabled={busy || $hostFileRef?.readOnly} onclick={()=>fitDepth(dts.depth)}>Vervang houtprofiel door {jamb} × {dts.depth} mm</button>
        {/if}
      {:else if dts}
        <b>{dts.length} mm · {dts.series} · {dts.track?dts.track.direction:dts.article.includes("-")?dts.article:dts.outward?"buitendraaiend":"binnendraaiend"}</b>
        {#if dts.track}
          <div>{dts.track.source} · X {dts.track.span.join(" – ")} · Z {dts.track.axis} · H {dts.track.crest} mm</div>
          <div>{dts.track.fixing} {dts.track.drainage}</div>
        {/if}
        {#if dts.hardware}
          {@const h=dts.hardware}
          <strong>ATRIUM HS 330 · schema A · FS1</strong>
          <div>Vleugel {h.fb} × {h.fh} mm · gr. {h.size} · GH {h.gh} · X {h.handleX}</div>
          <label><input type="checkbox" checked={!!edge.extraLocks} disabled={busy || $hostFileRef?.readOnly} onchange={e=>setLocks(e.currentTarget.checked)}/> Extra sluitpunten</label>
          <div>Sluitpennen Ø10 op {h.bolts.join(" / ")} mm boven de rail. Geen inviso-plaat.</div>
          <div>Greep Ø12 / 20 / 12 · kom 26 × 92 × 14 · kast 22 × 62 mm</div>
          <details><summary>Onderdelen en zaagmaten</summary>{#each h.items as item}<div>{item}</div>{/each}</details>
        {:else if dts.cad}
          <div>{dts.cad.source} · {dts.chambers.length} kamers · {dts.cad.area} mm²</div>
        {:else if dts.lift}
          <div>DTS · maatmodel van hefschuifblad</div>
        {:else if dts.drain}
          <div>DTS · maatmodel op basis van profielblad en attest 20676/24</div>
        {/if}
        {#if dts.cad || dts.drain || dts.lift}
          <strong>Productievrijgave geblokkeerd</strong>
          {#each dts.releaseHolds as msg}<div>{msg}</div>{/each}
          <button type="button" class="save" onclick={cadFile}>CAD-controle · DXF 1:1</button>
          {#if dts.cad?.rings?.length && !dts.issue}
            <button type="button" class="save" disabled={exporting} onclick={profileStep}>{exporting?"Controleren…":"Basisprofiel · STEP"}</button>
            <div>Doorsnede met cirkelbogen {sectionArea(dts.cad.rings).toFixed(3)} mm² · constante doorsnede zonder neuten, losse rails of boringen.</div>
            {#if stepError}<div role="alert">{stepError}</div>{/if}
          {/if}
        {/if}
        {#if dts.supplier==="Holonite"}
          <label>Stijlbevestiging
            <select disabled={busy || $hostFileRef?.readOnly} value={dts.fixing} onchange={e=>selectDts(dts.article,e.currentTarget.value)}>
              {#if !dts.backing?.length}<option>MaxFix</option>{/if}<option>Lamellenplug</option><option>Plug 140</option>
            </select>
          </label>
        {/if}
        {#if !dts.hardware}
        <div>Per neut {dts.blocks[0]?.axes.length ? dts.blocks[0].axes.length+" ×" : "aantal volgens mal ·"} {dts.fixing} · hout vanaf H{dts.timberStart} mm</div>
        {#each dts.blocks as b,i}
          <div>{i===0?"Links":i===dts.blocks.length-1?"Rechts":"Tussen"} · {b.article} · {#if b.axes.length}X/Z {b.axes.map(([x,z])=>+x.toFixed(2)+"/"+z).join(" en ")} mm{:else}boormal nodig{/if}</div>
        {/each}
        <div>{dts.supplier==="BUVA IsoStone"?"Spouwlat":"Ankers"} X · {dts.anchors.map(x=>+x.toFixed(2)).join(" / ")} mm</div>
        {/if}
        {#if dts.isostone}
          <div>Neutschroef {dts.isostone.neutScrew} · controle Z {dts.isostone.auxiliaryZ.join(" / ")}</div>
          <div>PE35 L50 · {dts.isostone.endSet ?? "artikel controleren"}</div>
        {/if}
        {#if dts.drain}
          <div>Afvoer Ø{dts.drain.diameter} · {dts.drain.angle}° · H{dts.drain.inlet[0]} naar H{dts.drain.outlet[0].toFixed(1)} · X {dts.drain.positions.map(x=>+x.toFixed(2)).join(" / ")} mm</div>
        {/if}
        {#if dts.instructions.length}
          <details><summary>Montage en afwatering</summary>{#each dts.instructions as text}<p>{text}</p>{/each}</details>
        {:else if dts.bores.length}
          <div>Referentie 20676/24 · Ø14 · dorpel Ø25 tot H{dts.bores[0].top} · neut Ø20 tot H76 · hout ≥75 diep.</div>
        {:else}
          <div>Voor KVT BU67 zijn alleen de boorassen overgenomen.</div>
        {/if}
        <strong>Controleer draairichting, aansluiting en actuele boormal. Afwatering en afrondingen zijn vereenvoudigd. Geen CNC-vrijgave.</strong>
        <button type="button" class="save" onclick={drillList}>Bevestigingen en afvoer · CSV</button>
      {/if}
    </div>
  {/if}
  {#if fields.length>1}
    <select aria-label={$_("kozijnstaat.cells")} bind:value={chosen}>
      {#each fields as field,i}<option value={i}>V{field.cellIndex+1}</option>{/each}
    </select>
  {/if}
  <button class="save" type="button" onclick={() => enlarged = !enlarged}>{enlarged ? "✕" : "⛶"} {$_("edge.section")} · mm</button>
  {#if enlarged}
    <button class="save" type="button" disabled={zoom<=1} onclick={()=>zoom-=0.5}>−</button>
    <button class="save" type="button" onclick={()=>zoom=1}>{100*zoom}%</button>
    <button class="save" type="button" disabled={zoom>=4} onclick={()=>zoom+=0.5}>+</button>
  {/if}
  <div class="drawing">
  <svg style:width={enlarged ? zoom*100+"%" : null} style:height={enlarged ? zoom*62+"vh" : null} viewBox="{box.x0} {box.y0} {box.width} {box.height}" role="img" aria-label={$_("edge.section")}>
    <defs>{@html patternDefs(section.shapes.map(shape => shape.line ? null : hatchOf(shape.kind, kozijn.frame.material)))}</defs>
    {#each section.shapes as shape}
      {#if shape.line}
        <path d={path(shape.points, false)} class="line {shape.kind}" stroke-dasharray={shape.dash} />
      {:else}
        {@const hatch = hatchOf(shape.kind, kozijn.frame.material)}
        <path d={path(shape.points, true)} class="part {shape.kind}" style:fill={hatch?.background} stroke-dasharray={shape.dash} />
        {#each hatch?.lines || [] as _line, j}
          <path d={path(shape.points, true)} fill="url(#{patternId(hatch, j)})" stroke="none" pointer-events="none" />
        {/each}
      {/if}
    {/each}
    {#each section.shapes.filter(s=>s.anchor) as shape}
      <line x1={shape.anchor[0]} y1={shape.anchor[1]} x2={shape.tag[0]} y2={shape.tag[1]} stroke="var(--amber)" stroke-width="0.5"/>
    {/each}
    {#each section.shapes.filter((s) => s.n) as shape}
      {@const [x, y] = shape.tag}
      <g class="tag">
        <circle cx={x} cy={y} r="5.5" />
        <text {x} {y} dy="2.4">{shape.n}</text>
      </g>
    {/each}
    {#each section.dimensions as dim}
      <path d={dim.path} stroke="var(--text-secondary)" stroke-width="0.35" fill="none" />
      <text transform="translate({dim.tx} {dim.ty}) rotate({dim.angle})" text-anchor="middle" font-size="6" fill="var(--text-primary)">{dim.label}</text>
    {/each}
    <text class="face" x={box.x0 + 3} y={box.y0 + 8}>{$_("edge.outside")}{section.orientation === "plan" ? " ↑" : " ←"}</text>
  </svg>
  </div>
  {#if !(side===3 && dts?.blocks?.length) && fields[chosen]?.fit?.sashOuter && kozijn.frame.material?.wood && !section.notes.includes("otherSystem")}
    <details class="settings">
      <summary>{$_("detail.principle")} · {$_("edge.side."+section.name)}</summary>
      <p>{$_("detail.explain")}</p>
      <fieldset disabled={busy || $hostFileRef?.readOnly}>
        {#if section.joint}
          <label>{$_("edge.legend.measured")} · V{fields[chosen].cellIndex+1}
            <input type="number" min="0" max="50" step="0.1" value={settings.measuredGaps?.[section.joint.key]??""}
              placeholder={section.joint.nominal ? section.joint.nominal+" ± 1 mm" : "mm"} onchange={e=>measure(e.currentTarget)}/>
          </label>
        {/if}
        {#if !section.legend.some(item=>item.kind==="outward")}
          {#if !section.opdek}<label>{$_("detail.stops")}<input type="number" min="5" max="40" step="0.1" required value={settings.stops} onchange={e=>numeric(e,"stops")} /></label>{/if}
          <label>{$_("detail.gap")}<input type="number" min="0" max="5" step="0.1" required value={settings.gap} onchange={e=>numeric(e,"gap")} /></label>
        {/if}
        {#if side===2}
          <label><input type="checkbox" checked={settings.protectedHead} onchange={e=>change({protectedHead:e.currentTarget.checked})}/> {$_("detail.shelter")}</label>
        {/if}
        {#if side===3}
          <label>{$_("detail.sill")}<select value={settings.sill} onchange={e=>change({sill:e.currentTarget.value})}>
            {#each ["wood","composite","stone","plastic"] as option}<option value={option}>{$_("edge.legend.threshold."+option)}</option>{/each}
          </select></label>
          {#if settings.sill!=="wood"}
            <label>{$_("detail.base")}<input type="number" min="5" max="150" step="0.5" required value={settings.base} onchange={e=>numeric(e,"base")}/></label>
          {/if}
          <label>{$_("detail.slope")}<input type="number" min="0" max="25" step="0.1" required value={settings.slope} onchange={e=>numeric(e,"slope")}/></label>
          <label>{$_("detail.level")}<input type="number" min="-200" max="2000" step="0.5" value={settings.aboveWater??""} onchange={e=>numeric(e,"aboveWater")}/></label>
          {#if !section.legend.some(item=>item.kind==="outward")}
            <label>{$_("detail.channel")}<select value={settings.channel} onchange={e=>change({channel:e.currentTarget.value})}>
              <option value="small">10 × 10 mm</option><option value="large">15 × 15 mm</option><option value="none">—</option>
            </select></label>
          {/if}
          {#if section.legend.some(i=>i.kind==="heel")}
            <label>{$_("detail.vents")}<select value={settings.ventilation} onchange={e=>change({ventilation:e.currentTarget.value})}>
              <option value="slots">6 × 25 mm</option><option value="holes">Ø 8 mm</option><option value="none">—</option>
            </select></label>
          {/if}
        {/if}
        <button class="save" type="button" disabled={!edge?.timberDetail} onclick={()=>change({...detailDefaults,measuredGaps:settings.measuredGaps})}>{$_("edge.standard")}</button>
      </fieldset>
    </details>
  {/if}

  {#if section.glazingRebate?.width && section.glazingRebate.depth}
    <p class="note">{$_("edge.glassSeat")} · {section.glazingRebate.width} × {section.glazingRebate.depth} mm</p>
  {/if}
  {#if section.rebate}
    <p class="note">{$_("edge.sponning")} · {section.rebate.width} × {section.rebate.depth} mm · {$_("edge.seat")} {section.seat} mm</p>
  {/if}
  <ol class="legend">
    {#each section.legend as item}
      <li>
        <span class="n">{item.n}</span>
        <span class="what">{$_("edge.legend." + item.kind)} <small>{item.detail}</small></span>
        {#if item.delivery}<span class="who {item.delivery}">{$_("edge.delivery." + item.delivery)}</span>{/if}
      </li>
    {/each}
  </ol>
  {#each section.notes as note}<p class="note">{$_("edge.sectionNote." + note)}</p>{/each}
  <p class="note">{$_("edge.sectionHint")}</p>
  <button class="save" type="button" onclick={download}>{$_("edge.saveSection")}</button>
</div>

<style>
  .dts {display:grid;gap:5px;font-size:12px;line-height:1.45;margin:6px 0;overflow-wrap:anywhere}
  .dts select {width:100%;margin:4px 0}
  .dts strong {color:var(--amber)}
  .doorsnede { margin-top: 8px; }
  .enlarged { position:fixed; inset:4vh 8vw; z-index:1000; background:var(--bg-surface); padding:16px; overflow:auto; box-shadow:0 0 0 100vmax #0008; }
  .enlarged .drawing { height:62vh; overflow:auto; }
  .enlarged svg { display:block; max-width:none; max-height:none; }
  .enlarged .legend, .enlarged .note { font-size:13px; }
  svg { width: 100%; max-height: 240px; background: var(--bg-surface-alt); border: var(--border-default); border-radius: var(--radius-sm); }
  .part { stroke: var(--text-primary); stroke-width: 0.5; vector-effect: non-scaling-stroke; fill: none; }
  .part.frame { fill: #d9b98a; }
  .part.finish { fill:#81b8a7; }
  .part.doorLeaf { fill:#d89c57; }
  .part.sash { fill:#e9b879; }
  .part.leafPanel { fill:#bd895c; }
  .part.threshold { fill:#8c9daa; }
  .part.cavity { fill:#f2faff; }
  .part.spacer { fill:#82919b; }
  .part.tray { fill:#677987; }
  .part.panelBead { fill:#efcd91; }
  .part.heel { fill:#00816f; }
  .line.drain { stroke:#0073b1; stroke-width:1.3; }
  .line.deflector { stroke:#425463; stroke-width:2; }
  .line.level { stroke:#00816f; stroke-width:1.1; }
  .settings { margin:6px 0; font-size:12px; }
  .settings summary { padding:8px; border-left:3px solid var(--amber); cursor:pointer; background:var(--bg-surface-alt); }
  .settings fieldset { display:flex; flex-wrap:wrap; gap:9px; align-items:end; border:none; padding:4px; }
  .settings input[type=number],.settings select { display:block; box-sizing:border-box; width:132px; padding:4px; margin-top:3px; border:1px solid var(--text-muted); background:var(--bg-surface); color:inherit; }
  .part.pane { fill:#b6e4f5; }
  .part.bead { fill:#efcd91; }
  .part.gasket { fill:#253846; }
  .part.carrier, .part.lat { fill: #b8864b; }
  .part.existing { fill: none; stroke-width: 1; }
  .part.outerLeaf { fill: #b5654a; }
  .part.innerLeaf { fill: #9a9a9a; }
  .part.insulation { fill: #e6d36a; }
  .part.seal { fill: #4a90d9; }
  .line { fill: none; stroke: #1f2933; stroke-width: 1.6; vector-effect: non-scaling-stroke; }
  .line.water { stroke: #2b6a3a; stroke-width: 2.4; }
  .line.folie { stroke: #c0392b; stroke-width: 1.4; }
  .tag circle { fill: var(--bg-surface, #fff); stroke: var(--amber); stroke-width: 0.8; }
  .tag text { font-size: 6.5px; text-anchor: middle; fill: var(--text-primary); }
  .face { font-size: 6.5px; fill: var(--text-muted); }
  .legend { margin: 6px 0 0; padding: 0; list-style: none; font-size: 10px; }
  .legend li { display: flex; gap: 6px; align-items: baseline; margin: 2px 0; }
  .n { flex: 0 0 14px; text-align: center; color: var(--amber); font-weight: 600; }
  .what { flex: 1; min-width: 0; color: var(--text-primary); }
  .what small { color: var(--text-muted); }
  .who { flex: 0 0 auto; padding: 0 5px; border-radius: 8px; border: 1px solid var(--border-color, #444); color: var(--text-muted); }
  .who.fabriek, .who.los { border-color: var(--amber); color: var(--text-primary); }
  .note { margin: 4px 0 0; font-size: 10px; color: var(--text-muted); }
  .save { margin-top: 6px; padding: 4px 9px; border: 1px solid var(--amber); border-radius: var(--radius-sm); background: transparent; color: var(--text-primary); cursor: pointer; font-size: 11px; }
</style>
