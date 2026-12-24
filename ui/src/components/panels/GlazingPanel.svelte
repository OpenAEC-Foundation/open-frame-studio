<script>
  import { _ } from "svelte-i18n";
  import { onMount } from "svelte";
  import { currentKozijn, selectedCellIndex, updateCellGlazing } from "../../stores/kozijn.js";
  import { invoke } from "../../lib/tauri.js";
  import { toast } from "../../stores/toast.js";

  const FALLBACK_PRESETS = [
    { type: "Enkel", thickness: 6, ug: 5.8, panes: [{ thicknessMm: 6, paneType: "float" }], spacer: "aluminium" },
    { type: "Dubbel", thickness: 20, ug: 2.8, panes: [{ thicknessMm: 4, paneType: "float" }, { thicknessMm: 4, paneType: "float" }], spacer: "aluminium" },
    { type: "HR++", thickness: 24, ug: 1.0, panes: [{ thicknessMm: 4, paneType: "float" }, { thicknessMm: 4, paneType: "low-e" }], spacer: "warm-edge" },
    { type: "HR+++", thickness: 30, ug: 0.7, panes: [{ thicknessMm: 4, paneType: "float" }, { thicknessMm: 4, paneType: "low-e" }, { thicknessMm: 4, paneType: "low-e" }], spacer: "super-spacer" },
    { type: "Triple", thickness: 36, ug: 0.5, panes: [{ thicknessMm: 4, paneType: "low-e" }, { thicknessMm: 4, paneType: "float" }, { thicknessMm: 4, paneType: "low-e" }], spacer: "super-spacer" },
  ];

  let GLASS_PRESETS = [...FALLBACK_PRESETS];

  onMount(async () => {
    try {
      const library = await invoke("get_glass_library", {});
      if (library && Array.isArray(library) && library.length > 0) {
        GLASS_PRESETS = library.map(g => ({
          type: g.type || g.name,
          thickness: g.totalThicknessMm ?? g.thicknessMm ?? g.thickness,
          ug: g.ug || g.ugValue || 1.0,
          panes: g.panes || [],
          spacer: g.spacer || g.spacerType || "warm-edge",
        }));
      }
    } catch (e) {
      // Glass library not available, use fallback presets
    }
  });

  const PANE_TYPES = ["float", "gehard", "gelamineerd", "low-e"];
  $: SPACER_TYPES = [
    { value: "aluminium", label: $_('glazing.spacerAluminium') },
    { value: "warm-edge", label: $_('glazing.spacerWarmEdge') },
    { value: "super-spacer", label: $_('glazing.spacerSuperSpacer') },
  ];

  $: cell = $currentKozijn && $selectedCellIndex !== null
    ? $currentKozijn.cells[$selectedCellIndex]
    : null;

  $: glazing = cell?.glazing || null;

  function applyPreset(preset) {
    if ($selectedCellIndex === null || !$currentKozijn) return;
    const newGlazing = {
      glassType: preset.type,
      thicknessMm: preset.thickness,
      ugValue: preset.ug,
      panes: preset.panes,
      spacerType: preset.spacer,
    };
    saveGlazing(newGlazing);
  }

  // a comma or a point; out of range or empty: back to the usual value
  function savePsi(text) {
    const psi = parseFloat(text.replace(",", "."));
    const { psiValue, ...rest } = glazing;
    saveGlazing(psi >= 0 && psi <= 0.5 ? { ...rest, psiValue: psi } : rest);
  }

  async function saveGlazing(value) {
    try {
      await updateCellGlazing($selectedCellIndex, value);
    } catch (e) {
      toast.error(String(e));
    }
  }
</script>

