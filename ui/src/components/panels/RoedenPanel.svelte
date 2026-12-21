<script>
  import { _ } from "svelte-i18n";
  import { currentKozijn, currentGeometry, selectedCellIndex, selectedLayoutLeafId, setKozijnLayout, updateCellRoeden } from "../../stores/kozijn.js";
  import { ensureIds, findNode, patchVulling, layoutToRects } from "../../lib/layout.js";
  import { toast } from "../../stores/toast.js";
  import PanelDrawing from "./PanelDrawing.svelte";

  let { visible = true } = $props();

  const PATTERNS = ["grid", "fan", "free"];
  const KINDS = ["applied", "in_cavity", "dividing"];
  const DEFAULTS = { pattern: "grid", kind: "applied", widthMm: 22, vertical: 1, horizontal: 1, rays: 3, rings: 1, lines: [] };

  let collapsed = $state(false);
  // In the free layout the bars belong to the selected vak of the tree; in
  // the grid to the selected cell.
  let tree = $derived($currentKozijn?.layout ? ensureIds($currentKozijn.layout) : null);
  let leaf = $derived(tree && $selectedLayoutLeafId ? findNode(tree, $selectedLayoutLeafId) : null);
  let vulling = $derived(leaf?.kind === "leaf" ? leaf.vulling : null);
  let selectedCell = $derived(
    !tree && $currentKozijn && $selectedCellIndex !== null ? $currentKozijn.cells[$selectedCellIndex] : null
  );
  // Bars lie on glass: not on a closed panel, a grille or a door with a panel.
  let isGlazed = $derived(
    tree
      ? !!vulling && ["glas", "raam", "deur"].includes(vulling.type)
      : !!selectedCell &&
          selectedCell.panelType !== "panel" &&
          selectedCell.panelType !== "ventilation" &&
          !(selectedCell.panelType === "door" && selectedCell.panelFilling)
  );
  let roeden = $derived((tree ? vulling?.roeden : selectedCell?.roeden) || null);
  let shown = $derived({ ...DEFAULTS, ...(roeden || {}) });
  // The vak's place among the vakken of the tree is its cell index in the geometry.
  let leafIndex = $derived(
    tree && leaf && $currentGeometry?.innerRect
      ? layoutToRects(tree, $currentGeometry.innerRect, $currentGeometry.layoutDividerWidth ?? $currentKozijn.frame.frameWidth)
          .leaves.findIndex((l) => l.node.id === leaf.id)
      : -1
  );
  let cellRect = $derived(
    $currentGeometry?.cellRects?.find((c) => c.cellIndex === (tree ? leafIndex : $selectedCellIndex))
  );
  let bars = $derived(cellRect?.roeden || []);
  let metres = $derived(bars.reduce((sum, bar) => sum + bar.lengthMm, 0) / 1000);
  let aspect = $derived(cellRect?.fit?.day ? cellRect.fit.day.width / cellRect.fit.day.height : 1);

  async function save(next) {
    if (tree) {
      // the tree is saved whole; a vak without bars carries no key
      if (leaf) await setKozijnLayout(patchVulling(tree, leaf.id, { roeden: next ?? undefined }));
      return;
    }
    if ($selectedCellIndex === null) return;
    try {
      await updateCellRoeden($selectedCellIndex, next);
    } catch (error) {
      toast.warning($_("roeden.notSaved", { values: { reason: String(error?.message || error) } }));
    }
  }

  const update = (patch) => save({ ...shown, ...patch });
  const count = (event) => Math.max(0, Math.min(12, Math.round(Number(event.currentTarget.value) || 0)));
</script>

