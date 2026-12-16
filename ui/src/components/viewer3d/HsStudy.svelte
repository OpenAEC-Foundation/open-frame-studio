<script>
  import {updateEdgeConfig} from "../../stores/kozijn.js";
  import {hostFileRef} from "../../stores/project.js";
  import {studyDxf} from "../../lib/sillCad.js";
  import HsCadImport from "./HsCadImport.svelte";
  import {preview} from "./hsStudy.js";
  import {untrack} from "svelte";
  let {kozijn,study}= $props();
  let dialog, canvas=$state(), open=$state(false),busy=$state(false),error=$state("");
  let view=$state("Wagens");
  const preset=untrack(()=>kozijn.frame.edges?.[3]?.hsStudy);
  let input=$state(preset?{...preset}:{system:"si",fb:1500,fh:2100,groove:20,packer:5});
  let linked=$state(!!preset?.mount);
  let left=$state(untrack(()=>!!kozijn.frame.edges?.[3]?.slideLeft));
  let clearance=$state(preset?.mount?.clearance);
  let datum=$state(preset?.mount?.datum), spindle=$state(preset?.mount?.spindle);
  let gu=$state(preset?.mount?.gu_slot??[null,null,null,null]);
  let roller=$state(preset?.mount?.roller_slot??[22,null]);
  let custom=$state(!!(preset?.mount?.gu_slot||preset?.mount?.roller_slot));
  function blankJig(){
    return {reference:"",fb:null,system:"",depth:null,stile:null,axes:[null,null,null,null],pockets:[[null,null,null,null]],drills:[[null,0,null,null]]};
  }
  let useJig=$state(!!preset?.mount?.jig);
  let jig=$state(preset?.mount?.jig?JSON.parse(JSON.stringify(preset.mount.jig)):blankJig());
  const order=$derived(linked?{
    ...(input.system==="gu"&&clearance!=null?{clearance}:{}),
    ...(useJig?{jig:{...jig,system:input.system,pockets:input.system==="ro"?[]:jig.pockets}}:{}),
    datum:input.system==="si"?0:datum,spindle:input.system==="si"?45.5:spindle,
    gu_slot:input.system==="gu"&&custom?gu:null,
    roller_slot:input.system==="ro"&&custom?roller:null
  }:null);
  // Rust serializes struct members in declaration order. CAD readers can
  // produce equivalent objects with a different property order.
  function sameMount(a,b){
    if(a===b)return true;
    if(!a||!b||typeof a!=="object"||typeof b!=="object"||Array.isArray(a)!==Array.isArray(b))return false;
    const keys=Object.keys(a);
    return keys.length===Object.keys(b).length&&keys.every(k=>Object.hasOwn(b,k)&&sameMount(a[k],b[k]));
  }
  const current=$derived(study && ["system","groove","packer"].every(k=>study.input[k]===input[k]) &&
    (linked ? left===!!kozijn.frame.edges?.[3]?.slideLeft : study.input.fb===input.fb&&study.input.fh===input.fh) &&
    sameMount(study.input.mount??null,order)?study:null);
  let imported=$state("");
  async function takeCad(data,reference,complete,lockOnly){
    const m=study.installed,ro=input.system==="ro";
    if(input.system==="gu"&&data.lock){custom=true;gu=[...data.lock]}
    if(lockOnly){
      imported=reference+(input.system==="gu"?" · Slotkast ingevuld. Controleer en sla op bij het kozijn.":" · Slotkast komt overeen met de berekende bewerking. Wagenmal ongewijzigd.");
      return;
    }
    if(ro && data.pockets.length){custom=true;roller=data.pockets[0].slice(2)}
    jig={...(data.contours?{contours:data.contours}:{}),reference,fb:m.moving.width,system:input.system,depth:m.depth,stile:m.stile,
      axes:data.axes.length?[...data.axes]:[null,null,null,null],
      pockets:ro?[]:data.pockets.length?data.pockets.map(p=>[...p]):[[null,null,null,null]],
      drills:data.drills.length?data.drills.map(p=>[...p]):[[null,0,null,null]]};
    useJig=true;
    imported=complete?"CAD-maten overgenomen. Controleer de pui en sla het project op.":"Deelgegevens ingelezen. Vul de ontbrekende maten in en sla de ordermal op.";
    if(complete)await apply();
  }
  async function apply(remove=false){
    busy=true;error="";
    if(!remove && linked && useJig && input.system==="ro" && !custom){busy=false;error="Vul eerst de wagenmaat van het profiel in.";return}
    try{
      view="Wagens";
      await updateEdgeConfig(3,{hsStudy:remove?null:{...input,mount:order},...(!remove&&linked?{slideLeft:left}:{})},kozijn.id);
      if(remove)dialog.close();
    }catch(e){error=String(e)}finally{busy=false}
  }
  $effect(()=>{
    if(open && canvas && current && !current.issue)return preview(canvas,current,view);
  });
  function cad(){
    const url=URL.createObjectURL(new Blob([studyDxf(current)],{type:"application/dxf"}));
    Object.assign(document.createElement("a"),{href:url,download:kozijn.mark+"-"+input.system+"-beslag.dxf"}).click();
    setTimeout(()=>URL.revokeObjectURL(url),2000);
  }
