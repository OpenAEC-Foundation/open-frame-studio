<script>
  import { _ } from "svelte-i18n";
  import { currentVliesgevel, facadeSelection, facadeWarnings, editFacade, removeLine } from "../../stores/vliesgevel.js";
  import { hostFileRef } from "../../stores/project.js";
  import { FALLBACK_PRESETS } from "../../lib/editFrames.js";
  import { systems, systemOf } from "../../lib/facadeSystems.js";
  import { drawing, opens, positions, sameCell, typed, widen } from "../../lib/facade.js";

  const TYPES = ["glass", "openable_window", "door", "opaque_panel", "spandrel_panel", "ventilation"];
  const AXES = ["mullion", "transom"];

  let vg = $derived($currentVliesgevel);
  let system = $derived(systemOf(vg));
  let line = $derived($facadeSelection.line);
  let cells = $derived($facadeSelection.cells);
  let d = $derived(drawing(vg));
  let picked = $derived(d.cells.filter(({ panel }) => cells.some((c) => sameCell(c, panel))));
  // the value all chosen cells share, or nothing
  const shared = (read) => {
    const all = new Set(picked.map(({ panel }) => read(panel)));
    return all.size === 1 ? [...all][0] : "";
  };
  let kind = $derived(shared((p) => p.panelType));
  let side = $derived(shared((p) => p.openingDirection));
  let glass = $derived(shared((p) => p.glazing?.glassType));
  let glazed = $derived(picked.some(({ panel }) => panel.panelType === "glass" || panel.panelType === "openable_window"));
  let canOpen = $derived(picked.some(({ panel }) => opens(panel.panelType)));
  let locked = $derived(!!$hostFileRef?.readOnly);
  const round = (value) => Math.round(value * 10) / 10;

  /** Apply what was typed; what the core refuses goes back to what it was. */
  async function save(e, was, edit) {
    const field = e.currentTarget;
    if (!(await editFacade(edit(field.value)))) field.value = was;
  }
  const fill = (change) => editFacade({ op: "panels", cells: cells.map((c) => [c.col, c.row]), ...change });
  function setGlass(name) {
    const g = FALLBACK_PRESETS.find((p) => p.type === name);
    if (g) fill({ glazing: { glassType: g.type, thicknessMm: g.thickness, ugValue: g.ug, panes: g.panes, spacerType: g.spacer } });
  }
  const inSystem = (change) => ({ op: "system", id: vg.system.id, mullionDepth: vg.system.mullionDepth, transomDepth: vg.system.transomDepth, ...change });
  const count = (axis) => positions(vg, axis).length + 1;
</script>

