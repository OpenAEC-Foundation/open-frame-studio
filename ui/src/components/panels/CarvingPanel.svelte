<script>
  import { _ } from "svelte-i18n";
  import { updateCarvings } from "../../stores/kozijn.js";
  import { exportCarvingDxf } from "../../lib/export.js";
  import { toast } from "../../stores/toast.js";
  import { BUILTIN_MOTIFS, builtinMotif, motifFromSvg, motifFromDxf } from "../../lib/carvingMotifs.js";
  import { motifEntry } from "../../lib/ornamentLibrary.js";
  import { ornamentLibrary, keepEntry } from "../../stores/ornamentLibrary.js";

  // The user's own motifs, to pick beside the built-in ones.
  let ownMotifs = $derived($ornamentLibrary.filter((entry) => entry.kind === "motif"));

  async function keepMotif(index) {
    const entry = motifEntry(carvings[index], carvings[index].name || $_("carving.unnamed"));
    if (entry && (await keepEntry(entry))) toast.success($_("library.kept", { values: { name: entry.name } }));
    else toast.warning($_("library.notKept"));
  }

  let { kozijn } = $props();
  let carvings = $derived(kozijn.carvings || []);
  let trimParts = $derived(kozijn.trimParts || []);

  // The bent members of the frame can be carved where the frame has them.
  const BENT_SHAPES = ["arched", "round", "arched_trapezoid"];
  let FRAME_TARGETS = $derived([
    "frame_top", "frame_bottom", "frame_left", "frame_right",
    ...(BENT_SHAPES.includes(kozijn.frame?.shape?.shapeType) || carvings.some((c) => c.on === "frame_arc") ? ["frame_arc"] : []),
  ]);
  // A target as one value for a select: a member of the frame, or `trim:2`.
  const targetValue = (carving) => (carving.on === "trim" ? `trim:${carving.index}` : carving.on);
  const targetOf = (value) =>
    value.startsWith("trim:") ? { on: "trim", index: Number(value.slice(5)) } : { on: value, index: undefined };

  let target = $state("frame_top");
  let motifId = $state("leafScroll");
  let fileInput = $state();
  // the carving that waits for a drawing from a file; `null` adds a new one
  let fileFor = null;

  async function save(next) {
    try {
      await updateCarvings(next);
    } catch (error) {
      toast.warning($_("carving.notSaved", { values: { reason: String(error?.message || error) } }));
    }
  }

  const fresh = (motif, name) => ({
    ...targetOf(target), technique: "relief", depthMm: 4, toolMm: 3, name,
    paths: motif.paths, aspect: motif.aspect, repeat: 0, marginMm: 8,
  });

  function add() {
    if (motifId.startsWith("own:")) {
      const own = ownMotifs.find((entry) => entry.id === motifId.slice(4));
      if (own) save([...carvings, fresh(own, own.name)]);
      return;
    }
    const motif = builtinMotif(motifId);
    if (motif) save([...carvings, fresh(motif, $_("carving.motif." + motif.id))]);
  }

  const patch = (index, values) => save(carvings.map((item, i) => (i === index ? { ...item, ...values } : item)));
  const remove = (index) => save(carvings.filter((_, i) => i !== index));
  const number = (event) => Number(event.currentTarget.value);

  function chooseFile(index) {
    fileFor = index;
    fileInput.value = "";
    fileInput.click();
  }

  async function readFile(event) {
    const file = event.currentTarget.files?.[0];
    if (!file) return;
    if (file.size > 2_000_000) {
      toast.warning($_("carving.fileTooLarge"));
      return;
    }
    try {
      const text = await file.text();
      const motif = /\.dxf$/i.test(file.name) ? motifFromDxf(text) : await motifFromSvg(text);
      const name = file.name.replace(/\.(svg|dxf)$/i, "").slice(0, 60);
      if (fileFor === null) await save([...carvings, fresh(motif, name)]);
      else await patch(fileFor, { paths: motif.paths, aspect: motif.aspect, name });
    } catch {
      toast.warning($_("carving.noLines"));
    }
  }
</script>

