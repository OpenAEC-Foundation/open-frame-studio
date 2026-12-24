<script>
  import { _ } from "svelte-i18n";
  import VliesgevelCanvas from "./VliesgevelCanvas.svelte";
  import { currentVliesgevel, facadeSelection, addLine, removeLine, editFacade } from "../../stores/vliesgevel.js";
  import { hostFileRef } from "../../stores/project.js";
  import { zoom, editorPan } from "../../stores/ui.js";

  let container = $state(null);
  let panning = $state(null);
  let preview = $state(null); // { axis, at } where Alt+click puts a line
  let locked = $derived(!!$hostFileRef?.readOnly);

  // Fit when another vliesgevel is shown or its size changes, not on every edit.
  let fitted = "";
  $effect(() => {
    const vg = $currentVliesgevel;
    const key = vg ? [vg.id, vg.overallWidth, vg.overallHeight].join() : "";
    if (container && key && key !== fitted) requestAnimationFrame(fit);
    fitted = key;
  });

  // room for the measures at the left and below, and for the buttons above
  const ROOM = { left: 100, right: 40, top: 60, bottom: 90 };
  function fit() {
    const vg = $currentVliesgevel, box = container?.getBoundingClientRect();
    if (!vg || !box?.width || !box.height) return;
    const [w, h] = [box.width - ROOM.left - ROOM.right, box.height - ROOM.top - ROOM.bottom];
    const z = Math.max(0.01, Math.min(w / vg.overallWidth, h / vg.overallHeight, 1));
    zoom.set(z);
    editorPan.set({
      x: ROOM.left + (w - vg.overallWidth * z) / 2,
      y: ROOM.top + (h - vg.overallHeight * z) / 2,
    });
  }

  function handleWheel(e) {
    e.preventDefault();
    const box = container.getBoundingClientRect();
    const [x, y] = [e.clientX - box.left, e.clientY - box.top];
    const next = Math.max(0.01, Math.min(2, $zoom * (e.deltaY > 0 ? 0.9 : 1 / 0.9)));
    const scale = next / $zoom;
    editorPan.update((p) => ({ x: x - (x - p.x) * scale, y: y - (y - p.y) * scale }));
    zoom.set(next);
  }

  /** The line that Alt+click (stijl) or Alt+Shift+click (regel) would add. */
  function lineAt(e) {
    const vg = $currentVliesgevel;
    if (!vg || !e.altKey || locked) return null;
    const box = container.getBoundingClientRect();
    const x = (e.clientX - box.left - $editorPan.x) / $zoom;
    const y = vg.overallHeight - (e.clientY - box.top - $editorPan.y) / $zoom;
    if (x <= 0 || x >= vg.overallWidth || y <= 0 || y >= vg.overallHeight) return null;
    return e.shiftKey ? { axis: "transom", at: Math.round(y / 10) * 10 } : { axis: "mullion", at: Math.round(x / 10) * 10 };
  }

  function handleDown(e) {
    if (e.button !== 1) return;
    e.preventDefault();
    panning = { x: e.clientX - $editorPan.x, y: e.clientY - $editorPan.y };
  }

  function handleMove(e) {
    if (panning) editorPan.set({ x: e.clientX - panning.x, y: e.clientY - panning.y });
    preview = lineAt(e);
  }

  function handleClick(e) {
    const line = lineAt(e);
    preview = null;
    if (line) editFacade({ op: "add", ...line });
    // beside the vliesgevel: nothing chosen
    else if (e.target === e.currentTarget) facadeSelection.set({ cells: [], line: null });
  }

  function handleKey(e) {
    if (e.key === "Alt") return;
    if (e.target.closest?.("input, select, textarea, dialog, [contenteditable]") || locked) return;
    if ((e.key === "Delete" || e.key === "Backspace") && $facadeSelection.line) {
      e.preventDefault();
      removeLine();
    }
  }
</script>

<svelte:window onkeydown={handleKey} onkeyup={(e) => { if (e.key === "Alt") preview = null; }} />

<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div
  class="editor"
  bind:this={container}
  onwheel={handleWheel}
  onmousedown={handleDown}
  onmousemove={handleMove}
  onmouseup={() => (panning = null)}
  onmouseleave={() => { panning = null; preview = null; }}
  role="application"
  aria-label={$_("vliesgevel.vliesgevel")}
  tabindex="0"
>
  {#if $currentVliesgevel}
    <div class="tools">
      <button onclick={() => addLine("mullion")} disabled={locked} title={$_("editor.vgAddMullionHint")}>{$_("editor.vgAddMullion")}</button>
      <button onclick={() => addLine("transom")} disabled={locked} title={$_("editor.vgAddTransomHint")}>{$_("editor.vgAddTransom")}</button>
      <button onclick={removeLine} disabled={locked || !$facadeSelection.line} title={$_("editor.vgRemoveHint")}>{$_("editor.vgRemove")}</button>
      <button onclick={fit}>{$_("editor.vgFit")}</button>
    </div>
    <span class="side">{$_("editor.vgOutside")}</span>
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <svg xmlns="http://www.w3.org/2000/svg" onclick={handleClick}>
      <g transform="translate({$editorPan.x}, {$editorPan.y}) scale({$zoom})">
        <VliesgevelCanvas vg={$currentVliesgevel} zoom={$zoom} {locked} {preview} />
      </g>
    </svg>
  {/if}
</div>

<style>
  .editor {
    flex: 1 1 0;
    min-width: 0;
    position: relative;
    overflow: hidden;
    cursor: default;
    outline: none;
    background: var(--editor-bg);
    background-image: radial-gradient(var(--editor-grid) 1px, transparent 1px);
    background-size: 20px 20px;
  }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; }
  .tools { position: absolute; top: 12px; left: 12px; z-index: 5; display: flex; flex-wrap: wrap; gap: 8px; }
  .tools button {
    padding: 4px 12px;
    background: var(--bg-surface);
    color: var(--text-primary);
    border: 1px solid var(--border-color);
    border-radius: var(--radius-sm, 4px);
    font-size: 12px;
    font-weight: 600;
  }
  .tools button:hover:not(:disabled) { border-color: var(--amber); }
  .tools button:disabled { opacity: 0.45; }
  .side { position: absolute; z-index: 1; left: 10px; bottom: 8px; pointer-events: none; color: var(--text-secondary); font-size: 11px; }
</style>
