<script>
  import { _ } from "svelte-i18n";
  import { isTauri } from "../../lib/tauri.js";
  import { getSetting, saveSetting } from "../../lib/settings.js";
  import { libraryPath, libraryState, mergeLibraryFile, setLibraryPath, syncCompanyLibrary } from "../../stores/companyLibrary.js";

  let path = libraryPath();
  let readOnly = getSetting("library_read_only") === true;
  const NAME = "OFS-bedrijfsbibliotheek.json";
  const filters = [{ name: "JSON", extensions: ["json"] }];

  async function use(next) {
    if (!next) return;
    await setLibraryPath(next);
    path = next;
    await syncCompanyLibrary();
  }
  async function openExisting() {
    const { open } = await import("@tauri-apps/plugin-dialog");
    await use(await open({ filters, multiple: false }));
  }
  async function makeNew() {
    const { save } = await import("@tauri-apps/plugin-dialog");
    await use(await save({ filters, defaultPath: NAME }));
  }
  async function stop() {
    await setLibraryPath("");
    path = "";
  }
  async function toggleReadOnly(event) {
    readOnly = event.currentTarget.checked;
    await saveSetting("library_read_only", readOnly);
  }
  function download(text) {
    const link = document.createElement("a");
    link.href = URL.createObjectURL(new Blob([text], { type: "application/json" }));
    link.download = NAME;
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 1000);
  }
  async function mergeFile(event) {
    const file = event.currentTarget.files[0];
    event.currentTarget.value = "";
    if (!file) return;
    try {
      const text = await mergeLibraryFile(await file.text());
      if (text) download(text);
    } catch (error) {
      libraryState.update((s) => ({ ...s, error: String(error?.message ?? error) }));
    }
  }
  async function exportFile() {
    const text = await mergeLibraryFile(null);
    if (text) download(text);
  }
</script>

<div class="library">
  <p>{$_("library.what")}</p>
  {#if isTauri}
    {#if path}
      <p class="path" title={path}>{path}</p>
      <label class="check"><input type="checkbox" checked={readOnly} onchange={toggleReadOnly} /><span>{$_("library.readOnly")}</span></label>
      <div class="buttons">
        <button class="main" disabled={$libraryState.busy} onclick={() => syncCompanyLibrary()}>{$libraryState.busy ? $_("library.busy") : $_("library.sync")}</button>
        <button onclick={stop}>{$_("library.stop")}</button>
      </div>
    {:else}
      <div class="buttons">
        <button onclick={openExisting}>{$_("library.open")}</button>
        <button onclick={makeNew}>{$_("library.new")}</button>
      </div>
      <p class="hint">{$_("library.folder")}</p>
    {/if}
  {:else}
    <div class="buttons">
      <label class="file">{$_("library.merge")}<input type="file" accept=".json" onchange={mergeFile} /></label>
      <button onclick={exportFile}>{$_("library.export")}</button>
    </div>
  {/if}
  {#if $libraryState.error}<p class="error" role="alert">{$libraryState.error}</p>
  {:else if $libraryState.time && (!$libraryState.conflicts.length || $libraryState.taken || $libraryState.given)}<p role="status">{$_("library.result", { values: { taken: $libraryState.taken, given: $libraryState.given } })}</p>{/if}
  {#each $libraryState.conflicts as c (c.kind + "/" + c.id)}
    <div class="conflict">
      <b>{$_("library.kind." + c.kind)}{c.kind === "prices" ? "" : " · " + (c.kind === "ornaments" ? "" : c.id)}</b>
      <span>{$_(!c.here ? "library.removedHere" : !c.there ? "library.removedThere" : "library.both")}</span>
      <div class="buttons">
        <button onclick={() => syncCompanyLibrary({ [c.kind + "/" + c.id]: "company" })} disabled={!isTauri}>{$_("library.takeCompany")}</button>
        <button onclick={() => syncCompanyLibrary({ [c.kind + "/" + c.id]: "own" })} disabled={!isTauri || readOnly}>{$_(c.here ? "library.takeOwn" : "library.removeAll")}</button>
      </div>
    </div>
  {/each}
</div>

<style>
  .library { display: grid; gap: 10px; font-size: 12px; color: var(--text-secondary); }
  .library p { margin: 0; line-height: 1.4; }
  .path { font-family: var(--font-mono, monospace); font-size: 11px; color: var(--text-primary); overflow-wrap: anywhere; }
  .buttons { display: flex; flex-wrap: wrap; gap: 8px; }
  button, .file { padding: 6px 12px; border: 1px solid var(--border-color); border-radius: 6px; background: var(--bg-app); color: var(--text-primary); font-size: 12px; }
  button:disabled { opacity: 0.5; }
  .main { background: var(--oa-accent); color: var(--oa-text-on-accent); border-color: transparent; font-weight: 600; }
  .check { display: flex; align-items: center; gap: 8px; }
  .file input { position: absolute; opacity: 0; width: 1px; height: 1px; }
  .file:focus-within { outline: 2px solid var(--oa-accent); }
  .hint { font-size: 11px; color: var(--text-muted); }
  .error { color: var(--text-primary); border-left: 3px solid #dc2626; padding-left: 8px; }
  .conflict { display: grid; gap: 6px; border-left: 3px solid var(--amber); padding-left: 8px; color: var(--text-primary); }
</style>
