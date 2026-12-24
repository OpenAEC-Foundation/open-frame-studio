<script>
  import FactorySpec from "./FactorySpec.svelte";
  import PartDesk from "./PartDesk.svelte";
  import {processErrors} from "../../lib/partPlan.js";
  let factory=$state();
  import AansluitDoorsnede from "../panels/AansluitDoorsnede.svelte";
  import CoreDoorsnede from "../panels/CoreDoorsnede.svelte";
  import DividerDoorsneden from "../panels/DividerDoorsneden.svelte";
  import { _ } from "svelte-i18n";
  import { project, markDirty, hostFileRef, projectSaveToken } from "../../stores/project.js";
  import { allProfiles } from "../../stores/profiles.js";
  import { toast } from "../../stores/toast.js";
  import { invoke } from "../../lib/tauri.js";
  import { aansluitDoorsnede, edgeFields } from "../../lib/aansluitDoorsnede.js";
  import { scheduleCsv } from "../../lib/frameSchedule.js";
  import { emptyWorkshop, uid, capture, differences, changed, allocated, addBatch,
    materialKey, libraryIssues, measurements, discrepancies } from "../../lib/workshop.js";

  let {rows,edit}=$props();
  const tabs=["Revisies","Deelorders","Fabrieksbibliotheek","Praktijkcontrole","Onderdeelbladen"];
  const inspections=["Aanzicht en draairichting","Glascontour en glaslat","Sponningen en vier randen","Verbindingen en bewerkingen"];
  const sides=["Links","Rechts","Boven","Onder"];
  let tab=$state(0), busy=$state(false), selected=$state("");
  let work=$derived($project.workshop ?? emptyWorkshop());
  let locked=$derived(busy || $hostFileRef?.readOnly);
  let row=$derived(rows.find(r=>r.k.id===selected) || rows[0]);
  let id=$derived(row?.k.id);
  let ready=$derived(rows.every(r=>r.production));
  let actual=$derived(ready ? capture(rows,$allProfiles) : {});
  let last=$derived(work.revisions.at(-1));
  let revision=$state(""), target=$state(""), title=$state("");
  let base=$derived(work.revisions.find(r=>r.id===revision) || last);
  let compare=$derived(work.revisions.find(r=>r.id===target));
  let diff=$derived(base && (compare || ready) ? differences(base.frames,compare?.frames ?? actual) : []);
  let order=$state(""), building=$state(""), date=$state(""), planned=$state(1), count=$state(1), mirrored=$state(false);
  let supplier=$state(""), version=$state(""), hardware=$state(""), machining=$state(""), limit=$state(), curved=$state(false);
  let reference=$state(""), reviewer=$state(""), expected=$state({}), inspected=$state([]);
  let findings=$state(null), cells=$state.raw([]), query=0;
  let sill=$state.raw(null);
  let lib=$derived(work.libraries.find(l=>l.id===work.assignments[id]));
  let check=$derived(work.checks[id]);
  let mismatch=$derived(row ? discrepancies(row,expected) : []);
  let customerRules=$derived(row ? libraryIssues(row,lib) : []);
  let sections=$derived(row ? sides.flatMap((_,side)=>{
    const fields=edgeFields(row.k.frame,cells,side,sill);
    return (fields.length ? fields : [null]).map(field=>aansluitDoorsnede(row.k,side,{profiles:$allProfiles,field,dts:sill}));
  }) : []);
  let alerts=$derived(row ? [...row.issues,...customerRules,...(findings?.map(f=>f.text) ?? ["Randcontrole niet beschikbaar"]),
    ...(sill?.issue?[sill.issue]:[]),
    ...(sill?.releaseHolds??[]),
    ...sections.flatMap(s=>s.notes.filter(n=>n!=="noFixed").map(n=>sides[s.side]+" · "+$_("edge.sectionNote."+n))),
    ...(row.production?.dividerJoints||[]).filter(j=>j.issue).map(j=>j.pieceId+" · controleer penverbinding")] : []);
  $effect(()=>{
    const key=row?.k.id;
    const token=++query;
    findings=null;
    cells=[];
    sill=null;
    if(key) invoke("get_kozijn_geometry",{id:key}).then(g=>{if(token===query){cells=g.cellRects||[];sill=g.dts;}}).catch(()=>{});
    if (key) invoke("aansluiting_findings",{id:key}).then(a=>{if(token===query) findings=a;}).catch(()=>{});
  });
  $effect(()=>{
    planned=work.planned[id] ?? 1;
    const saved=work.checks[id];
    expected={...saved?.expected};
    inspected=[...(saved?.inspected||[])];
    reference=saved?.reference || "";
    reviewer=saved?.reviewer || "";
  });
  function takeRevision(w,name) {
    if (!ready || !rows.length || !name.trim()) throw Error("Vul een revisienaam in en wacht op de productielijsten.");
    const r={id:uid(),name:name.trim(),date:new Date().toISOString(),frames:actual};
    w.revisions.push(r);
    return r.id;
  }
  function baseline(w) {
    return last && !differences(last.frames,actual).length ? last.id : takeRevision(w,"Stand "+(w.revisions.length+1));
  }
  async function save(change) {
    if (locked) return;
    busy=true;
    const epoch=projectSaveToken().epoch;
    try {
      const next=JSON.parse(JSON.stringify(work));
      change(next);
      next.version++;
      const payload=JSON.stringify(next);
      await invoke("update_workshop",{projectId:$project.id,payload});
      if (epoch!==projectSaveToken().epoch) return;
      project.update(p=>({...p,workshop:JSON.parse(payload)}));
      markDirty();
      toast.success("Werkvoorbereiding bijgewerkt. Sla het project op om de wijzigingen te bewaren.");
      return true;
    } catch (e) {toast.error(String(e));}
    finally {busy=false;}
  }
  function exportFile(name,body,type="text/csv") {
    const link=document.createElement("a");
    link.href=URL.createObjectURL(new Blob([body],{type}));
    link.download=name; link.click();
    setTimeout(()=>URL.revokeObjectURL(link.href),10000);
  }
  function register(w,l) {
    if (![l.supplier,l.version,l.profile,l.material,l.machining].every(x=>typeof x==="string" && x.trim())
      || typeof l.hardware!=="string" || typeof l.curved!=="boolean" || !Number.isFinite(l.limit) || l.limit<=0)
      throw Error("Vul leverancier, versie, profiel, bewerkingsroute en maximale brutolengte in.");
    if(processErrors(l.process).length)throw Error(processErrors(l.process)[0]);
    if (w.libraries.some(a=>a.supplier===l.supplier && a.version===l.version && a.profile===l.profile))
      throw Error("Deze versie bestaat al. Kies een nieuw versienummer.");
    w.libraries.push({...l,id:uid()});
  }
  async function importLibrary(event) {
    const file=event.target.files?.[0], epoch=projectSaveToken().epoch;
    event.target.value="";
    if (!file) return;
    try {
      const list=JSON.parse(await file.text());
      if (epoch!==projectSaveToken().epoch || !Array.isArray(list) || !list.length) throw Error("Ongeldige bibliotheek");
      await save(w=>list.forEach(l=>register(w,l)));
    } catch(e) {toast.error(String(e));}
  }
  const label=l=>l.supplier+" · "+l.profile+" · "+l.version;
  const frameName=key=>rows.find(r=>r.k.id===key)?.k.mark || "Verwijderd "+key.slice(0,8);
  const stale=b=>!actual[b.frame] || changed(work,b,b.frame,actual[b.frame]);
  function batchCsv() {
    exportFile("deelorders.csv",scheduleCsv(["Deelorder","Bouwnummer","Datum","Merk","Exemplaar","Gespiegeld","Geleverd","Controle","Revisie"],
      work.batches.flatMap(b=>b.units.map(u=>[b.order,b.building,b.date,frameName(b.frame),u.id,u.mirrored?"Ja":"Nee",u.delivered?"Ja":"Nee",
        stale(b)?"Herzien":"",work.revisions.find(r=>r.id===b.baseline)?.name]))));
  }