<div class="section">
  <h3>{$_("carving.title")}</h3>
  <div class="field-row">
    <label class="wide">{$_("carving.on")}
      <select bind:value={target}>
        {#each FRAME_TARGETS as option}
          <option value={option}>{$_("carving.on." + option)}</option>
        {/each}
        {#each trimParts as part, index}
          <option value={"trim:" + index}>{index + 1}. {part.name || $_("trim.kind." + part.kind)}</option>
        {/each}
      </select>
    </label>
    <label class="wide">{$_("carving.motif")}
      <select bind:value={motifId}>
        <optgroup label={$_("library.builtinMotifs")}>
          {#each BUILTIN_MOTIFS as motif}
            <option value={motif.id}>{$_("carving.motif." + motif.id)}</option>
          {/each}
        </optgroup>
        {#if ownMotifs.length}
          <optgroup label={$_("library.ownMotifs")}>
            {#each ownMotifs as own (own.id)}
              <option value={"own:" + own.id}>{own.name}</option>
            {/each}
          </optgroup>
        {/if}
      </select>
    </label>
  </div>
  <div class="field-row">
    <button class="convert-btn" type="button" onclick={add}>{$_("carving.add")}</button>
    <button class="convert-btn" type="button" onclick={() => chooseFile(null)}>{$_("carving.fromFile")}</button>
  </div>
  <input bind:this={fileInput} type="file" accept=".svg,.dxf,image/svg+xml" hidden onchange={readFile} />

  {#each carvings as carving, index (carving.id ?? index)}
    <div class="carving-row">
      <strong>{index + 1}. {carving.name || $_("carving.unnamed")}</strong>
      <div class="field-row">
        <label class="wide">{$_("carving.on")}
          <select value={targetValue(carving)} onchange={(e) => patch(index, targetOf(e.currentTarget.value))}>
            {#each FRAME_TARGETS as option}
              <option value={option}>{$_("carving.on." + option)}</option>
            {/each}
            {#each trimParts as part, partIndex}
              <option value={"trim:" + partIndex}>{partIndex + 1}. {part.name || $_("trim.kind." + part.kind)}</option>
            {/each}
          </select>
        </label>
        <label class="wide">{$_("carving.technique")}
          <select value={carving.technique || "relief"} onchange={(e) => patch(index, { technique: e.currentTarget.value })}>
            <option value="relief">{$_("carving.technique.relief")}</option>
            <option value="cut_out">{$_("carving.technique.cut_out")}</option>
          </select>
        </label>
      </div>
      <div class="field-row">
        <label>{$_("carving.depth")}
          <input type="number" min="0.5" max="60" step="0.5" value={carving.depthMm ?? 4} onchange={(e) => patch(index, { depthMm: number(e) })} /></label>
        <label>{$_("carving.tool")}
          <input type="number" min="0.5" max="60" step="0.5" value={carving.toolMm ?? 3} onchange={(e) => patch(index, { toolMm: number(e) })} /></label>
      </div>
      <div class="field-row">
        <label>{$_("carving.repeat")}
          <input type="number" min="0" max="200" step="1" value={carving.repeat ?? 0}
            onchange={(e) => patch(index, { repeat: Math.max(0, Math.round(number(e))) })} /></label>
        <label>{$_("carving.margin")}
          <input type="number" min="0" max="200" step="1" value={carving.marginMm ?? 8} onchange={(e) => patch(index, { marginMm: number(e) })} /></label>
      </div>
      <div class="field-row">
        <button class="remove-btn" type="button" onclick={() => chooseFile(index)}>{$_("carving.replaceFromFile")}</button>
        <button class="remove-btn" type="button" onclick={() => keepMotif(index)}>{$_("library.keepMotif")}</button>
        <button class="remove-btn" type="button" onclick={() => remove(index)}>{$_("carving.remove")}</button>
      </div>
    </div>
  {/each}
  {#if carvings.length}
    <button class="convert-btn dxf" type="button" onclick={exportCarvingDxf} title={$_("carving.dxfHint")}>{$_("carving.dxf")}</button>
  {/if}
  <p class="hint-text">{$_("carving.hint")}</p>
</div>

<style>
  .section { padding: var(--sp-3) 0; border-bottom: 1px solid var(--border-color, #333); }
  .field-row { display: flex; gap: 6px; align-items: end; margin-top: 4px; }
  label { flex: 1; min-width: 0; font-size: 10px; color: var(--text-secondary); }
  select, input[type="number"] {
    min-width: 0; width: 100%; padding: 5px 6px; background: var(--bg-surface-alt);
    border: var(--border-default); border-radius: var(--radius-sm); color: var(--text-primary); font-size: 11px;
  }
  .carving-row { margin-top: 8px; padding: 7px; border: var(--border-default); border-radius: var(--radius-sm); }
h3 { font-size: 11px; text-transform: uppercase; letter-spacing: 0.06em; color: var(--text-muted); margin: 0 0 var(--sp-2) 0; }
  .convert-btn { padding: 6px 9px; border: 1px solid var(--amber); border-radius: var(--radius-sm); background: transparent; color: var(--text-primary); cursor: pointer; font-size: 11px; white-space: nowrap; }
  .dxf { margin-top: 8px; }
  .remove-btn { margin-top: 5px; border: 0; background: transparent; color: var(--text-muted); cursor: pointer; font-size: 10px; }
  .remove-btn:hover { color: var(--text-primary); }
  .hint-text { margin: 6px 0 0; font-size: 10px; color: var(--text-muted); }
</style>
