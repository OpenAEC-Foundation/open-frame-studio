<script>
  import { _ } from "svelte-i18n";
  import { onMount } from "svelte";
  import { invoke } from "../../lib/tauri.js";
  import { currentKozijn } from "../../stores/kozijn.js";
  import { get } from "svelte/store";
  import { markDirty } from "../../stores/project.js";
  import { toast } from "../../stores/toast.js";

  let ceChecks = [];
  let skhChecks = [];
  let perfClass = null;
  let loading = false;
  let dop = null;
  let dopLoading = false;
  let declared = null;

  // The classes of a test and who stands for them. Only what the maker fills
  // in is declared; the rest of the DoP says NPD.
  const MAKER = ["manufacturer", "address", "notifiedBody", "report"];
  const CLASSES = [["water", "9A"], ["wind", "C3/B3"], ["air", "4"], ["sound", "Rw 35 (-1;-4) dB"], ["burglar", "RC2"], ["impact", ""], ["safetyDevices", ""]];

  const EMPTY = Object.fromEntries([...MAKER, ...CLASSES.map(c => c[0]), "maxWidthMm", "maxHeightMm"].map(key => [key, ""]));
  const setDeclared = (key, value) => { declared = { ...declared, [key]: value }; };

  async function loadDeclared() {
    try {
      const own = (await invoke("get_project_declaration")) ?? {};
      declared = { ...EMPTY, ...own, maxWidthMm: own.maxWidthMm || "", maxHeightMm: own.maxHeightMm || "" };
    } catch { declared = null; }
  }
  async function saveDeclared() {
    const filled = Object.values(declared).some(v => v);
    const data = { ...declared, maxWidthMm: Number(declared.maxWidthMm) || 0, maxHeightMm: Number(declared.maxHeightMm) || 0 };
    try {
      await invoke("set_project_declaration", { json: filled ? JSON.stringify(data) : null });
      markDirty();
      toast.success?.($_("cert.declaredSaved"));
      if (dop) await generateDop();
    } catch (e) {
      toast.error?.(e?.message ?? String(e));
    }
  }

  onMount(() => { runChecks(); loadDeclared(); });

  async function generateDop() {
    const k = get(currentKozijn);
    if (!k) return;
    dopLoading = true;
    try {
      dop = await invoke("generate_dop_for_kozijn", { id: k.id });
    } catch (e) {
      console.error("DoP genereren mislukt:", e);
      toast.error?.($_("cert.dopFailed"));
    }
    dopLoading = false;
  }

  async function runChecks() {
    const k = get(currentKozijn);
    if (!k) return;
    loading = true;
    try {
      const result = await invoke("check_certification", { id: k.id });
      ceChecks = result?.ceMarking?.checks || [];
      skhChecks = result?.skhKomo?.checks || [];
      perfClass = result?.performanceClass || null;
    } catch (e) {
      console.error("Certificatie-check mislukt:", e);
    }
    loading = false;
  }

  $: allCePassed = ceChecks.length > 0 && ceChecks.every(c => c.passed);
  $: allSkhPassed = skhChecks.length > 0 && skhChecks.every(c => c.passed);
</script>