</script>

<div class="prep">
  <nav>
    {#each tabs as text,i}<button class:chosen={tab===i} onclick={()=>tab=i}>{text}</button>{/each}
  </nav>
  {#if tab && row}
    <div class="bar">
      <label>Kozijn<select value={id} onchange={e=>selected=e.currentTarget.value}>
        {#each rows as r}<option value={r.k.id}>{r.k.mark} · {r.k.name} · {r.material}</option>{/each}
      </select></label>
      <button onclick={()=>edit(id)}>2D Editor ↗</button>
      <span>{row.k.frame.outerWidth} × {row.k.frame.outerHeight} mm · {row.summary}</span>
    </div>
  {/if}
  {#if !ready}<p>Productiegegevens ontbreken of worden berekend.</p>{/if}
  {#if $hostFileRef?.readOnly}<p>Dit project is alleen-lezen.</p>{/if}
  {#if tab===0}
    <h3>Projectstand vastleggen</h3>
    <div class="bar">
      <label>Revisienaam<input bind:value={title} placeholder="Bijv. R01 definitief ontwerp" /></label>
      <button class="primary" disabled={locked||!ready||!title.trim()||!rows.length} onclick={async()=>{
        if (await save(w=>takeRevision(w,title))) {title=""; revision=""; target="";}
      }}>Revisie vastleggen</button>
    </div>
    <p>Een revisie bewaart maten, profielen, aansluitingen en onderdelen voor vergelijking. De tekening blijft bewerkbaar.</p>
    {#if base}
      <h3>Wijzigingen per onderdeel · {diff.length}</h3>
      <div class="bar">
        <label>Van<select bind:value={revision}><option value="">Laatste · {last.name}</option>
          {#each work.revisions as r}<option value={r.id}>{r.name} · {new Date(r.date).toLocaleString("nl")}</option>{/each}
        </select></label>
        <label>Naar<select bind:value={target}><option value="">Huidig ontwerp</option>
          {#each work.revisions as r}<option value={r.id}>{r.name}</option>{/each}
        </select></label>
        <button disabled={!diff.length} onclick={()=>exportFile("revisie.csv",scheduleCsv(["Merk","Onderdeel","Van","Naar"],diff.map(d=>[d.mark,d.key,d.from,d.to])))}>Verschillen als CSV</button>
      </div>
      <table><thead><tr><th>Merk</th><th>Onderdeel</th><th>Van</th><th>Naar</th></tr></thead><tbody>
        {#each diff as d}<tr><td>{d.mark}</td><td>{d.key}</td>
          {#each [d.from,d.to] as value}<td>{#if value?.length>80}<details><summary>{value.slice(0,55)}…</summary>{value}</details>{:else}{value??"—"}{/if}</td>{/each}
        </tr>{:else}{#if ready||compare}<tr><td colspan="4">Geen verschillen gevonden</td></tr>{/if}{/each}
      </tbody></table>
    {/if}
  {:else if tab===1}
    {#if row}
      <h3>Exemplaren verdelen · {allocated(work,id)} van {planned||0} ingedeeld</h3>
      <div class="bar">
        <label>Totaal voor dit merk<input type="number" min="1" bind:value={planned} /></label>
        <label>Deelorder<input bind:value={order} /></label>
        <label>Bouwnummer<input bind:value={building} /></label>
        <label>Leverdatum<input type="date" bind:value={date} /></label>
        <label>Aantal<input type="number" min="1" bind:value={count} /></label>
        <label><input type="checkbox" bind:checked={mirrored}/> Gespiegeld</label>
        <button class="primary" disabled={locked||!ready} onclick={()=>save(w=>addBatch(w,id,baseline(w),order,building,date,planned,count,mirrored))}>Deelorder toevoegen</button>
      </div>
      <p>Spiegeling is een leverinstructie. Controleer de gespiegelde tekening apart. Aantallen gelden voor deze leverstaat.</p>
    {/if}
    <button disabled={!ready||!work.batches.length} onclick={batchCsv}>Leverstaat als CSV</button>
    {#each work.batches as b}
      <details class="block">
        <summary>{frameName(b.frame)} · {b.order} / bouw {b.building} · {b.date} · {b.units.filter(u=>u.delivered).length}/{b.units.length} geleverd
          {#if ready && stale(b)}<strong> · Ontwerp gewijzigd of verwijderd</strong>{/if}
        </summary>
        {#if ready && stale(b) && actual[b.frame]}
          <button disabled={locked || b.units.every(u=>u.delivered)} onclick={()=>save(w=>{
            const batch=w.batches.find(x=>x.id===b.id), pending=batch.units.filter(u=>!u.delivered);
            if(pending.length===batch.units.length) batch.baseline=baseline(w);
            else {batch.units=batch.units.filter(u=>u.delivered);w.batches.push({...batch,id:uid(),baseline:baseline(w),units:pending});}
          })}>Actuele revisie overnemen voor openstaande exemplaren</button>
        {/if}
        <table><tbody>{#each b.units as u,i}
          <tr><td>{i+1} · {u.id.slice(0,8)}</td>
            <td><label><input type="checkbox" checked={u.mirrored} disabled={locked||u.delivered} onchange={()=>save(w=>{
              w.batches.find(x=>x.id===b.id).units[i].mirrored=!u.mirrored;
            })}/> Gespiegeld</label></td>
            <td><label><input type="checkbox" checked={u.delivered} disabled={locked||(!u.delivered&&(!ready||stale(b)))} onchange={()=>save(w=>{
              w.batches.find(x=>x.id===b.id).units[i].delivered=!u.delivered;
            })}/> Geleverd</label></td>
            <td><button disabled={locked||u.delivered} onclick={()=>save(w=>{
              w.batches.find(x=>x.id===b.id).units.splice(i,1);w.batches=w.batches.filter(x=>x.units.length);
            })}>Uit deelorder halen</button></td></tr>
        {/each}</tbody></table>
      </details>
    {/each}

  {:else if tab===2}
    <h3>Fabrieksversie voor dit merk</h3>
    {#if row}
      <div class="bar">
        <label>Gekoppelde versie<select disabled={locked} value={lib?.id||""} onchange={e=>{
          const key=e.currentTarget.value;
          save(w=>{if(key)w.assignments[id]=key;else delete w.assignments[id];});
        }}>
          <option value="">Geen</option>
          {#each work.libraries as l}<option value={l.id}>{label(l)}</option>{/each}
        </select></label>
        {#if lib}<span>{lib.machining} · max. {lib.limit} mm · {lib.curved?"inclusief bogen":"recht werk"} · {lib.hardware||"beslag vrij"}</span>{/if}
      </div>
      {#each customerRules as message}<p class="warn">{message}</p>{/each}
      <h3>Nieuwe versie · {row.material} · {row.k.frame.profile?.id}</h3>
      <p>Neemt het basisprofiel en materiaal van het gekozen kozijn over. Een versie blijft ongewijzigd tot je een andere koppelt. De route is een werkplaatsinstructie.</p>
      <div class="bar">
        <label>Fabriek of leverancier<input bind:value={supplier}/></label>
        <label>Versie<input bind:value={version}/></label>
        <label>Verplicht beslag (zoektekst)<input bind:value={hardware} list="hw"/></label>
        <datalist id="hw">{#each row.production?.hardwareList||[] as h}<option value={h.component}>{h.description}</option>{/each}</datalist>
        <label>Bewerkingsroute<input bind:value={machining}/></label>
        <label>Max. bruto (mm)<input type="number" min="1" bind:value={limit}/></label>
        <label><input type="checkbox" bind:checked={curved}/> Boogbewerking</label>
        {#key id}
          <FactorySpec bind:this={factory} {row} {locked} register={process=>save(w=>register(w,{supplier:supplier.trim(),version:version.trim(),
            material:materialKey(row.k),profile:row.k.frame.profile.id,hardware:hardware.trim(),machining:machining.trim(),limit,curved,...(process?{process}:{})}))}/>
        {/key}
      </div>
    {/if}
    <div class="bar">
      <button disabled={!work.libraries.length} onclick={()=>exportFile("fabrieksregels.json",JSON.stringify(work.libraries,null,2),"application/json")}>Bibliotheek exporteren</button>
      <label>Bibliotheek toevoegen<input type="file" accept=".json" disabled={locked} onchange={importLibrary}/></label>
    </div>
    {#each work.libraries as l}
      <div class="block">{label(l)} · {l.machining} · {l.limit} mm · {l.hardware||"beslag vrij"}
        <button onclick={()=>{supplier=l.supplier;version="";hardware=l.hardware;machining=l.machining;limit=l.limit;curved=l.curved;factory?.loadSpec(l.process);}}>Als uitgangspunt</button>
      </div>
    {/each}
  {:else if tab===4 && row}
    {#if row.production}
      {#key id}
        <PartDesk {row} {lib} {locked} {exportFile} planned={work.planned[id]??1} revision={last&&ready&&!differences({[id]:last.frames[id]},{[id]:actual[id]}).length?last.name:""} />
      {/key}
    {/if}
  {:else if row}
    <h3>Vergelijk met een gecontroleerde werkplaatstekening</h3>
    <p>Voer de gegevens van de referentietekening in. Deze vergelijking is geen productievrijgave. De verbindingentelling omvat de eindverbindingen van tussenregels en de boogverbindingen.</p>
    {#if check}
      <p class="block">Opgeslagen controle · {check.reference} · {check.reviewer} · {new Date(check.date).toLocaleString("nl")}
      {#if ready && (changed(work,check,id,actual[id]) || check.library!==(lib?.id??null))}<strong> · Opnieuw controleren na wijziging</strong>{/if}</p>
    {/if}
    <div class="bar">
      <label>Tekening en revisie<input bind:value={reference}/></label>
      <label>Gecontroleerd door<input bind:value={reviewer}/></label>
    </div>
    <div class="split">
      <table><thead><tr><th>Kenmerk</th><th>Model</th><th>Tekening</th><th>Verschil</th></tr></thead><tbody>
        {#each Object.entries(measurements(row)) as [key,value]}
          <tr><td>{key} {key==="glasoppervlak"?"(m²)":["breedte","hoogte"].includes(key)?"(mm)":""}</td>
            <td>{value??"—"}</td><td><input aria-label={key} type="number" min="0" step="any" bind:value={expected[key]}/></td>
            <td>{expected[key]==null||value==null?"—":Number((value-expected[key]).toFixed(4))}</td></tr>
        {/each}
      </tbody></table>
      <div>
        <h3>Aandachtspunten · {new Set([...alerts,...mismatch]).size}</h3>
        {#each [...new Set([...alerts,...mismatch])] as message}<p class="warn">{message}</p>{/each}
        {#each inspections as item}<label class="inspect"><input type="checkbox" value={item} bind:group={inspected}/> {item}</label>{/each}
        <p>{inspected.length} van {inspections.length} visuele controles uitgevoerd</p>
        <button disabled={!ready} onclick={()=>exportFile("praktijkcontrole.csv",scheduleCsv(["Merk","Tekening","Controleur","Kenmerk","Model","Referentie"],
          [...Object.entries(measurements(row)).map(([key,v])=>[row.k.mark,reference,reviewer,key,v,expected[key]]),
           ...inspections.map(item=>[row.k.mark,reference,reviewer,item,inspected.includes(item)?"Gecontroleerd":"Open",""]),
           ...[...new Set(alerts)].map(issue=>[row.k.mark,reference,reviewer,"Aandachtspunt",issue,""])]))}>Controlestaat als CSV</button>
        <button class="primary" disabled={locked||!ready||!reference.trim()||!reviewer.trim()||Object.keys(measurements(row)).some(k=>!(expected[k]>=0) || expected[k]==null)}
          onclick={()=>save(w=>{w.checks[id]={reference,reviewer,date:new Date().toISOString(),baseline:baseline(w),library:lib?.id??null,expected,inspected};})}>Controle vastleggen</button>
      </div>
    </div>
    <h3>Randdetails en sponningen · mm</h3>
    <div class="sections">
      {#each sides as name,i}
        <div><h4>{name}</h4>{#if i===3 && row.k.frame.aansluiting?.dorpel==="aluminium"}<CoreDoorsnede kozijn={row.k} side={i}/>{:else}<AansluitDoorsnede kozijn={row.k} side={i}/>{/if}</div>
      {/each}
      <div><DividerDoorsneden kozijn={row.k} open/></div>
    </div>
  {:else}
    <p>Voeg een kozijn toe in de editor.</p>
  {/if}
</div>

<style>
  .prep { overflow:auto; flex:1; padding:0 18px 26px; font-size:13px; color:var(--text-primary); }
  nav,.bar { display:flex; flex-wrap:wrap; gap:12px; align-items:end; margin:12px 0; }
  nav { position:sticky; top:0; background:var(--bg-surface); padding:10px 0; z-index:2; margin:0; border-bottom:1px solid var(--border-subtle); }
  button,select,input { padding:7px; background:var(--bg-surface-alt); color:inherit; border:1px solid var(--border-color,#84909c); border-radius:4px; font:inherit; }
  button { cursor:pointer; }
  button:disabled { opacity:.5; cursor:default; }
  .primary,.chosen { background:var(--amber); color:#201705; font-weight:600; }
  input[type=number] { width:92px; }
  label input:not([type=checkbox]),select { display:block; margin-top:5px; max-width:320px; }
  h3 { margin:18px 0 8px; font-size:15px; }
  p { color:var(--text-secondary); max-width:85ch; line-height:1.55; }
  .warn { border-left:3px solid var(--amber); padding-left:8px; margin:6px 0; }
  .block { padding:12px; background:var(--bg-surface-alt); margin:8px 0; }
  .inspect { display:block; margin:10px 0; }
  summary { cursor:pointer; }
  table { width:100%; border-collapse:collapse; font-variant-numeric:tabular-nums; }
  th,td { text-align:left; padding:8px; border-bottom:1px solid var(--border-subtle); max-width:34vw; overflow-wrap:anywhere; }
  th { background:var(--bg-surface-alt); }
  .split,.sections { display:grid; gap:16px; grid-template-columns:repeat(auto-fit,minmax(min(420px,100%),1fr)); align-items:start; }
  .sections { grid-template-columns:repeat(auto-fit,minmax(min(300px,100%),1fr)); }
</style>