</script>
<button class="launcher" onclick={()=>{dialog.showModal();open=true}}>Hefschuifbeslag · {study?.issue?"Controle nodig · ":""}{study?.title.split("  /")[0]??"GU / SIEGENIA / Roto"}</button>
<dialog bind:this={dialog} onclose={()=>open=false} aria-label="Hefschuifbeslag">
  <header><strong>{kozijn.mark}　 /　 Hefschuifbeslag</strong><button onclick={()=>dialog.close()}>Sluiten ×</button></header>
  {#if linked && study?.installed && study.input.system===input.system && study.input.groove===input.groove && study.input.packer===input.packer}
    <HsCadImport {study} disabled={busy||$hostFileRef?.readOnly} onimport={takeCad}/>
  {:else}
    <div class="profile">Voor CAD-import kies je Koppel aan pui en sla je de beslagset eerst op met een passend profiel.</div>
  {/if}
  {#if imported&&!error&&!study?.issue}<div class="profile">{imported}</div>{/if}
  <form onsubmit={e=>{e.preventDefault();apply()}}>
    <label>Beslagset<select bind:value={input.system} onchange={()=>{clearance=undefined;datum=undefined;spindle=undefined;useJig=false;jig=blankJig();custom=false;gu=[null,null,null,null];roller=[22,null]}}>
      <option value="si">SIEGENIA HS 300 · hout 92</option>
      <option value="gu">GU-934 · hout</option>
      <option value="ro">Roto Patio Lift · kunststof</option>
    </select></label>
    <label><input type="checkbox" bind:checked={linked}/> Koppel aan pui</label>
    {#if linked}
      <label>Buitenaanzicht<select bind:value={left}><option value={true}>Schuif links</option><option value={false}>Schuif rechts</option></select></label>
      {#if input.system==="gu"}
        <label>Tussenruimte zonder dorpel (mm)<input type="number" step="any" min="1" placeholder="Automatisch" bind:value={clearance}/></label>
        <button type="button" onclick={()=>clearance=28}>P1786 / P1850 · 28 mm</button>
      {/if}
      {#if input.system!=="si"}
        <label>{input.system==="ro"?"Oplegvlak":"Dekrail"} boven onderkant<input type="number" step="any" required bind:value={datum}/></label>
        <label>Greepas uit sluitkant<input type="number" min="1" step="any" required bind:value={spindle}/></label>
        <label><input type="checkbox" bind:checked={custom}/> {input.system==="gu"?"Ordermaat kast":"Ordermaat wagens"}</label>
        {#if custom && input.system==="gu"}
          {#each ["Breedte","Lengte","Diepte","Hart t.o.v. GH"] as label,i}
            <label>{label}<input required type="number" step="any" bind:value={gu[i]}/></label>
          {/each}
        {:else if custom}
          <label>Breedte<input required type="number" step="any" bind:value={roller[0]}/></label>
          <label>Diepte<input required type="number" step="any" bind:value={roller[1]}/></label>
        {/if}
      {/if}
      <label><input type="checkbox" bind:checked={useJig}/> Ordermal invoeren</label>
      {#if useJig}
        <fieldset>
          <legend>Ordermal · onderzijde schuifdeel · mm</legend>
          {#each jig.contours??[] as cut,i}
            <div>F{i+1} · {cut.points.length} hoekpunten · {cut.depth} mm diep
              <button type="button" onclick={()=>{jig.contours.splice(i,1);if(!jig.contours.length)delete jig.contours}}>Verwijder contour</button>
            </div>
          {/each}
          <div class="measures">
            <label>Tekening en revisie<input required maxlength="112" bind:value={jig.reference}/></label>
            {#each [["fb","Vleugelbreedte"],["stile","Stijlbreedte"],["depth","Vleugeldiepte"]] as field}
              <label>{field[1]}<input required type="number" step="any" min="1" bind:value={jig[field[0]]}/></label>
            {/each}
          </div>
          <small>X oplopend vanaf sluitkant. Z vanaf hart vleugel, positief naar binnen. Diepte vanaf onbewerkte onderkant.</small>
          <div class="measures">
            {#each jig.axes as _,i}
              <label>Wielas {i+1} · X<input required type="number" step="any" min="0" bind:value={jig.axes[i]}/></label>
            {/each}
          </div>
          {#if input.system!=="ro"}
            {#each jig.pockets as _,i}
              <div class="measures">Groef {i+1}
                {#each ["Start X","Lengte","Breedte","Diepte"] as field,j}
                  <label>{field}<input required type="number" step="any" min="0" bind:value={jig.pockets[i][j]}/></label>
                {/each}
              </div>
            {/each}
            <button type="button" onclick={()=>jig.pockets.length===1?jig.pockets.push([null,null,null,null]):jig.pockets.pop()}>{jig.pockets.length===1?"+ Tweede groef":"Tweede groef verwijderen"}</button>
          {:else}
            <small>Gebruik de wagenmaat hierboven. Het voorste slot is open aan de sluitkant. Vijf boringen Ø3,5 volgens blad 74.</small>
          {/if}
          {#each jig.drills as _,i}
            <div class="measures">Boring {i+1}
              {#each ["X","Z","Diameter","Totale diepte"] as field,j}
                <label>{field}<input required type="number" step="any" bind:value={jig.drills[i][j]}/></label>
              {/each}
              {#if jig.drills.length>1}<button type="button" onclick={()=>jig.drills.splice(i,1)}>Verwijder</button>{/if}
            </div>
          {/each}
          {#if jig.drills.length<10}
            <button type="button" onclick={()=>jig.drills.push([null,0,input.system==="ro"?3.5:null,null])}>+ Boring</button>
          {/if}
        </fieldset>
      {/if}
    {:else}
      <label>Vleugel B<input required type="number" min="1" bind:value={input.fb}/></label>
      <label>Vleugel H<input required type="number" min="1" bind:value={input.fh}/></label>
    {/if}
    {#if input.system==="ro"}
      <label>Groefdiepte<input required type="number" min="0" step="any" bind:value={input.groove}/></label>
      <label>Onderlegger<input required type="number" min="0" step="any" bind:value={input.packer}/></label>
    {/if}
    <button class="primary" disabled={busy || $hostFileRef?.readOnly}>Opslaan bij kozijn</button>
    {#if study}<button type="button" disabled={busy || $hostFileRef?.readOnly} onclick={()=>apply(true)}>Verwijder studie</button>{/if}
  </form>
  {#if linked}
    <div class="profile">Kozijndiepte {kozijn.frame.frameDepth} mm · stel de doorsnede in bij het vleugelprofiel.
      {#if input.system==="si"} Hout 92 mm en tussenruimte 30 mm vragen minimaal 214 mm kozijnruimte.
      {:else if input.system==="ro"} Vul het oplegvlak en de greepas in volgens de profieltekening. Zonder doorsnede tonen we alleen wagenlengtes.
      {:else} Zonder ordermaat blijft de GU-kast onbewerkt. Voer de afstand tot de onderkant van de dekrail in.{/if}
    </div>
  {/if}
  <div class="notice">{#if linked}Koppeling in mm · vervangt de vakverdeling door een schuifdeel en een vast deel. Zonder rail geldt een middenverdeling. Gebruik uitsluitend ordermaten.{:else}Los controlemodel in mm · vul de werkelijke vleugelmaat in. De studie wijzigt de pui en dorpel niet.{/if} Geen CNC-vrijgave.</div>
  {#if error}<p>{error}</p>{/if}
  {#if current?.issue}<p>{current.issue}</p>
  {:else if current}
    <main>
      <section>
        <nav>
          {#each (input.system==="gu"?["Wagens","Aandrijving","Sluitpunten"]:["Wagens","Boringen","Kast","Buitenkom","Bediening"]) as v}
            <button aria-pressed={view===v} onclick={()=>view=v}>{v}</button>
          {/each}
        </nav>
        <canvas bind:this={canvas}></canvas>
        <small>Draai en zoom met de muis · {view==="Wagens"?"Wagenassen en behuizing schematisch. "+(current.mills?"Turkoois geeft de freeslengte aan.":""):input.system==="gu"?"Schematisch productmodel, geen freestekening.":input.system==="ro"?"Los proefstuk, geen profieldoorsnede.":"Proefstuk 92 mm, kast met schijffrees Ø200."}</small>
      </section>
      <aside>
        <h3>{current.title}</h3>
        {#if current.installed}
          {@const m=current.installed}
          <div><b>{m.member}</b> · FB {m.moving.width} × FH {m.moving.height} · stijl {m.stile} × {m.depth}</div>
          <div>Tussenruimte {+(m.axis-m.fixed_axis-m.depth).toFixed(3)} mm · greephoogte {m.height} mm</div>
          <div>As X {m.handle_x} · Y {m.handle_y} vanaf linksboven · Z {m.axis} vanaf buiten</div>
          <button onclick={()=>dialog.close()}>Terug naar de pui in 3D</button>
        {/if}
        <b>GH {current.gh} vanaf {current.datum}</b>
        {#each current.rows as row}<div>{row}</div>{/each}
        {#if current.holes.length}
          <table><thead><tr><th>Ø</th><th>Vanaf GH</th><th>Hoogte</th></tr></thead>
          <tbody>{#each current.holes as [dy,d]}<tr><td>{d}</td><td>{dy}</td><td>{current.gh+dy}</td></tr>{/each}</tbody></table>
        {/if}
        {#if current.tooling}
          {@const t=current.tooling}
          <h3>Loopwerk en boormallen</h3>
          {#if t.axes.length}<b>{t.drills.length?"Orderassen":"Vectorreferentie, geen boormaat"} · X {t.axes.join(" / ")}</b>{/if}
          {#each t.notes as note}<div>{note}</div>{/each}
          <div>{t.origin} · {t.locks.join(" / ")}</div>
          {#if t.optional.length}<div>Optioneel · {t.optional.join(" / ")}</div>{/if}
          {#each t.hold as hold}<p>{hold}</p>{/each}
        {/if}
        {#each current.holds as hold}<p>{hold}</p>{/each}
        <small>{current.source}</small>
        <button onclick={cad}>Controleblad DXF ↓</button>
        <small>Ook opgenomen in de werkplaats-PDF van dit kozijn.</small>
      </aside>
    </main>
  {:else}<p>Controleer de maten en sla de keuze op om de 3D-details te bekijken.</p>{/if}
</dialog>
<style>
  input[type=checkbox]{display:inline;width:auto}
  .launcher{position:absolute;bottom:14px;left:12px}
  dialog{width:min(1120px,94vw);max-height:92vh;padding:0;border:0;border-radius:10px;color:#21374a;background:white;font:14px/1.45 system-ui;margin:auto}
  dialog::backdrop{background:#10243699}
  header,form,nav{display:flex;align-items:center;gap:8px;flex-wrap:wrap}
  header{justify-content:space-between;background:#173449;color:white;padding:13px 20px;font-size:17px}
  form{padding:15px 20px;align-items:end}
  label,small{display:block;font-size:12px}
  button,input,select{background:white;border:1px solid #becbd4;padding:7px 10px;color:#21374a;border-radius:5px;font:13px system-ui}
  button{cursor:pointer} button:hover{border-color:#087681}
  input,select{display:block;margin-top:3px}input{width:85px}
  button:disabled{opacity:.55}
  button[aria-pressed=true],.primary{background:#086f74;color:white;border-color:#086f74}
  fieldset{width:100%;border:1px solid #becbd4} .measures{display:flex;align-items:end;gap:8px;flex-wrap:wrap;margin:8px 0}
  .profile{padding:0 20px 10px;font-size:13px}
  .notice,p{padding:9px 20px;background:#fff3dc;color:#87420d;margin:0}
  main{display:grid;grid-template-columns: minmax(0,1.65fr) minmax(320px,1fr)}
  section{padding:16px;background:#e9eff3;min-width:0}
  canvas{width:100%;height:49vh;display:block}
  aside{padding:16px;max-height:60vh;overflow:auto;font-size:13px}
  aside div,aside small,aside p{padding:6px 0}
  h3{margin:0 0 8px}table{width:100%;text-align:left;background:#eff5f5;font-variant-numeric:tabular-nums;padding:6px}
  @media(max-width:820px){main{grid-template-columns:1fr}}
</style>