{#snippet number(name, value, edit, step = 10)}
  <label>{name}
    <input type="number" {step} min="0" {value} onchange={(e) => save(e, value, (v) => edit(typed(v)))} />
  </label>
{/snippet}

<fieldset class="panel" disabled={locked}>
  <section>
    <h3>{$_("vliesgevel.vliesgevel")}</h3>
    <div class="pair">
      <label>{$_("props.mark")}
        <input value={vg.mark} onchange={(e) => save(e, vg.mark, (mark) => ({ op: "label", name: vg.name, mark }))} />
      </label>
      <label>{$_("props.name")}
        <input value={vg.name} onchange={(e) => save(e, vg.name, (name) => ({ op: "label", name, mark: vg.mark }))} />
      </label>
    </div>
    <div class="pair">
      {@render number($_("props.width"), vg.overallWidth, (size) => ({ op: "resize", axis: "mullion", size }))}
      {@render number($_("props.height"), vg.overallHeight, (size) => ({ op: "resize", axis: "transom", size }))}
    </div>
    <label>{$_("facade.system")}
      <select value={vg.system?.id ?? ""} onchange={(e) => save(e, vg.system?.id ?? "", (id) => ({ op: "system", id: id || null }))}>
        <option value="">{$_("facade.systemNone")}</option>
        {#each systems as s}<option value={s.id}>{s.name}</option>{/each}
        {#if vg.system && !system}<option value={vg.system.id}>{vg.system.id}</option>{/if}
      </select>
    </label>
    {#if system}
      <div class="pair">
        {@render number($_("facade.depthMullion"), vg.system.mullionDepth, (mullionDepth) => inSystem({ mullionDepth }), "any")}
        {@render number($_("facade.depthTransom"), vg.system.transomDepth, (transomDepth) => inSystem({ transomDepth }), "any")}
      </div>
      <p class="hint" title={system.dataNotes.join("\n")}>
        {#if system.mullionDepth}{$_("facade.depthRange", { values: { a: system.mullionDepth[0], b: system.mullionDepth[1], c: system.transomDepth[0], d: system.transomDepth[1] } })}
        {:else}{$_("facade.depthFree")}{/if}
        {#if system.glassThickness}{$_("facade.glassRange", { values: { a: system.glassThickness[0], b: system.glassThickness[1] } })}{/if}
      </p>
    {:else}
      <div class="pair">
        {@render number($_("facade.faceMullion"), vg.mullionWidth, (width) => ({ op: "face", axis: "mullion", width }), 1)}
        {@render number($_("facade.faceTransom"), vg.transomWidth, (width) => ({ op: "face", axis: "transom", width }), 1)}
      </div>
    {/if}
  </section>

  <section>
    <h3>{$_("facade.division")}</h3>
    {#each AXES as axis}
      <div class="pair end">
        {@render number($_("facade.count." + axis), count(axis), (n) => ({ op: "divide", axis, count: Math.max(0, Math.round(n) || 0) }), 1)}
        <button onclick={() => editFacade({ op: "divide", axis, count: count(axis) })} disabled={count(axis) < 2} title={$_("facade.equalHint")}>{$_("facade.equal")}</button>
      </div>
    {/each}
  </section>

  {#if line}
    {@const at = positions(vg, line.axis)[line.index]}
    <section>
      <h3>{$_("facade." + line.axis)} {line.index + 1}</h3>
      <div class="pair end">
        {@render number($_("facade.from." + line.axis), round(at), (to) => ({ op: "move", ...line, to }))}
        <button onclick={removeLine}>{$_("editor.vgRemove")}</button>
      </div>
    </section>
  {:else if picked.length}
    <section>
      <h3>{picked.length === 1 ? $_("facade.cell") : $_("facade.cells", { values: { count: picked.length } })}</h3>
      {#if picked.length === 1}
        <p class="size">{$_("facade.daylight")}: {round(picked[0].width)} × {round(picked[0].height)} mm</p>
      {/if}
      <div class="pair">
        <button onclick={() => facadeSelection.set({ line: null, cells: widen(vg, cells, "row") })}>{$_("facade.wholeRow")}</button>
        <button onclick={() => facadeSelection.set({ line: null, cells: widen(vg, cells, "col") })}>{$_("facade.wholeColumn")}</button>
      </div>
      <div class="types">
        {#each TYPES as type}
          <button class:active={kind === type} aria-pressed={kind === type} onclick={() => fill({ panelType: type })}>{$_("facade.type." + type)}</button>
        {/each}
      </div>
      {#if canOpen}
        <label>{$_("facade.hinges")}
          <select value={side} onchange={(e) => fill({ openingDirection: e.currentTarget.value })}>
            {#if !["left", "right"].includes(side)}<option value={side}>—</option>{/if}
            <option value="left">{$_("props.left")}</option>
            <option value="right">{$_("props.right")}</option>
          </select>
        </label>
      {/if}
      {#if glazed}
        <label>{$_("facade.glass")}
          <select value={glass} onchange={(e) => setGlass(e.currentTarget.value)}>
            {#if !FALLBACK_PRESETS.some((p) => p.type === glass)}<option value={glass}>{glass || "—"}</option>{/if}
            {#each FALLBACK_PRESETS as p}<option value={p.type}>{p.type} · {p.thickness} mm · Ug {p.ug}</option>{/each}
          </select>
        </label>
      {/if}
    </section>
  {:else}
    <section><p class="hint">{$_("facade.hint")}</p></section>
  {/if}

  {#if $facadeWarnings.length}
    <section class="warnings">
      <h3>{$_("facade.warnings")}</h3>
      <ul>{#each $facadeWarnings as text}<li>{text}</li>{/each}</ul>
    </section>
  {/if}
</fieldset>

<style>
  .panel { box-sizing: border-box; width: 100%; height: 100%; min-width: 0; margin: 0; padding: 0; border: 0; overflow-y: auto; background: var(--bg-surface); }
  section { display: grid; gap: 8px; padding: 10px 12px; border-bottom: 1px solid var(--border-color); }
  h3 { margin: 0; font-size: 11px; font-weight: 600; letter-spacing: 0.05em; text-transform: uppercase; color: var(--text-muted); }
  label { display: grid; gap: 2px; min-width: 0; font-size: 11px; font-weight: 500; color: var(--text-secondary); }
  input, select { box-sizing: border-box; width: 100%; min-width: 0; height: 28px; padding: 4px 6px; border: 1px solid var(--border-color); border-radius: 2px; background: var(--bg-surface-alt); color: var(--text-primary); font: 12px var(--font-body); }
  input:focus, select:focus { outline: none; border-color: var(--amber); }
  button { min-height: 28px; padding: 4px 8px; border: 1px solid var(--border-color); border-radius: 4px; background: var(--bg-surface-alt); color: var(--text-primary); font-size: 12px; }
  button:hover:not(:disabled) { border-color: var(--amber); }
  button:disabled { opacity: 0.5; }
  .pair, .types { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .end { align-items: end; }
  .types .active { border-color: var(--amber); box-shadow: inset 0 0 0 1px var(--amber); font-weight: 600; }
  .size, .hint { margin: 0; font-size: 12px; line-height: 1.45; color: var(--text-secondary); }
  ul { margin: 0; padding-left: 16px; font-size: 12px; line-height: 1.45; color: var(--text-secondary); }
</style>
