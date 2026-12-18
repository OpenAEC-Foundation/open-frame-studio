<script>
  import { _ } from "svelte-i18n";
  import {
    currentKozijn,
    currentGeometry,
    selectedCellIndex,
    updateCellGlaslat,
  } from "../../stores/kozijn.js";

  let { visible = true } = $props();

  const POSITIONS = [
    { value: "binnen", labelKey: "profileEditor.inside" },
    { value: "buiten", labelKey: "profileEditor.outside" },
  ];

  const DEFAULT_GLASLAT = {
    position: "binnen",
    material: "meranti",
    widthMm: 15,
    heightMm: 17,
    mitered: true,
  };

  let collapsed = $state(false);

  let selectedCell = $derived(
    $currentKozijn && $selectedCellIndex !== null
      ? $currentKozijn.cells[$selectedCellIndex]
      : null
  );

  // Glaslatten apply to glazed cells (not closed panels / ventilation grilles).
  let isGlazed = $derived(
    !!selectedCell &&
      selectedCell.panelType !== "panel" &&
      selectedCell.panelType !== "ventilation"
  );

  let fit = $derived($currentGeometry?.cellRects?.find(c => c.cellIndex === $selectedCellIndex)?.fit);
  let gl = $derived({
    ...DEFAULT_GLASLAT,
    ...(selectedCell?.glaslat || {}),
    ...(fit && { position: fit.beadPosition, heightMm: fit.beadHeight, widthMm: fit.beadWidth, mitered: fit.beadMitered }),
    ...(fit?.beadMaterial && { material: fit.beadMaterial }),
  });
  let material = $derived($currentKozijn?.frame?.material);
  let timber = $derived(typeof material === "object" || material === "wood_aluminum");
  let minHeight = $derived(Math.max(17, fit?.contours?.rebateHeight ?? (fit ? fit.day.x - fit.rebate.x : 17)));
  let minWidth = $derived(gl.position === "buiten" ? 15 : 13);

  async function update(patch) {
    if ($selectedCellIndex === null) return;
    const saved = selectedCell?.glaslat;
    // A change of side or corner treatment should not freeze clip width at
    // today's glass thickness. A zero dimension uses the carrier profile.
    const sameBead = saved && saved.material.trim() === gl.material;
    const dimensions = timber ? {} : {
      widthMm: sameBead ? saved.widthMm : 0,
      heightMm: sameBead ? saved.heightMm : 0,
    };
    await updateCellGlaslat($selectedCellIndex, { ...gl, ...dimensions, ...patch });
  }
</script>

{#if visible && isGlazed && fit}
  <div class="glaslat-panel">
    <button class="collapse-header" onclick={() => (collapsed = !collapsed)}>
      <span class="collapse-icon" class:open={!collapsed}>&#9656;</span>
      <h3>{$_("shapeManager.validation.glazingBead")}</h3>
    </button>

    {#if !collapsed}
      <div class="section">
        <div class="field-row">
          <div class="field">
            <label>{$_("profileEditor.position")}</label>
            <select value={gl.position} onchange={(e) => update({ position: e.target.value })}>
              {#each POSITIONS as p}
                <option value={p.value}>{$_(p.labelKey)}</option>
              {/each}
            </select>
          </div>
          <div class="field">
            <label>{$_("props.material")}</label>
            <input value={gl.material} onchange={(e) => update({ material: e.target.value })} />
          </div>
        </div>

        <div class="field-row">
          <div class="field">
            <label>{$_("props.width")}</label>
            <input
              type="number"
              min={timber ? 10 : 0.1} step="any"
              value={gl.widthMm}
              onchange={(e) => update({ widthMm: parseFloat(e.target.value) })}
            />
          </div>
          <div class="field">
            <label>{$_("props.height")}</label>
            <input
              type="number"
              min={timber ? 10 : 0.1} step="any"
              value={gl.heightMm}
              onchange={(e) => update({ heightMm: parseFloat(e.target.value) })}
            />
          </div>
        </div>

        <label class="check">
          <input
            type="checkbox"
            checked={gl.mitered}
            onchange={(e) => update({ mitered: e.target.checked })}
          />
          {$_("glazing.beadMitred")}
        </label>

        {#if timber && gl.heightMm + 0.0001 < minHeight}
          <p class="warn">{$_("glazing.beadTooLow", { values: { mm: +minHeight.toFixed(2) } })}</p>
        {/if}
        {#if timber && gl.widthMm < minWidth}
          <p class="warn">{$_("glazing.beadTooNarrow", { values: { mm: minWidth } })}</p>
        {/if}
      </div>
    {/if}
  </div>
{/if}

<style>
  .glaslat-panel {
    border-top: var(--border-default);
  }
  .collapse-header {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 8px 12px;
    background: transparent;
    cursor: pointer;
  }
  .collapse-header h3 {
    margin: 0;
    font-size: 12px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-primary);
  }
  .collapse-icon {
    display: inline-block;
    transition: transform 0.15s;
    color: var(--text-muted);
  }
  .collapse-icon.open {
    transform: rotate(90deg);
  }
  .section {
    padding: 4px 12px 12px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 3px;
    flex: 1;
  }
  .field label {
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--text-muted);
  }
  .field input,
  .field select {
    width: 100%;
    padding: 4px 6px;
    background: var(--bg-surface-alt);
    border: var(--border-default);
    border-radius: var(--radius-sm);
    color: var(--text-primary);
    font-size: 12px;
  }
  .field-row {
    display: flex;
    gap: 8px;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: var(--text-primary);
  }
  .warn {
    margin: 0;
    font-size: 11px;
    color: var(--amber, #d97706);
  }
</style>
