<script>
  import BarcodePrint from "./BarcodePrint.svelte";
  import FrameSheets from "./FrameSheets.svelte";
  import {amount} from "../../lib/ifcSession.js";
  let sheets=false,labelsOpen=false;
  import { _, locale } from "svelte-i18n";
  import { kozijnen, project } from "../../stores/project.js";
  import Workshop from "./Workshop.svelte";
  import { currentKozijn, selectKozijn } from "../../stores/kozijn.js";
  import { activeWorkspaceView } from "../../stores/ui.js";
  import { toast } from "../../stores/toast.js";
  import { invoke } from "../../lib/tauri.js";
  import { scheduleRows, scheduleCsv } from "../../lib/frameSchedule.js";

  let search = "", material = "", review = false, expanded = null, preparing = false;
  let data = null, generation = 0, opening = false;
  async function load(frames) {
    const request = ++generation;
    data = null;
    if (!frames.length) return;
    try {
      const result = await invoke("get_production_data_project", {});
      if (request === generation) data = result ?? [];
    } catch (error) {
      if (request === generation) data = [];
    }
  }
  $: load($kozijnen);
  $: rows = scheduleRows($kozijnen, data, $_);
  $: materials = [...new Set(rows.map(r => r.material))].sort();
  $: if (!materials.includes(material)) material = "";
  $: visible = rows.filter(r => (!material || r.material === material) &&
    (!review || r.issues.length) && r.details.includes(search.trim().toLowerCase()));
  $: columns = ["kozijnstaat.mark", "kozijnstaat.name", "schedule.check", "kozijnstaat.material",
    "kozijnstaat.width", "kozijnstaat.height", "kozijnstaat.cells", "schedule.panes",
    "schedule.area", "schedule.panels", "schedule.cuts", "kozijnstaat.panelTypes",
    "schedule.fill", "kozijnstaat.ugValue", "kozijnstaat.columns", "kozijnstaat.rows"].map(key => $_(key)).concat("Aantal");
  $: decimal = new Intl.NumberFormat($locale || "nl", {useGrouping:false, minimumFractionDigits:2, maximumFractionDigits:2});
  function values(r, format) {
    const { k } = r;
    return [k.mark, k.name, r.issues.join(" · "), r.material, Math.round(k.frame.outerWidth), Math.round(k.frame.outerHeight),
      r.cells, r.panes, r.area == null ? null : format.format(r.area), r.panels, r.cuts, r.summary, r.fillings,
      r.ug.map(value => format.format(value)).join(" / "),
      k.layout ? $_("schedule.free") : k.grid.columns.length, k.layout ? "—" : k.grid.rows.length, amount(k)];
  }
  const metrics = ["cells","panes","area","panels","cuts"];
  function total(list, key, format) {
    if (list.some(r => r[key] == null)) return "—";
    const sum = list.reduce((n,r) => n + r[key]*amount(r.k), 0);
    return key === "area" ? format.format(sum) : sum;
  }
  async function edit(id) {
    opening = true;
    try {
      if ($currentKozijn?.id !== id) await selectKozijn(id);
      if ($currentKozijn?.id === id && $kozijnen.some(k => k.id === id)) activeWorkspaceView.set("editor");
    } catch (error) {
      toast.error(String(error));
    } finally { opening = false; }
  }
  function download() {
    const blob = new Blob([scheduleCsv([...columns,"Toepassing"], visible.map(row => [...values(row, decimal),row.k.interior?"Binnenkozijn":"Buitenkozijn"]))], {type:"text/csv;charset=utf-8"});
    const link = document.createElement("a");
    link.href = URL.createObjectURL(blob);
    link.download = "Open-Frame-Studio-kozijnstaat.csv";
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 10000);
  }
</script>
<svelte:window onofs-labels={()=>labelsOpen=true}/>

