<script>
  import { onMount } from "svelte";
  import { get } from "svelte/store";
  import { _ } from "svelte-i18n";
  import { invoke } from "../../lib/tauri.js";
  import { isDirty } from "../../stores/project.js";
  import { toast } from "../../stores/toast.js";
  import { APP_VERSION } from "../../lib/version.js";

  let update = $state.raw(null);
  let progress = $state("");
  let ready = $state(false);
  let disposed = false;

  async function checkNow(manual) {
    if (progress || update) return;
    progress = "Controleren…";
    try {
      const { check } = await import("@tauri-apps/plugin-updater");
      const next = await check({ timeout: 15000 });
      if (disposed) { await next?.close(); return; }
      update = next;
      if (!next && manual) {
        const other = (await invoke("list_installations").catch(() => [])).find((i) => !i.current && i.version !== APP_VERSION);
        if (other) toast.warning(get(_)("installs.other", { values: { version: other.version, folder: other.folder, current: APP_VERSION } }));
        else toast.success("Open Frame Studio " + APP_VERSION + " is actueel.");
      }
    } catch (e) {
      if (manual) toast.error("Updatecontrole mislukt. " + String(e));
    } finally { progress = ""; }
  }

  async function activate() {
    if (progress) return;
    if (!update) { await checkNow(true); return; }
    if ($isDirty) { toast.warning("Sla je project op voordat je de update installeert."); return; }
    progress = "Update";
    try {
      const { ask } = await import("@tauri-apps/plugin-dialog");
      if (!await ask("Versie " + APP_VERSION + " bijwerken naar " + update.version +
        "? De toepassing sluit tijdens de installatie. Sla eerst je werk op.", {
          title: "Open Frame Studio bijwerken", okLabel: "Bijwerken", cancelLabel: "Later"
        })) return;
      if (!ready) {
        let total = 0, bytes = 0;
        progress = "Downloaden…";
        await update.download(event => {
          if (event.event === "Started") total = event.data.contentLength ?? 0;
          if (event.event === "Progress") {
            bytes += event.data.chunkLength;
            if (total) progress = "Download " + Math.min(100, Math.round(100 * bytes / total)) + "%";
          }
          if (event.event === "Finished") progress = "Handtekening controleren…";
        });
        ready = true;
      }
      if (disposed || $isDirty) {
        if (!disposed) toast.warning("Sla je wijzigingen op en klik opnieuw op Bijwerken.");
        return;
      }
      progress = "Installeren…";
      await update.install();
    } catch (e) {
      toast.error("Bijwerken mislukt. " + String(e));
      await update?.close().catch(() => {});
      update = null;
      ready = false;
    } finally { progress = ""; }
  }

  onMount(() => {
    const timer = setTimeout(() => checkNow(false), 3500);
    return () => { disposed = true; clearTimeout(timer); update?.close().catch(() => {}); };
  });
</script>

<button type="button" class:available={!!update} disabled={!!progress} onclick={activate}
  title={"Controleer op updates · geïnstalleerd " + APP_VERSION} aria-live="polite">
  {progress || (update ? "Bijwerken naar " + update.version : "Updates")}
</button>
<style>
  button { border: 0; border-radius: 4px; background: transparent; color: inherit;
    padding: 4px 8px; cursor: pointer; font: inherit; white-space: nowrap; }
  button:hover { background: #80808030; }
  button.available { color: white; background: #086c57; }
  button:disabled { cursor: progress; }
</style>