{#if glazing}
  <div class="glazing-panel">
    <h3>{$_('glazing.title')}</h3>

    <div class="field">
      <label>{$_('glazing.glassType')}</label>
      <select value={glazing.glassType} onchange={(e) => applyPreset(GLASS_PRESETS.find(p => p.type === e.target.value) || GLASS_PRESETS[2])}>
        {#if !GLASS_PRESETS.some(p => p.type === glazing.glassType)}
          <option value={glazing.glassType}>{glazing.glassType}</option>
        {/if}
        {#each GLASS_PRESETS as preset}
          <option value={preset.type}>{preset.type}</option>
        {/each}
      </select>
    </div>

    <div class="field-row">
      <div class="field">
        <label>{$_('glazing.thickness')}</label>
        <div class="value">{glazing.thicknessMm}</div>
      </div>
      <div class="field">
        <label>{$_('glazing.ugValue')}</label>
        <div class="value ug-badge" class:ug-good={glazing.ugValue < 1.3} class:ug-ok={glazing.ugValue >= 1.3 && glazing.ugValue < 2.0} class:ug-poor={glazing.ugValue >= 2.0}>
          {glazing.ugValue} W/m²K
        </div>
      </div>
    </div>

    <div class="field">
      <label>{$_('glazing.composition')}</label>
      <div class="pane-stack">
        {#each (glazing.panes || []) as pane, i}
          {#if i > 0}
            <div class="spacer-row">
              <span class="spacer-line"></span>
              <span class="spacer-label">{glazing.spacerType || "warm-edge"}</span>
              <span class="spacer-line"></span>
            </div>
          {/if}
          <div class="pane-row">
            <span class="pane-thickness">{pane.thicknessMm}mm</span>
            <select class="pane-type-select" value={pane.paneType} disabled>
              {#each PANE_TYPES as pt}
                <option value={pt}>{pt}</option>
              {/each}
            </select>
          </div>
        {/each}
        {#if !glazing.panes || glazing.panes.length === 0}
          <div class="pane-row">
            <span class="pane-thickness">{glazing.thicknessMm}mm</span>
            <span class="pane-type">{glazing.glassType}</span>
          </div>
        {/if}
      </div>
    </div>

    <div class="field">
      <label>{$_('glazing.spacer')}</label>
      <select value={glazing.spacerType || "warm-edge"} onchange={(e) => { const { psiValue, ...rest } = glazing; saveGlazing({ ...rest, spacerType: e.target.value }); }}>
        {#each SPACER_TYPES as st}
          <option value={st.value}>{st.label}</option>
        {/each}
      </select>
    </div>

    <div class="field">
      <label for="glazing-psi">{$_('glazing.psi')} (W/mK)</label>
      <input id="glazing-psi" type="text" inputmode="decimal" value={glazing.psiValue ?? ""} placeholder={$_('glazing.psiHint')}
        onchange={(e) => { savePsi(e.target.value); e.target.value = glazing.psiValue ?? ""; }} />
    </div>
  </div>
{/if}

<style>
  .glazing-panel {
    margin-bottom: var(--sp-4);
  }

  h3 {
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--amber);
    margin-bottom: var(--sp-3);
    padding-bottom: var(--sp-2);
    border-bottom: var(--border-default);
  }

  .field {
    margin-bottom: var(--sp-3);
  }

  .field label {
    display: block;
    font-size: 11px;
    font-weight: 600;
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    margin-bottom: var(--sp-1);
  }

  .field select, .field input {
    width: 100%;
    box-sizing: border-box;
    padding: var(--sp-2) var(--sp-3);
    background: var(--bg-surface-alt);
    border: var(--border-default);
    border-radius: var(--radius-sm);
    color: var(--text-primary);
    font-size: 12px;
  }

  .field select:focus, .field input:focus {
    outline: none;
    border-color: var(--amber);
    box-shadow: 0 0 0 2px rgba(217, 119, 6, 0.2);
  }

  .field-row {
    display: flex;
    gap: var(--sp-2);
  }

  .field-row .field {
    flex: 1;
  }

  .value {
    font-size: 13px;
    color: var(--text-primary);
    padding: var(--sp-2) 0;
  }

  .ug-badge {
    font-weight: 600;
    padding: 2px 6px;
    border-radius: var(--radius-sm);
    font-size: 12px;
    display: inline-block;
  }

  .ug-good { color: #16A34A; background: rgba(22, 163, 74, 0.1); }
  .ug-ok { color: #F59E0B; background: rgba(245, 158, 11, 0.1); }
  .ug-poor { color: #DC2626; background: rgba(220, 38, 38, 0.1); }

  .pane-stack {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: var(--sp-2);
    background: var(--bg-surface-alt);
    border-radius: var(--radius-sm);
    border: var(--border-default);
  }

  .pane-row {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    padding: 2px 4px;
    background: rgba(147, 197, 253, 0.15);
    border-radius: 2px;
  }

  .pane-thickness {
    font-size: 11px;
    font-weight: 700;
    color: var(--text-primary);
    min-width: 32px;
  }

  .pane-type-select, .pane-type {
    font-size: 10px;
    color: var(--text-muted);
    background: transparent;
    border: none;
    padding: 0;
  }

  .spacer-row {
    display: flex;
    align-items: center;
    gap: var(--sp-1);
    padding: 0 4px;
  }

  .spacer-line {
    flex: 1;
    height: 1px;
    background: var(--scaffold-gray);
  }

  .spacer-label {
    font-size: 9px;
    color: var(--scaffold-gray);
    text-transform: uppercase;
    white-space: nowrap;
  }
</style>