<div class="kozijnstaat">
  <div class="switch">
    <button class:chosen={!preparing} onclick={() => preparing=false}>{$_("tabs.kozijnstaat")}</button>
    <button class:chosen={preparing} onclick={() => preparing=true}>{$_("schedule.workshop")}</button>
  </div>
  {#if preparing && $project}
    {#key $project.id}
      <Workshop {rows} {edit} />
    {/key}
  {:else if !$kozijnen.length}
    <div class="empty-state"><p>{$_("kozijnstaat.noKozijnen")}</p></div>
  {:else}
    <div class="filters">
      <input type="search" bind:value={search} placeholder={$_("schedule.search")} aria-label={$_("schedule.search")} />
      <select bind:value={material} aria-label={$_("kozijnstaat.material")}>
        <option value="">{$_("schedule.all")}</option>
        {#each materials as name}<option value={name}>{name}</option>{/each}
      </select>
      <label><input type="checkbox" bind:checked={review} /> {$_("schedule.review")} ({rows.filter(r => r.issues.length).length})</label>
      <button onclick={() => { search = ""; material = ""; review = false; }}>{$_("schedule.reset")}</button>
      {#if data && rows.some(r => !r.production)}
        <button onclick={() => load($kozijnen)}>{$_("schedule.retry")}</button>
      {/if}
      <button disabled={!visible.length} onclick={()=>sheets=true}>Grafische kozijnstaat</button>
      {#if sheets}<FrameSheets frames={visible.map(r=>r.k)} close={()=>sheets=false}/>{/if}
      <button disabled={!visible.length} onclick={()=>labelsOpen=true}>Barcodes</button>
      {#if labelsOpen}<BarcodePrint rows={visible} close={()=>labelsOpen=false}/>{/if}
      <button class="export" disabled={!data || !visible.length} onclick={download}>{$_("schedule.export")} · {visible.length}</button>
    </div>
    <div class="note">{$_("schedule.note")}</div>
    <div class="table-wrapper">
      <table>
        <thead><tr>
          {#each columns as title, i}<th class:num={i >= 4 && i <= 10}>{title}</th>{/each}
        </tr></thead>
        <tbody>
          {#each visible as row, i (row.k.id)}
            {@const k = row.k}
            {@const open = expanded === k.id}
            <tr class:active={open} class:alt={i % 2 === 1}>
              <td><button class="mark" aria-expanded={open} onclick={() => expanded = open ? null : k.id}>{open ? "▾" : "▸"} {k.mark || "—"}</button></td>
              <td>{k.name} <small>{k.interior?"Binnenkozijn":"Buitenkozijn"}</small> <button disabled={opening} onclick={() => edit(k.id)}>{$_("tabs.editor")} ↗</button></td>
              <td class="issues">{#each row.issues as issue}<div>{issue}</div>{:else}—{/each}</td>
              {#each values(row, decimal).slice(3) as value, j}
                <td class:num={j >= 1 && j <= 7}>{value === "" ? "—" : value ?? "—"}</td>
              {/each}
            </tr>
            {#if open && row.production}
              <tr><td colspan={columns.length}>
                <div class="parts">
                  {#each [row.production.cutList, row.production.glassList, row.production.panelList] as items, n}
                    <section>
                      <strong>{$_(["production.cutList","production.glassList","production.panelList"][n])} · mm</strong>
                      {#each items as item}
                        <div>{item.pieceId} · {item.quantity}× {item.profileName || item.glassType || item.panelType}
                          {#if n === 0}
                            · {$_("production.net")} {item.netLengthMm.toFixed(1)} · {$_("production.gross")} {item.grossLengthMm?.toFixed(1) ?? "—"}
                          {:else}
                            · {item.widthMm.toFixed(1)} × {item.heightMm.toFixed(1)}
                            {#if item.cutContour} · {$_("schedule.contour")}{/if}
                          {/if}
                        </div>
                      {:else}—{/each}
                    </section>
                  {/each}
                </div>
              </td></tr>
            {/if}
          {:else}
            <tr><td colspan={columns.length}>{$_("schedule.none")}</td></tr>
          {/each}
        </tbody>
        {#if visible.length}
          <tfoot><tr>
            <td colspan="2">{$_("kozijnstaat.total", { values: { count: visible.length } })}</td>
            <td colspan="4">{$_("schedule.review")} · {visible.filter(r => r.issues.length).length}</td>
            {#each metrics as key}<td class="num">{total(visible,key,decimal)}</td>{/each}
            <td colspan="5"></td><td>{visible.reduce((n,r)=>n+amount(r.k),0)}</td>
          </tr></tfoot>
        {/if}
      </table>
    </div>
  {/if}
</div>

<style>
  .switch { display:flex; gap:5px; padding:6px 12px; border-bottom:1px solid var(--border-subtle); color:var(--text-primary); font-size:13px; }
  .switch .chosen { border-bottom:3px solid var(--amber); font-weight:600; }
  .filters, .parts { display:flex; flex-wrap:wrap; align-items:center; gap:10px; padding:12px; }
  .filters, .note, .parts { font-size:12px; color:var(--text-primary); }
  .parts { align-items:flex-start; gap:24px; line-height:1.75; white-space:normal; max-width:85vw; }
  .note { padding:0 12px 10px; color:var(--text-secondary); }
  input[type=search], select, button { padding:5px 8px; border:1px solid var(--border-subtle); border-radius:4px;
    background:var(--bg-surface-alt); color:inherit; font:inherit; }
  input[type=search] { width:235px; }
  button { cursor:pointer; }
  button:hover, button:focus-visible { outline:1px solid var(--amber); }
  button:disabled { opacity:.55; cursor:default; }
  .export { margin-left:auto; background:var(--amber); color:#201705; font-weight:600; }
  .mark { font-weight:700; }
  .issues { white-space:normal; min-width:155px; max-width:290px; font-size:12px; overflow-wrap:anywhere; }
  .issues div { border-left:3px solid var(--amber); padding-left:6px; margin:3px 0; }
  .kozijnstaat { display:flex; flex-direction:column; height:100%; min-width:0; background:var(--bg-surface); }
  .table-wrapper { overflow:auto; flex:1; }
  tfoot { position:sticky; bottom:0; }
  .empty-state {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 100%;
    min-height: 200px;
  }

  .empty-state p {
    color: var(--text-muted);
    font-size: 14px;
  }



  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 13px;
    color: var(--text-primary);
  }

  thead {
    position: sticky;
    top: 0;
    z-index: 1;
  }

  thead tr {
    background: var(--bg-ribbon);
    color: var(--text-on-dark);
  }

  th {
    padding: 8px 8px;
    text-align: left;
    font-weight: 600;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    white-space: nowrap;
    border-bottom: 2px solid var(--amber);
  }

  th.num {
    text-align: right;
  }

  tbody tr {
    background: var(--bg-surface);
    cursor: default;
    transition: background 0.1s;
  }

  tbody tr.alt {
    background: var(--bg-surface-alt);
  }

  tbody tr:hover {
    background: rgba(217, 119, 6, 0.08);
  }

  tbody tr.active {
    background: rgba(217, 119, 6, 0.15);
    outline: 2px solid var(--amber);
    outline-offset: -2px;
  }

  td {
    padding: 6px 8px;
    white-space: nowrap;
    border-bottom: 1px solid var(--border-subtle, rgba(255, 255, 255, 0.06));
  }

  td.num {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  tfoot tr {
    background: var(--bg-surface-alt);
    border-top: 2px solid var(--amber);
  }

  tfoot td {
    padding: 8px 8px;
    font-weight: 600;
    font-size: 12px;
    color: var(--text-muted);
  }
</style>
