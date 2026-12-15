<script>
  import { _ } from "svelte-i18n";
  import { profileEditor, editorBounds, editorProfile } from "../../stores/profileEditor.js";
  import {
    DAG_TEMPLATES, MEMBER_PRESETS, MUUR_TEMPLATES, TEMPLATES, asFree, defaultFigure, figurePoints,
  } from "../../lib/sponningFiguur.js";

  const SIDES = [["dag", DAG_TEMPLATES, ["binnen", "buiten"]], ["muur", MUUR_TEMPLATES, ["voor", "achter"]]];
  let figures = $derived($editorProfile?.figures || null);
  let depth = $derived(Math.round($editorBounds.height * 10) / 10);

  const set = (next) => profileEditor.setFigures({ corner: 3, ...figures, ...next });
  const start = (preset) => set(JSON.parse(JSON.stringify(MEMBER_PRESETS[preset])));
  const figureOf = (side) => figures?.[side] || defaultFigure(side);

  function pickTemplate(side, template) {
    set({ [side]: template === "vrij" ? asFree(side, figureOf(side), depth) : defaultFigure(side, template) });
  }
  function setParam(side, key, value) {
    const figure = figureOf(side);
    set({ [side]: { ...figure, params: { ...figure.params, [key]: value } } });
  }
  // free points: the line as it stands, with one row changed, added or taken away
  const rows = (side) => figurePoints(side, figureOf(side), depth);
  const setRows = (side, points) => set({ [side]: { template: "vrij", points } });
  const patchRow = (side, index, key, value) =>
    setRows(side, rows(side).map((point, i) => (i === index ? { ...point, [key]: value } : point)));
  function addRow(side, index) {
    const points = rows(side);
    const a = points[index], b = points[index + 1] || a;
    setRows(side, [...points.slice(0, index + 1), { y: (a.y + b.y) / 2, d: a.d, r: 0 }, ...points.slice(index + 1)]);
  }
  const number = (event) => Number(event.currentTarget.value);
</script>

<div class="section">
  <div class="section-header">{$_("figure.title")}</div>
  <div class="presets">
    {#each Object.keys(MEMBER_PRESETS) as preset}
      <button type="button" class="chip" onclick={() => start(preset)}>{$_("figure.member." + preset)}</button>
    {/each}
  </div>

  {#if !figures}
    <span class="meta">{$_("figure.none")}</span>
  {:else}
    {#each SIDES as [side, templates, faces]}
      {@const figure = figureOf(side)}
      {@const known = TEMPLATES[side][figure.template]}
      <label class="field">
        <span class="label">{$_("figure.side." + side)}</span>
        <select value={known ? figure.template : "vrij"} onchange={(e) => pickTemplate(side, e.currentTarget.value)}>
          {#each templates as template}
            <option value={template}>{$_(`figure.${side}.${template}`)}</option>
          {/each}
        </select>
      </label>

      {#if known}
        <div class="grid">
          {#each Object.entries(known.params) as [key, usual]}
            <label class="field">
              <span class="label">{$_("figure.param." + key)}</span>
              {#if typeof usual === "number"}
                <input type="number" min="0" step="0.5" value={figure.params?.[key] ?? usual}
                  onchange={(e) => setParam(side, key, number(e))} />
              {:else}
                <select value={figure.params?.[key] ?? usual} onchange={(e) => setParam(side, key, e.currentTarget.value)}>
                  {#each faces as face}<option value={face}>{$_("figure.face." + face)}</option>{/each}
                </select>
              {/if}
            </label>
          {/each}
        </div>
        {#if Object.keys(known.params).length}
          <button type="button" class="link" onclick={() => pickTemplate(side, "vrij")}>{$_("figure.byHand")}</button>
        {/if}
      {:else}
        <table class="steps">
          <thead><tr><th>{$_("figure.col.y")}</th><th>{$_("figure.col.d")}</th><th>{$_("figure.col.r")}</th><th></th></tr></thead>
          <tbody>
            {#each rows(side) as point, index}
              <tr>
                <td><input type="number" min="0" max={depth} step="0.5" value={point.y} onchange={(e) => patchRow(side, index, "y", number(e))} /></td>
                <td><input type="number" min="0" step="0.5" value={point.d} onchange={(e) => patchRow(side, index, "d", number(e))} /></td>
                <td><input type="number" min="0" step="0.5" value={point.r} onchange={(e) => patchRow(side, index, "r", number(e))} /></td>
                <td class="row-buttons">
                  <button type="button" title={$_("figure.addRow")} onclick={() => addRow(side, index)}>+</button>
                  <button type="button" title={$_("figure.removeRow")} onclick={() => setRows(side, rows(side).filter((_, i) => i !== index))}>&times;</button>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    {/each}

    <label class="field">
      <span class="label">{$_("figure.corner")}</span>
      <input type="number" min="0" max="10" step="0.5" value={figures.corner ?? 3} onchange={(e) => set({ corner: number(e) })} />
    </label>
    <span class="meta">{$_("figure.hint")}</span>
  {/if}
</div>

<style>
  .section { padding: 8px 0; border-bottom: 1px solid var(--border-color, #333); }
  .section-header { font-size: 11px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-muted); margin-bottom: 6px; }
  .presets { display: flex; gap: 4px; flex-wrap: wrap; margin-bottom: 6px; }
  .chip { padding: 4px 8px; border: 1px solid var(--amber); border-radius: var(--radius-sm); background: transparent; color: var(--text-primary); cursor: pointer; font-size: 11px; }
  .field { display: flex; flex-direction: column; gap: 2px; margin-top: 4px; min-width: 0; }
  .label { font-size: 10px; color: var(--text-secondary); }
  .grid { display: grid; grid-template-columns: 1fr 1fr; gap: 0 6px; }
  select, input {
    min-width: 0; width: 100%; padding: 4px 6px; background: var(--bg-surface-alt);
    border: var(--border-default); border-radius: var(--radius-sm); color: var(--text-primary); font-size: 11px;
  }
  .meta { display: block; margin-top: 6px; font-size: 10px; color: var(--text-muted); }
  .link { margin-top: 4px; padding: 0; border: 0; background: transparent; color: var(--amber); cursor: pointer; font-size: 10px; text-align: left; }
  .steps { width: 100%; margin-top: 4px; border-collapse: collapse; }
  .steps th { font-size: 10px; font-weight: 400; color: var(--text-secondary); text-align: left; padding: 0 2px 2px 0; }
  .steps td { padding: 1px 2px 1px 0; }
  .row-buttons { white-space: nowrap; width: 1%; }
  .row-buttons button { padding: 2px 5px; border: 0; background: transparent; color: var(--text-muted); cursor: pointer; font-size: 12px; }
  .row-buttons button:hover { color: var(--text-primary); }
</style>