{#if visible && isGlazed}
  <div class="roeden-panel">
    <button class="collapse-header" onclick={() => (collapsed = !collapsed)}>
      <span class="collapse-icon" class:open={!collapsed}>&#9656;</span>
      <h3>{$_("roeden.title")}</h3>
    </button>

    {#if !collapsed}
      <div class="section">
        <label class="check">
          <input type="checkbox" checked={!!roeden} onchange={(e) => save(e.currentTarget.checked ? { ...DEFAULTS } : null)} />
          {$_("roeden.enable")}
        </label>

        {#if roeden}
          <div class="field">
            <label>{$_("roeden.pattern")}</label>
            <select value={shown.pattern} onchange={(e) => update({ pattern: e.currentTarget.value })}>
              {#each PATTERNS as pattern}
                <option value={pattern}>{$_("roeden.pattern." + pattern)}</option>
              {/each}
            </select>
          </div>

          {#if shown.pattern === "grid"}
            <div class="field-row">
              <div class="field">
                <label>{$_("roeden.vertical")}</label>
                <input type="number" min="0" max="12" step="1" value={shown.vertical} onchange={(e) => update({ vertical: count(e) })} />
              </div>
              <div class="field">
                <label>{$_("roeden.horizontal")}</label>
                <input type="number" min="0" max="12" step="1" value={shown.horizontal} onchange={(e) => update({ horizontal: count(e) })} />
              </div>
            </div>
          {:else if shown.pattern === "fan"}
            <div class="field-row">
              <div class="field">
                <label>{$_("roeden.rays")}</label>
                <input type="number" min="0" max="12" step="1" value={shown.rays} onchange={(e) => update({ rays: count(e) })} />
              </div>
              <div class="field">
                <label>{$_("roeden.rings")}</label>
                <input type="number" min="0" max="12" step="1" value={shown.rings} onchange={(e) => update({ rings: count(e) })} />
              </div>
            </div>
            <p class="hint-text">{$_("roeden.fanHint")}</p>
          {:else}
            <PanelDrawing title={$_("roeden.draw")} {aspect} strokes={shown.lines || []} onchange={(lines) => update({ lines })} />
          {/if}

          <div class="field-row">
            <div class="field">
              <label>{$_("roeden.kind")}</label>
              <select value={shown.kind} onchange={(e) => update({ kind: e.currentTarget.value })}>
                {#each KINDS as kind}
                  <option value={kind}>{$_("roeden.kind." + kind)}</option>
                {/each}
              </select>
            </div>
            <div class="field">
              <label>{$_("roeden.width")}</label>
              <input type="number" min="4" max="120" step="1" value={shown.widthMm}
                onchange={(e) => update({ widthMm: Number(e.currentTarget.value) })} />
            </div>
          </div>
          <p class="hint-text">{$_("roeden.total", { values: { count: bars.length, metres: metres.toFixed(2) } })}</p>
        {/if}
      </div>
    {/if}
  </div>
{/if}

<style>
  .roeden-panel { border-top: var(--border-default); }
  .collapse-header {
    display: flex; align-items: center; gap: 8px; width: 100%; padding: var(--sp-2) var(--sp-3);
    background: transparent; border: 0; color: inherit; cursor: pointer; text-align: left;
  }
  .collapse-header h3 { margin: 0; font-size: 11px; text-transform: uppercase; letter-spacing: 0.06em; color: var(--text-muted); }
  .collapse-icon { display: inline-block; transition: transform 0.15s; font-size: 10px; color: var(--text-muted); }
  .collapse-icon.open { transform: rotate(90deg); }
  .section { padding: 0 var(--sp-3) var(--sp-3); }
  .field { flex: 1; min-width: 0; margin-top: 6px; }
  .field-row { display: flex; gap: 6px; }
  label { display: block; font-size: 10px; color: var(--text-secondary); margin-bottom: 2px; }
  .check { display: flex; align-items: center; gap: 6px; font-size: 11px; color: var(--text-primary); }
  select, input[type="number"] {
    width: 100%; min-width: 0; padding: 5px 6px; background: var(--bg-surface-alt);
    border: var(--border-default); border-radius: var(--radius-sm); color: var(--text-primary); font-size: 11px;
  }
  .hint-text { margin: 6px 0 0; font-size: 10px; color: var(--text-muted); }
</style>
