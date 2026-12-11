<script>
  import { _ } from "svelte-i18n";
  let { strokes = [], onchange, aspect = 1, title = "" } = $props();
  let heading = $derived(title || $_('panelDrawing.title'));
  let active = $state(null);
  function point(event) {
    const bounds = event.currentTarget.getBoundingClientRect();
    const clamp = v => Math.round(Math.max(0, Math.min(1, v)) * 1000) / 1000;
    return [clamp((event.clientX - bounds.left) / bounds.width), clamp((event.clientY - bounds.top) / bounds.height)];
  }
  function begin(event) {
    if (event.button !== 0 || !event.isPrimary) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    active = [point(event)];
  }
  function finish(event) {
    if (!active || !event.isPrimary) return;
    if (active.length > 1) onchange([...strokes, active]);
    active = null;
  }
</script>
<details>
  <summary>{heading}</summary>
  <svg viewBox="0 0 1 1" preserveAspectRatio="none" style:aspect-ratio={aspect} role="img" aria-label={heading}
    onpointerdown={begin} onpointermove={e => { if (active && e.isPrimary) active.push(point(e)); }}
    onpointerup={finish} onpointercancel={() => active = null}>
    {#each [...strokes, ...(active ? [active] : [])] as line}
      <polyline points={line.map(p=>p.join(",")).join(" ")} fill="none" stroke="currentColor" stroke-width="2" vector-effect="non-scaling-stroke" />
    {/each}
  </svg>
  <button type="button" disabled={!strokes.length} onclick={() => onchange(strokes.slice(0,-1))}>{$_('panelDrawing.undo')}</button>
</details>
<style>
  svg { display:block; width:100%; max-height:260px; background:var(--bg-surface-alt); border:var(--border-default); cursor:crosshair; touch-action:none; }
  details { margin:8px 0; } summary,button {cursor:pointer} button { margin-top:5px; }
</style>
