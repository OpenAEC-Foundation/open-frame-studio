<script>
  import { _ } from "svelte-i18n";
  import { updateTrimParts } from "../../stores/kozijn.js";
  import { toast } from "../../stores/toast.js";
  import { TRIM_KINDS, defaultTrimPart, trimPartProblem } from "../../lib/trimParts.js";
  import { TRIM_SHAPES, outlineFromMotif, shapeOf, trimShape } from "../../lib/trimShapes.js";
  import { motifFromDxf, motifFromSvg } from "../../lib/carvingMotifs.js";
  import { elementEntry } from "../../lib/ornamentLibrary.js";
  import { keepEntry } from "../../stores/ornamentLibrary.js";

  // Keeps a part, with the carving on it, as an element of the user's library.
  async function keepInLibrary(index) {
    const entry = elementEntry(kozijn, index, parts[index].name || $_("trim.kind." + parts[index].kind));
    if (entry && (await keepEntry(entry))) toast.success($_("library.kept", { values: { name: entry.name } }));
    else toast.warning($_("library.notKept"));
  }

  let { kozijn } = $props();
  let kind = $state("cap");
  let parts = $derived(kozijn.trimParts || []);

  // The backend refuses a part that cannot be made; say why before asking it.
  async function save(next) {
    const bad = next.map(trimPartProblem).find(Boolean);
    if (bad) {
      toast.warning($_(bad));
      return;
    }
    try {
      await updateTrimParts(next);
    } catch (error) {
      toast.error($_("trim.notSaved", { values: { reason: String(error?.message || error) } }));
    }
  }

  let fileInput = $state();
  let fileFor = 0;
  function chooseShape(index, shape) {
    if (shape !== "own") return patch(index, { outline: trimShape(shape) });
    fileFor = index;
    fileInput.value = "";
    fileInput.click();
  }
  // The largest closed line of a drawing becomes the outline; the part keeps
  // its width and gets the proportions of the drawing.
  async function readFile(event) {
    const file = event.currentTarget.files?.[0];
    if (!file) return;
    if (file.size > 2_000_000) return toast.warning($_("carving.fileTooLarge"));
    try {
      const text = await file.text();
      const found = outlineFromMotif(/\.dxf$/i.test(file.name) ? motifFromDxf(text) : await motifFromSvg(text));
      if (!found) return toast.warning($_("trim.noOutline"));
      await patch(fileFor, { outline: found.outline, heightMm: Math.max(1, Math.round(parts[fileFor].widthMm / found.aspect)) });
    } catch {
      toast.warning($_("trim.noOutline"));
    }
  }

  const add = () => save([...parts, defaultTrimPart(kind, kozijn.frame)]);
  const patch = (index, values) => save(parts.map((part, i) => (i === index ? { ...part, ...values } : part)));
  const remove = (index) => save(parts.filter((_, i) => i !== index));
  const number = (event) => Number(event.currentTarget.value);
</script>

<div class="section">
  <h3>{$_("trim.title")}</h3>
  <div class="field-row">
    <select bind:value={kind} aria-label={$_("trim.kind")}>
      {#each TRIM_KINDS as option}
        <option value={option}>{$_("trim.kind." + option)}</option>
      {/each}
    </select>
    <button class="convert-btn" type="button" onclick={add}>{$_("trim.add")}</button>
  </div>

  <input bind:this={fileInput} type="file" accept=".svg,.dxf,image/svg+xml" hidden onchange={readFile} />

  {#each parts as part, index (part.id ?? index)}
    <div class="trim-row">
      <strong>{index + 1}. {part.name || $_("trim.kind." + part.kind)}</strong>
      <div class="field-row">
        <label class="wide">{$_("trim.name")}
          <input value={part.name || ""} placeholder={$_("trim.kind." + part.kind)}
            onchange={(e) => patch(index, { name: e.currentTarget.value.trim() })} /></label>
        <label class="wide">{$_("trim.material")}
          <input value={part.material} onchange={(e) => patch(index, { material: e.currentTarget.value.trim() })} /></label>
      </div>
      <div class="field-row">
        <label>{$_("trim.width")}
          <input type="number" min="1" value={part.widthMm} onchange={(e) => patch(index, { widthMm: number(e) })} /></label>
        <label>{$_("trim.height")}
          <input type="number" min="1" value={part.heightMm} onchange={(e) => patch(index, { heightMm: number(e) })} /></label>
        <label>{$_("trim.thickness")}
          <input type="number" min="1" value={part.thicknessMm} onchange={(e) => patch(index, { thicknessMm: number(e) })} /></label>
      </div>
      <div class="field-row">
        <label class="wide">{$_("trim.shape")}
          <select value={shapeOf(part.outline)} onchange={(e) => { const to = e.currentTarget.value; e.currentTarget.value = shapeOf(part.outline); chooseShape(index, to); }}>
            {#each TRIM_SHAPES as shape}
              <option value={shape}>{$_("trim.shape." + shape)}</option>
            {/each}
            <option value="own">{$_("trim.shape.own")}</option>
          </select></label>
        {#if shapeOf(part.outline) === "own"}
          <button class="remove-btn" type="button" onclick={() => chooseShape(index, "own")}>{$_("trim.shapeFile")}</button>
        {/if}
      </div>
      <div class="field-row">
        <label>X
          <input type="number" value={part.x} onchange={(e) => patch(index, { x: number(e) })} /></label>
        <label>Y
          <input type="number" value={part.y} onchange={(e) => patch(index, { y: number(e) })} /></label>
        <label>{$_("trim.quantity")}
          <input type="number" min="1" step="1" value={part.quantity ?? 1}
            onchange={(e) => patch(index, { quantity: Math.round(number(e)) })} /></label>
      </div>
      <div class="field-row">
        <button class="remove-btn" type="button" onclick={() => keepInLibrary(index)}>{$_("library.keep")}</button>
        <button class="remove-btn" type="button" onclick={() => remove(index)}>{$_("trim.remove")}</button>
      </div>
    </div>
  {/each}
  <p class="hint-text">{$_("trim.hint")}</p>
</div>

<style>
  .section { padding: var(--sp-3) 0; border-bottom: 1px solid var(--border-color, #333); }
  .field-row { display: flex; gap: 6px; align-items: end; margin-top: 4px; }
  .field-row > select { flex: 1; }
  label { flex: 1; min-width: 0; font-size: 10px; color: var(--text-secondary); }
  select, input {
    min-width: 0; width: 100%; padding: 5px 6px; background: var(--bg-surface-alt);
    border: var(--border-default); border-radius: var(--radius-sm); color: var(--text-primary); font-size: 11px;
  }
  .trim-row { margin-top: 8px; padding: 7px; border: var(--border-default); border-radius: var(--radius-sm); }
h3 { font-size: 11px; text-transform: uppercase; letter-spacing: 0.06em; color: var(--text-muted); margin: 0 0 var(--sp-2) 0; }
  .convert-btn { padding: 6px 9px; border: 1px solid var(--amber); border-radius: var(--radius-sm); background: transparent; color: var(--text-primary); cursor: pointer; font-size: 11px; white-space: nowrap; }
  .remove-btn { margin-top: 5px; border: 0; background: transparent; color: var(--text-muted); cursor: pointer; font-size: 10px; }
  .remove-btn:hover { color: var(--text-primary); }
  .hint-text { margin: 6px 0 0; font-size: 10px; color: var(--text-muted); }
</style>
