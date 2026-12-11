<script>
  import { _ } from "svelte-i18n";
  import PanelDrawing from "./PanelDrawing.svelte";
  import {
    currentKozijn,
    selectedCellIndex,
    selectedLayoutLeafId,
    updateCellPanelFilling,
    setKozijnLayout,
  } from "../../stores/kozijn.js";
  import { ensureIds, findNode, patchVulling } from "../../lib/layout.js";

  let { visible = true } = $props();

  const FILLING_TYPES = [
    { value: "sandwich" },
    { value: "solid" },
    { value: "door_panel" },
    { value: "ventilation" },
    { value: "blind" },
  ];
  const MOUNTINGS = [
    { value: "kalf" },
    { value: "glass" },
  ];

  const DEFAULT_FILLING = {
    fillingType: "sandwich",
    material: "sandwich-pur",
    thicknessMm: 40,
    uValue: 0.6,
    edgeBanding: "",
    color: "RAL9010",
    manufacturer: "",
    ventilation: null,
    setbackMm: null,
    composition: { relief: "plain", horizontalDivisions: 0, verticalDivisions: 0, ornament: "none" },
  };

  let collapsed = $state(false);

  let selectedCell = $derived(
    $currentKozijn && $selectedCellIndex !== null
      ? $currentKozijn.cells[$selectedCellIndex]
      : null
  );
  let layoutTree = $derived(ensureIds($currentKozijn?.layout ?? null));
  let selectedLeaf = $derived(layoutTree && $selectedLayoutLeafId ? findNode(layoutTree, $selectedLayoutLeafId) : null);
  let layoutFilling = $derived(selectedLeaf?.kind === "leaf" && selectedLeaf.vulling?.type === "paneel");
  let selectedFilling = $derived(layoutFilling ? selectedLeaf.vulling.filling : selectedCell?.panelFilling);

  // A door leaf holds glass, or a panel of its own design (#14).
  // A panel leaf of the free layout goes first; the door choice is for a grid cell.
  let isDoor = $derived(!layoutFilling && selectedCell?.panelType === "door");
  let doorHasPanel = $derived(isDoor && !!selectedCell?.panelFilling);

  // Vakvulling applies to a panel leaf of the free layout, to closed-panel and
  // ventilation cells, and to a door.
  let isFillable = $derived(
    layoutFilling ||
      (!!selectedCell &&
        (selectedCell.panelType === "panel" ||
          selectedCell.panelType === "ventilation" ||
          isDoor))
  );

  const DOOR_TYPES = ["door_panel", "solid", "sandwich"];
  const DOOR_FILLING = {
    fillingType: "door_panel",
    material: "multiplex",
    thicknessMm: 24,
    uValue: 1.8,
  };

  async function setDoorLeaf(kind) {
    if ($selectedCellIndex === null) return;
    if (kind === "glass") {
      await updateCellPanelFilling($selectedCellIndex, null);
    } else if (!doorHasPanel) {
      await updateCellPanelFilling($selectedCellIndex, { ...DEFAULT_FILLING, ...DOOR_FILLING });
    }
  }

  // Current filling merged with defaults so the inputs always have a value.
  let pf = $derived({ ...DEFAULT_FILLING, ...(selectedFilling || {}) });

  async function update(patch) {
    if ($selectedCellIndex === null && !layoutFilling) return;
    const next = { ...pf, ...patch };
    if (next.fillingType === "ventilation") {
      next.ventilation = next.ventilation || { mounting: "kalf", capacityDm3s: 10 };
    } else {
      next.ventilation = null;
    }
    if (layoutFilling && $selectedLayoutLeafId) {
      setKozijnLayout(patchVulling(layoutTree, $selectedLayoutLeafId, { filling: next }));
    } else if ($selectedCellIndex !== null) {
      await updateCellPanelFilling($selectedCellIndex, next);
    }
  }

  function updateVent(patch) {
    const vent = {
      mounting: "kalf",
      capacityDm3s: 10,
      ...(pf.ventilation || {}),
      ...patch,
    };
    update({ ventilation: vent });
  }
</script>

