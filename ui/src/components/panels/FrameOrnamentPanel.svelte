<script>
  import PanelDrawing from "./PanelDrawing.svelte";
  import { updateFrameOrnaments } from "../../stores/kozijn.js";

  let { kozijn } = $props();
  let kind = $state("iris");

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
  <h3>Sierornamenten</h3>
  <div class="field-row">
    <select bind:value={kind} aria-label="Ornamentsoort">
      <option value="iris">Iris in glas in lood</option>
      <option value="scrollwork">Witte krulroeden met onderraster</option>
      <option value="drawn">Eigen lijnornament</option>
      <option value="foliate">Bladrank</option>
      <option value="rosette">Rozet</option>
      <option value="quatrefoil">Vierpas</option>
    </select>
    <button class="convert-btn" type="button" onclick={add}>Toevoegen</button>
  </div>
  {#each (kozijn.ornaments || []) as ornament, index}
    <div class="ornament-row">
      <strong>{index + 1}. {({ scrollwork: "Krulroeden", drawn: "Eigen lijnornament", iris: "Iris in glas in lood", foliate: "Bladrank", rosette: "Rozet", quatrefoil: "Vierpas" })[ornament.kind] || ornament.kind}</strong>
      <div class="field-row">
        <label>X <input type="number" min="0" max={kozijn.frame.outerWidth} value={ornament.x}
          onchange={(e) => patch(index, { x: Number(e.target.value) })} /></label>
        <label>Y <input type="number" min="0" max={kozijn.frame.outerHeight} value={ornament.y}
          onchange={(e) => patch(index, { y: Number(e.target.value) })} /></label>
        <label>Maat <input type="number" min="20" max={Math.max(kozijn.frame.outerWidth, kozijn.frame.outerHeight)} value={ornament.size}
          onchange={(e) => patch(index, { size: Math.max(20, Number(e.target.value) || 20) })} /></label>
        <label>Hoek ° <input type="number" value={ornament.rotation || 0} onchange={(e) => patch(index, { rotation: Number(e.target.value) })} /></label>
      </div>
      {#if ornament.kind === "drawn"}
        <PanelDrawing title="Eigen ornament tekenen" strokes={ornament.strokes || []} onchange={strokes => patch(index, { strokes })} />
      {/if}
      <button class="remove-btn" type="button" onclick={() => remove(index)}>Verwijderen</button>
    </div>
  {/each}
  <p class="hint-text">Plaats en schaal zijn in millimeters. Ornamenten verschijnen in 2D en 3D.</p>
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
