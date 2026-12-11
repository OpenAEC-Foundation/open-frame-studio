<script>
  import { _ } from "svelte-i18n";
  import PanelDrawing from "./PanelDrawing.svelte";
  import { updateFrameOrnaments } from "../../stores/kozijn.js";

  let { kozijn } = $props();
  let kind = $state("iris");
  const KINDS = ["iris", "scrollwork", "drawn", "foliate", "rosette", "quatrefoil"];

  async function add() {
    const frame = kozijn.frame;
    const clearance = frame.frameWidth;
    const irisWidth = Math.max(20, Math.min(frame.outerWidth - 2 * clearance, frame.outerHeight * .95));
    const sizes = { scrollwork: Math.min(frame.outerWidth, frame.outerHeight) * .99, iris: irisWidth, drawn: Math.min(frame.outerWidth, frame.outerHeight) / 3 };
    const centres = { scrollwork: frame.outerHeight - clearance - .34 * sizes.scrollwork, iris: frame.outerHeight * .34, drawn: frame.outerHeight / 2 };
    const ornaments = [...(kozijn.ornaments || []), {
      kind,
      x: kozijn.frame.outerWidth / 2,
      y: centres[kind] ?? clearance / 2,
      size: sizes[kind] ?? Math.min(60, Math.max(20, clearance * .8)),
      rotation: 0,
    }];
    await updateFrameOrnaments(ornaments);
  }

  function patch(index, values) {
    updateFrameOrnaments((kozijn.ornaments || []).map((item, i) => i === index ? { ...item, ...values } : item));
  }

  function remove(index) {
    updateFrameOrnaments((kozijn.ornaments || []).filter((_, i) => i !== index));
  }
</script>

<div class="section">
  <h3>{$_('ornament.title')}</h3>
  <div class="field-row">
    <select bind:value={kind} aria-label={$_('ornament.kind')}>
      <option value="iris">{$_('ornament.iris')}</option>
      <option value="scrollwork">{$_('ornament.scrollworkLong')}</option>
      <option value="drawn">{$_('ornament.drawn')}</option>
      <option value="foliate">{$_('ornament.foliate')}</option>
      <option value="rosette">{$_('ornament.rosette')}</option>
      <option value="quatrefoil">{$_('ornament.quatrefoil')}</option>
    </select>
    <button class="convert-btn" type="button" onclick={add}>{$_('ornament.add')}</button>
  </div>
  {#each (kozijn.ornaments || []) as ornament, index}
    <div class="ornament-row">
      <strong>{index + 1}. {KINDS.includes(ornament.kind) ? $_('ornament.' + ornament.kind) : ornament.kind}</strong>
      <div class="field-row">
        <label>X <input type="number" min="0" max={kozijn.frame.outerWidth} value={ornament.x}
          onchange={(e) => patch(index, { x: Number(e.target.value) })} /></label>
        <label>Y <input type="number" min="0" max={kozijn.frame.outerHeight} value={ornament.y}
          onchange={(e) => patch(index, { y: Number(e.target.value) })} /></label>
        <label>{$_('ornament.size')} <input type="number" min="20" max={Math.max(kozijn.frame.outerWidth, kozijn.frame.outerHeight)} value={ornament.size}
          onchange={(e) => patch(index, { size: Math.max(20, Number(e.target.value) || 20) })} /></label>
        <label>{$_('ornament.angle')} <input type="number" value={ornament.rotation || 0} onchange={(e) => patch(index, { rotation: Number(e.target.value) })} /></label>
      </div>
      {#if ornament.kind === "drawn"}
        <PanelDrawing title={$_('ornament.drawOwn')} strokes={ornament.strokes || []} onchange={strokes => patch(index, { strokes })} />
      {/if}
      <button class="remove-btn" type="button" onclick={() => remove(index)}>{$_('ornament.remove')}</button>
    </div>
  {/each}
  <p class="hint-text">{$_('ornament.hint')}</p>
</div>

<style>
  .field-row { display: flex; gap: 6px; align-items: end; }
  select, input {
    min-width: 0; width: 100%; padding: 5px 6px; background: var(--bg-surface-alt);
    border: var(--border-default); border-radius: var(--radius-sm); color: var(--text-primary); font-size: 11px;
  }
  .field-row > select { flex: 1; }
  .ornament-row { margin-top: 8px; padding: 7px; border: var(--border-default); border-radius: var(--radius-sm); }
  .section { padding: var(--sp-3) 0; border-bottom: 1px solid var(--border-color, #333); }
  .section h3 { font-size: 11px; text-transform: uppercase; letter-spacing: 0.06em; color: var(--text-muted); margin: 0 0 var(--sp-2) 0; }
  .convert-btn { padding: 6px 9px; border: 1px solid var(--amber); border-radius: var(--radius-sm); background: transparent; color: var(--text-primary); cursor: pointer; font-size: 11px; }
  .ornament-row strong { display: block; margin-bottom: 5px; font-size: 11px; }
  .ornament-row label { display: block; flex: 1; font-size: 9px; color: var(--text-muted); }
  .remove-btn { margin-top: 5px; border: 0; background: transparent; color: var(--text-muted); cursor: pointer; font-size: 10px; }
  .remove-btn:hover { color: var(--text-primary); }
</style>