{#if visible && isFillable}
  <div class="filling-panel">
    <button class="collapse-header" onclick={() => (collapsed = !collapsed)}>
      <span class="collapse-icon" class:open={!collapsed}>&#9656;</span>
      <h3>{isDoor ? $_('filling.doorTitle') : $_('filling.title')}</h3>
    </button>

    {#if !collapsed && isDoor}
      <div class="section">
        <div class="field">
          <label>{$_('filling.doorLeaf')}</label>
          <select value={doorHasPanel ? "panel" : "glass"} onchange={(e) => setDoorLeaf(e.target.value)}>
            <option value="glass">{$_('filling.glass')}</option>
            <option value="panel">{$_('filling.closedDoor')}</option>
          </select>
        </div>
      </div>
    {/if}

    {#if !collapsed && (!isDoor || doorHasPanel)}
      <div class="section">
        <div class="field">
          <label>{$_('filling.kindLabel')}</label>
          <select value={pf.fillingType} onchange={(e) => update({ fillingType: e.target.value })}>
            {#each FILLING_TYPES.filter((t) => !isDoor || DOOR_TYPES.includes(t.value)) as t}
              <option value={t.value}>{$_('filling.kind.' + t.value)}</option>
            {/each}
          </select>
        </div>

        <div class="field">
          <label>{$_('filling.material')}</label>
          <input value={pf.material} onchange={(e) => update({ material: e.target.value })} />
        </div>

        <div class="field-row">
          <div class="field">
            <label>{$_('filling.thickness')}</label>
            <input
              type="number"
              min="4"
              value={pf.thicknessMm}
              onchange={(e) => update({ thicknessMm: parseFloat(e.target.value) })}
            />
          </div>
          <div class="field">
            <label>U (W/m²K)</label>
            <input
              type="number"
              step="0.01"
              min="0"
              value={pf.uValue}
              onchange={(e) => update({ uValue: parseFloat(e.target.value) })}
            />
          </div>
          <div class="field">
            <label title={$_('filling.setbackTitle')}>{$_('filling.setback')}</label>
            <input
              type="number"
              step="1"
              placeholder="auto"
              value={pf.setbackMm ?? ""}
              onchange={(e) => update({ setbackMm: e.target.value === "" ? null : parseFloat(e.target.value) })}
            />
          </div>
        </div>

        <div class="field">
          <label>{$_('filling.composition')}</label>
          <select value={pf.composition?.relief || "plain"}
            onchange={(e) => update({ composition: { ...pf.composition, relief: e.target.value } })}>
            <option value="plain">{$_('filling.relief.plain')}</option>
            <option value="recessed">{$_('filling.relief.recessed')}</option>
            <option value="raised">{$_('filling.relief.raised')}</option>
            <option value="beaded">{$_('filling.relief.beaded')}</option>
          </select>
        </div>
        <div class="field-row">
          <div class="field">
            <label>{$_('filling.divisionsH')}</label>
            <input type="number" min="0" max="4" step="1" value={pf.composition?.horizontalDivisions ?? 0}
              onchange={(e) => update({ composition: { ...pf.composition, horizontalDivisions: Math.max(0, Math.min(4, Number(e.target.value) || 0)) } })} />
          </div>
          <div class="field">
            <label>{$_('filling.divisionsV')}</label>
            <input type="number" min="0" max="4" step="1" value={pf.composition?.verticalDivisions ?? 0}
              onchange={(e) => update({ composition: { ...pf.composition, verticalDivisions: Math.max(0, Math.min(4, Number(e.target.value) || 0)) } })} />
          </div>
        </div>
        <PanelDrawing strokes={pf.composition?.strokes || []} onchange={strokes => update({ composition: { ...pf.composition, strokes } })} />
        <div class="field">
          <label>{$_('filling.ornament')}</label>
          <select value={pf.composition?.ornament || "none"}
            onchange={(e) => update({ composition: { ...pf.composition, ornament: e.target.value } })}>
            <option value="none">{$_('filling.ornament.none')}</option>
            <option value="rosette">{$_('filling.ornament.rosette')}</option>
            <option value="fanlight">{$_('filling.ornament.fanlight')}</option>
            <option value="art_nouveau">{$_('filling.ornament.art_nouveau')}</option>
          </select>
          <p class="hint-text">{$_('filling.compositionHint')}</p>
        </div>

        <div class="field-row">
          <div class="field">
            <label>{$_('filling.color')}</label>
            <input value={pf.color} onchange={(e) => update({ color: e.target.value })} />
          </div>
          <div class="field">
            <label>{$_('filling.edgeBanding')}</label>
            <input value={pf.edgeBanding} onchange={(e) => update({ edgeBanding: e.target.value })} />
          </div>
        </div>

        {#if pf.fillingType === "ventilation"}
          <div class="field-row">
            <div class="field">
              <label>{$_('filling.mounting')}</label>
              <select
                value={pf.ventilation?.mounting || "kalf"}
                onchange={(e) => updateVent({ mounting: e.target.value })}
              >
                {#each MOUNTINGS as m}
                  <option value={m.value}>{$_('filling.mounting.' + m.value)}</option>
                {/each}
              </select>
            </div>
            <div class="field">
              <label>{$_('filling.capacity')}</label>
              <input
                type="number"
                min="0"
                value={pf.ventilation?.capacityDm3s ?? 10}
                onchange={(e) => updateVent({ capacityDm3s: parseFloat(e.target.value) })}
              />
            </div>
          </div>
        {/if}
      </div>
    {/if}
  </div>
{/if}

<style>
  .filling-panel {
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
</style>
