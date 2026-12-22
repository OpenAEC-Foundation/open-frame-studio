<script>
  import {snapshotLayer, libraryContent} from "../../lib/projectLayer.js";
  import { _ } from "svelte-i18n";
  import { updateCarvings, updateTrimParts } from "../../stores/kozijn.js";
  import { toast } from "../../stores/toast.js";
  import { ornamentLibrary, dropEntry, keepEntries } from "../../stores/ornamentLibrary.js";
  import { builtinElements, parseLibrary, placeElement, serializeLibrary } from "../../lib/ornamentLibrary.js";

  let { kozijn } = $props();
  let collapsed = $state(true);
  let fileInput = $state();

  let starters = $derived(builtinElements(kozijn.frame));
  let ownElements = $derived($ornamentLibrary.filter((entry) => entry.kind === "element"));
  let ownMotifs = $derived($ornamentLibrary.filter((entry) => entry.kind === "motif"));

  const label = (entry) => (entry.builtin ? $_("library.builtin." + entry.id.replace("builtin-", "")) : entry.name);
  const size = (part) => `${Math.round(part.widthMm)} × ${Math.round(part.heightMm)} × ${Math.round(part.thicknessMm)} mm`;

  // The part first, then the carving on it: the carving names the part by its place.
  async function place(entry) {
    // a starter names its motif by its id: give it the name the user reads
    const named = entry.builtin && entry.carving
      ? { ...entry, carving: { ...entry.carving, name: $_("carving.motif." + entry.carving.name) } }
      : entry;
    const placed = placeElement(kozijn, named);
    if (!placed) return;
    try {
      await updateTrimParts(placed.trimParts);
      if (placed.carvings.length !== (kozijn.carvings || []).length) await updateCarvings(placed.carvings);
    } catch (error) {
      toast.warning($_("library.notPlaced", { values: { reason: String(error?.message || error) } }));
    }
  }

  function download() {
    const url = URL.createObjectURL(new Blob([snapshotLayer(serializeLibrary($ornamentLibrary), "ornaments")], { type: "application/json" }));
    const link = Object.assign(document.createElement("a"), { href: url, download: "sierelementen.ifcx" });
    link.click();
    URL.revokeObjectURL(url);
  }

  async function readFile(event) {
    const file = event.currentTarget.files?.[0];
    event.currentTarget.value = "";
    if (!file) return;
    if (file.size > 5_000_000) {
      toast.warning($_("library.fileTooLarge"));
      return;
    }
    try {
      const taken = await keepEntries(parseLibrary(libraryContent(await file.text())));
      toast.success($_("library.read", { values: { count: taken } }));
    } catch {
      toast.warning($_("library.notALibrary"));
    }
  }
</script>

<div class="section">
  <button class="collapse-header" onclick={() => (collapsed = !collapsed)}>
    <span class="collapse-icon" class:open={!collapsed}>&#9656;</span>
    <h3>{$_("library.title")}</h3>
  </button>

  {#if !collapsed}
    <p class="group">{$_("library.starters")}</p>
    {#each starters as entry (entry.id)}
      <div class="entry">
        <span class="name">{label(entry)}<small>{size(entry.part)}</small></span>
        <button class="convert-btn" type="button" onclick={() => place(entry)}>{$_("library.place")}</button>
      </div>
    {/each}

    <p class="group">{$_("library.own")}</p>
    {#each ownElements as entry (entry.id)}
      <div class="entry">
        <span class="name">{entry.name}<small>{$_("trim.kind." + entry.part.kind)} · {size(entry.part)}{entry.carving ? " · " + $_("carving.title").toLowerCase() : ""}</small></span>
        <button class="convert-btn" type="button" onclick={() => place(entry)}>{$_("library.place")}</button>
        <button class="remove-btn" type="button" title={$_("library.remove")} aria-label={$_("library.remove")} onclick={() => dropEntry(entry.id)}>✕</button>
      </div>
    {/each}
    {#each ownMotifs as entry (entry.id)}
      <div class="entry">
        <span class="name">{entry.name}<small>{$_("library.motif")}</small></span>
        <button class="remove-btn" type="button" title={$_("library.remove")} aria-label={$_("library.remove")} onclick={() => dropEntry(entry.id)}>✕</button>
      </div>
    {/each}
    {#if !$ornamentLibrary.length}
      <p class="hint-text">{$_("library.empty")}</p>
    {/if}

    <div class="entry">
      <button class="remove-btn" type="button" disabled={!$ornamentLibrary.length} onclick={download}>{$_("library.save")}</button>
      <button class="remove-btn" type="button" onclick={() => fileInput.click()}>{$_("library.open")}</button>
      <input bind:this={fileInput} type="file" accept=".ifcx,.json,application/json" hidden onchange={readFile} />
    </div>
    <p class="hint-text">{$_("library.hint")}</p>
  {/if}
</div>

<style>
  .section { padding: var(--sp-3) 0; border-bottom: 1px solid var(--border-color, #333); }
  .collapse-header { display: flex; align-items: center; gap: 8px; width: 100%; padding: 0; background: transparent; border: 0; color: inherit; cursor: pointer; text-align: left; }
  .collapse-header h3 { margin: 0; font-size: 11px; text-transform: uppercase; letter-spacing: 0.06em; color: var(--text-muted); }
  .collapse-icon { display: inline-block; transition: transform 0.15s; font-size: 10px; color: var(--text-muted); }
  .collapse-icon.open { transform: rotate(90deg); }
  .group { margin: 10px 0 2px; font-size: 10px; color: var(--text-secondary); text-transform: uppercase; letter-spacing: 0.05em; }
  .entry { display: flex; align-items: center; gap: 6px; margin-top: 4px; }
  .name { flex: 1; min-width: 0; font-size: 11px; color: var(--text-primary); }
  .name small { display: block; font-size: 10px; color: var(--text-muted); }
  .remove-btn:disabled { opacity: 0.4; cursor: default; }
  .convert-btn { padding: 6px 9px; border: 1px solid var(--amber); border-radius: var(--radius-sm); background: transparent; color: var(--text-primary); cursor: pointer; font-size: 11px; white-space: nowrap; }
  .remove-btn { border: 0; background: transparent; color: var(--text-muted); cursor: pointer; font-size: 10px; }
  .remove-btn:hover { color: var(--text-primary); }
  .hint-text { margin: 6px 0 0; font-size: 10px; color: var(--text-muted); }
</style>