<div class="view">
  <div class="toolbar">
    <h2>{$_("cert.title")}</h2>
    <div class="toolbar-actions">
      <button class="action-btn" onclick={runChecks}>{$_("cert.check")}</button>
      <button class="action-btn primary" onclick={generateDop} disabled={!$currentKozijn}>
        {dopLoading ? $_("cert.generating") : $_("cert.generateDop")}
      </button>
    </div>
  </div>

  <p class="scope-note">{$_("cert.scopeNote")}</p>

  {#if !$currentKozijn}
    <p class="hint">{$_("cert.selectFrame")}</p>
  {:else if loading}
    <p class="hint">{$_("cert.checking")}</p>
  {:else}
    <div class="cert-section">
      <div class="section-header">
        <h3>CE EN 14351-1</h3>
        {#if ceChecks.length > 0}
          <span class="badge" class:pass={allCePassed} class:fail={!allCePassed}>
            {allCePassed ? $_("cert.passed") : $_("cert.attention")}
          </span>
        {/if}
      </div>
      {#if ceChecks.length === 0}
        <p class="hint">{$_("cert.noCe")}</p>
      {:else}
        <div class="checks-grid">
          {#each ceChecks as check}
            <div class="check-card" class:check-pass={check.passed} class:check-fail={!check.passed}>
              <div class="check-icon">{check.passed ? "\u2713" : "\u2717"}</div>
              <div class="check-content">
                <span class="check-req">{check.requirement || "\u2014"}</span>
                <span class="check-detail">{$_("cert.valueLabel")} {check.value ?? "\u2014"} | {$_("cert.requiredLabel")} {check.expected ?? "\u2014"}</span>
              </div>
            </div>
          {/each}
        </div>
      {/if}
    </div>

    <div class="cert-section">
      <div class="section-header">
        <h3>SKH / KOMO</h3>
        {#if skhChecks.length > 0}
          <span class="badge" class:pass={allSkhPassed} class:fail={!allSkhPassed}>
            {allSkhPassed ? $_("cert.passed") : $_("cert.attention")}
          </span>
        {/if}
      </div>
      {#if skhChecks.length === 0}
        <p class="hint">{$_("cert.noSkh")}</p>
      {:else}
        <div class="checks-grid">
          {#each skhChecks as check}
            <div class="check-card" class:check-pass={check.passed} class:check-fail={!check.passed}>
              <div class="check-icon">{check.passed ? "\u2713" : "\u2717"}</div>
              <div class="check-content">
                <span class="check-req">{check.requirement || "\u2014"}</span>
                <span class="check-detail">{$_("cert.valueLabel")} {check.value ?? "\u2014"} | {$_("cert.requiredLabel")} {check.expected ?? "\u2014"}</span>
              </div>
            </div>
          {/each}
        </div>
      {/if}
    </div>

    {#if perfClass}
      <div class="cert-section">
        <div class="section-header">
          <h3>{$_("cert.perfTitle")}</h3>
        </div>
        <div class="perf-grid">
          <div class="perf-card"><span class="perf-lbl">{$_("cert.air")}</span><span class="perf-val">{perfClass.airPermeability || "—"}</span><span class="perf-std">EN 12207</span></div>
          <div class="perf-card"><span class="perf-lbl">{$_("cert.water")}</span><span class="perf-val">{perfClass.waterTightness || "—"}</span><span class="perf-std">EN 12208</span></div>
          <div class="perf-card"><span class="perf-lbl">{$_("cert.wind")}</span><span class="perf-val">{perfClass.windResistance || "—"}</span><span class="perf-std">EN 12210</span></div>
          <div class="perf-card"><span class="perf-lbl">{$_("cert.thermal")}</span><span class="perf-val">{perfClass.thermalTransmittance || "—"}</span><span class="perf-std">EN ISO 10077</span></div>
          <div class="perf-card"><span class="perf-lbl">{$_("cert.sound")}</span><span class="perf-val">{perfClass.soundInsulation || "—"}</span><span class="perf-std">EN ISO 717-1</span></div>
          <div class="perf-card"><span class="perf-lbl">{$_("cert.burglar")}</span><span class="perf-val">{perfClass.burglarResistance || "—"}</span><span class="perf-std">EN 1627</span></div>
        </div>
      </div>
    {/if}

    {#if declared}
      <details class="cert-section declared">
        <summary>{$_("cert.declaredTitle")}</summary>
        <p class="hint">{$_("cert.declaredHint")}</p>
        <div class="declared-grid">
          {#each MAKER as key}
            <label>{$_("cert.d." + key)}<input maxlength="200" value={declared[key]} oninput={(e) => setDeclared(key, e.currentTarget.value)} /></label>
          {/each}
          <label>{$_("cert.d.maxWidthMm")}<input type="number" min="0" max="20000" value={declared.maxWidthMm} oninput={(e) => setDeclared("maxWidthMm", e.currentTarget.value)} /></label>
          <label>{$_("cert.d.maxHeightMm")}<input type="number" min="0" max="20000" value={declared.maxHeightMm} oninput={(e) => setDeclared("maxHeightMm", e.currentTarget.value)} /></label>
          {#each CLASSES as [key, example]}
            <label>{$_("cert.d." + key)}<input maxlength="200" placeholder={example} value={declared[key]} oninput={(e) => setDeclared(key, e.currentTarget.value)} /></label>
          {/each}
        </div>
        <button class="action-btn" onclick={saveDeclared}>{$_("cert.declaredSave")}</button>
      </details>
    {/if}

    {#if dop && dop.dopNumber}
      <div class="cert-section dop-section">
        <div class="section-header">
          <h3>{$_("cert.dopTitle")}</h3>
          <span class="badge neutral">{$_("quotation.status.draft")}</span>
        </div>
        <div class="dop-doc">
          <div class="dop-head">
            <div class="dop-no">{dop.dopNumber}</div>
            <div class="dop-product">{dop.productType}</div>
          </div>
          <div class="dop-meta">
            <div><span class="lbl">{$_("props.kozijn")}</span><span>{dop.kozijnMark} — {dop.kozijnName}</span></div>
            <div><span class="lbl">{$_("cert.intendedUse")}</span><span>{dop.intendedUse}</span></div>
            <div><span class="lbl">{$_("cert.harmonisedStandard")}</span><span>{dop.harmonisedStandard}</span></div>
            <div><span class="lbl">{$_("cert.avcp")}</span><span>{dop.avcpSystem}</span></div>
            <div><span class="lbl">{$_("props.material")}</span><span>{dop.material}</span></div>
            <div><span class="lbl">{$_("cert.size")}</span><span>{Math.round(dop.widthMm)} × {Math.round(dop.heightMm)} mm</span></div>
            <div><span class="lbl">{$_("cert.uw")}</span><span>{dop.declaredUw.toFixed(2)} W/m²K</span></div>
            <div><span class="lbl">{$_("cert.notifiedBody")}</span><span class:placeholder={dop.notifiedBody.startsWith("[")}>{dop.notifiedBody}</span></div>
            <div><span class="lbl">{$_("cert.manufacturer")}</span><span class:placeholder={dop.manufacturer.startsWith("[")}>{dop.manufacturer}</span></div>
          </div>

          <table class="dop-table">
            <thead><tr>
              <th>{$_("cert.characteristic")}</th><th>{$_("cert.performance")}</th><th>{$_("cert.standard")}</th>
            </tr></thead>
            <tbody>
              {#each dop.characteristics as ch}
                <tr>
                  <td>{ch.characteristic}</td>
                  <td class:npd={ch.performance === "NPD"}>{ch.performance}</td>
                  <td class="std">{ch.standard}</td>
                </tr>
              {/each}
            </tbody>
          </table>

          {#if dop.openPoints?.length}
            <div class="open-points">
              <b>{$_("cert.openPoints")}</b>
              <ul>{#each dop.openPoints as point}<li>{point}</li>{/each}</ul>
            </div>
          {/if}
          <p class="dop-statement">{dop.conformityStatement}</p>
        </div>
      </div>
    {/if}
  {/if}
</div>

<style>
  .view { flex: 1; display: flex; flex-direction: column; padding: var(--sp-4); overflow: auto; }
  .toolbar { display: flex; justify-content: space-between; align-items: center; margin-bottom: var(--sp-3); }
  .toolbar h2 { font-size: 16px; color: var(--text-primary); margin: 0; }
  .toolbar-actions { display: flex; gap: var(--sp-2); }
  .action-btn { padding: var(--sp-2) var(--sp-4); background: var(--bg-surface-alt); color: var(--text-primary); border: 1px solid var(--border-color, #333); border-radius: var(--radius-sm); font-size: 12px; font-weight: 600; cursor: default; }
  .action-btn.primary { background: var(--amber); color: var(--bg-surface); border-color: transparent; }
  .hint { color: var(--text-muted); font-size: 13px; font-style: italic; }
  .scope-note { padding: var(--sp-2) var(--sp-3); margin: 0 0 var(--sp-4); border-left: 3px solid var(--amber); background: var(--bg-surface-alt); color: var(--text-secondary); font-size: 12px; }

  .cert-section { margin-bottom: var(--sp-4); }
  .section-header { display: flex; align-items: center; gap: var(--sp-3); margin-bottom: var(--sp-2); }
  .section-header h3 { font-size: 13px; font-weight: 700; color: var(--amber); text-transform: uppercase; letter-spacing: 0.04em; margin: 0; }
  .badge { padding: 2px 8px; border-radius: 10px; font-size: 10px; font-weight: 600; }
  .badge.pass { background: rgba(34, 197, 94, 0.15); color: #22c55e; }
  .badge.fail { background: rgba(239, 68, 68, 0.15); color: #ef4444; }

  .checks-grid { display: flex; flex-direction: column; gap: var(--sp-2); }
  .check-card { display: flex; align-items: center; gap: var(--sp-3); padding: var(--sp-2) var(--sp-3); background: var(--bg-surface-alt); border-radius: var(--radius-sm); border-left: 3px solid transparent; }
  .check-card.check-pass { border-left-color: #22c55e; }
  .check-card.check-fail { border-left-color: #ef4444; }
  .check-icon { font-size: 14px; font-weight: 700; width: 20px; text-align: center; }
  .check-pass .check-icon { color: #22c55e; }
  .check-fail .check-icon { color: #ef4444; }
  .check-content { display: flex; flex-direction: column; gap: 1px; }
  .check-req { font-size: 12px; font-weight: 600; color: var(--text-primary); }
  .check-detail { font-size: 11px; color: var(--text-muted); }

  .badge.neutral { background: rgba(107, 114, 128, 0.18); color: #9aa0a8; }
  .action-btn:disabled { opacity: 0.5; }

  .perf-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: var(--sp-2); }
  .perf-card { display: flex; flex-direction: column; gap: 1px; padding: var(--sp-2) var(--sp-3); background: var(--bg-surface-alt); border-radius: var(--radius-sm); border-left: 3px solid var(--amber); }
  .perf-lbl { font-size: 10px; text-transform: uppercase; letter-spacing: 0.04em; color: var(--text-muted); }
  .perf-val { font-size: 14px; font-weight: 700; color: var(--text-primary); }
  .perf-std { font-size: 10px; color: var(--text-muted); }

  .declared summary { font-size: 13px; font-weight: 700; color: var(--text-primary); }
  .declared-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: var(--sp-2) var(--sp-3); margin: var(--sp-2) 0 var(--sp-3); }
  .declared-grid label { display: flex; flex-direction: column; gap: 2px; font-size: 11px; color: var(--text-secondary); }
  .declared-grid input { padding: var(--sp-1) var(--sp-2); background: var(--bg-surface-alt); color: var(--text-primary); border: 1px solid var(--border-color, #333); border-radius: var(--radius-sm); font-size: 12px; }
  .open-points { font-size: 12px; color: var(--text-primary); border-left: 3px solid var(--amber); padding-left: var(--sp-3); margin-bottom: var(--sp-3); }
  .open-points ul { margin: var(--sp-1) 0 0; padding-left: var(--sp-4); }

  .dop-doc { background: var(--bg-surface-alt); border: 1px solid var(--border-color, #333); border-radius: var(--radius-sm); padding: var(--sp-4); }
  .dop-head { border-bottom: 2px solid var(--amber); padding-bottom: var(--sp-2); margin-bottom: var(--sp-3); }
  .dop-no { font-size: 11px; font-weight: 700; letter-spacing: 0.06em; color: var(--amber); text-transform: uppercase; }
  .dop-product { font-size: 16px; font-weight: 700; color: var(--text-primary); }
  .dop-meta { display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); gap: var(--sp-2) var(--sp-4); margin-bottom: var(--sp-3); }
  .dop-meta > div { display: flex; flex-direction: column; gap: 1px; font-size: 12px; }
  .dop-meta .lbl { font-size: 10px; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-muted); }
  .dop-meta span:not(.lbl) { color: var(--text-primary); }
  .dop-meta .placeholder { color: #d97706; font-style: italic; }
  .dop-table { width: 100%; border-collapse: collapse; font-size: 12px; margin-bottom: var(--sp-3); }
  .dop-table thead th { text-align: left; padding: var(--sp-2) var(--sp-3); font-size: 10px; text-transform: uppercase; letter-spacing: 0.04em; color: var(--text-muted); border-bottom: 2px solid var(--border-color, #333); }
  .dop-table tbody td { padding: var(--sp-2) var(--sp-3); border-bottom: 1px solid var(--border-color, #333); color: var(--text-primary); }
  .dop-table td.std { color: var(--text-muted); font-size: 11px; }
  .dop-table td.npd { color: var(--text-muted); font-style: italic; }
  .dop-statement { font-size: 11px; color: var(--text-secondary); font-style: italic; line-height: 1.5; margin: 0; }
</style>
