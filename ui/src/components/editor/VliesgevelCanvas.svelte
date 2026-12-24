<script>
  import { _ } from "svelte-i18n";
  import { facadeSelection, editFacade } from "../../stores/vliesgevel.js";
  import { choose, dragged, drawing, limits, openingPath, opens, positions, sameCell, total, typed } from "../../lib/facade.js";

  let { vg, zoom, locked = false, preview = null } = $props();

  let moved = $state(null); // the line being dragged: { axis, index, to }
  let editing = $state(null); // the measure being typed: its key
  let d = $derived(drawing(vg, moved));
  let px = $derived(1 / zoom); // one pixel on the screen, in mm
  let H = $derived(vg.overallHeight);
  let axes = $derived([
    { axis: "mullion", list: d.columns },
    { axis: "transom", list: d.rows },
  ]);

  const FILL = {
    glass: "rgba(120, 190, 240, 0.32)",
    openable_window: "rgba(120, 190, 240, 0.5)",
    door: "rgba(200, 160, 110, 0.4)",
    opaque_panel: "rgba(150, 150, 150, 0.45)",
    spandrel_panel: "rgba(100, 100, 100, 0.55)",
    ventilation: "rgba(120, 200, 130, 0.35)",
  };

  const chosenLine = (axis, index) => $facadeSelection.line?.axis === axis && $facadeSelection.line.index === index;
  const chosenCell = (panel) => $facadeSelection.cells.some((c) => sameCell(c, panel));
  const mm = (value) => String(Math.round(value * 10) / 10).replace(".", ",");

  function pick(e, { col, row }) {
    if (e.altKey) return; // that adds a line
    facadeSelection.set({
      line: null,
      cells: choose($facadeSelection.cells, { col, row }, { toggle: e.ctrlKey || e.metaKey, block: e.shiftKey }),
    });
  }

  function grab(e, axis, index) {
    if (e.button !== 0 || e.altKey) return;
    e.preventDefault();
    facadeSelection.set({ cells: [], line: { axis, index } });
    if (locked) return;
    const from = positions(vg, axis)[index], reach = limits(vg, axis, index);
    const [x, y] = [e.clientX, e.clientY];
    const follow = (ev) => {
      const way = (axis === "mullion" ? ev.clientX - x : y - ev.clientY) / zoom;
      // a click with a trembling hand is not a move
      if (!moved && Math.abs(way * zoom) < 3) return;
      moved = { axis, index, to: dragged(from + way, reach, ev.shiftKey ? 1 : 10) };
    };
    const stop = () => {
      window.removeEventListener("pointermove", follow);
      window.removeEventListener("pointerup", drop);
      window.removeEventListener("pointercancel", cancel);
      window.removeEventListener("keydown", escape, true);
    };
    const drop = async () => {
      stop();
      if (!moved) return;
      // letting go also counts as a click, on whatever lies below
      const swallow = (ev) => ev.stopPropagation();
      window.addEventListener("click", swallow, { capture: true, once: true });
      setTimeout(() => window.removeEventListener("click", swallow, true));
      await editFacade({ op: "move", ...moved });
      moved = null;
    };
    const cancel = () => { stop(); moved = null; };
    const escape = (ev) => { if (ev.key === "Escape") { ev.stopPropagation(); cancel(); } };
    window.addEventListener("pointermove", follow);
    window.addEventListener("pointerup", drop);
    window.addEventListener("pointercancel", cancel);
    window.addEventListener("keydown", escape, true);
  }

  async function type(e, edit) {
    if (e.key === "Escape") editing = null;
    if (e.key !== "Enter") return;
    e.preventDefault();
    const size = typed(e.currentTarget.value);
    editing = null;
    if (Number.isFinite(size)) await editFacade({ ...edit, size });
  }

  function start(e, key) {
    e.stopPropagation();
    if (!locked) editing = key;
  }
  const ready = (node) => { node.focus(); node.select(); };

  const label = (type) => $_("facade.type." + type);
</script>

{#snippet measure(axis, key, from, to, lane, edit)}
  {@const flat = axis === "mullion"}
  {@const at = (flat ? H + lane * px : -lane * px)}
  {@const [a, b] = flat ? [from, to] : [H - to, H - from]}
  {@const text = mm(to - from)}
  {@const wide = Math.max(34, text.length * 7 + 10)}
  <g class="measure" transform={flat ? `translate(0 ${at})` : `translate(${at} 0) rotate(90)`} >
    <!-- turned a quarter, x runs down the screen -->
    <path d="M{a} 0H{b}M{a} {-4 * px}V{4 * px}M{b} {-4 * px}V{4 * px}" stroke-width={px} fill="none" />
    <g transform="translate({(a + b) / 2} 0) scale({px}){flat ? '' : ' rotate(180)'}">
      {#if editing === key}
        <foreignObject x="-40" y="-13" width="80" height="26">
          <input use:ready value={text} inputmode="decimal" aria-label={$_("editor.dimEditable")}
            onkeydown={(e) => type(e, edit)} onblur={() => (editing = null)} onclick={(e) => e.stopPropagation()} />
        </foreignObject>
      {:else if (b - a) * zoom > 22}
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <g class="number" class:locked onclick={(e) => start(e, key)}>
          <title>{$_("editor.dimEditable")}</title>
          <rect x={-wide / 2} y="-9" width={wide} height="18" rx="2" />
          <text text-anchor="middle" dominant-baseline="central">{text}</text>
        </g>
      {/if}
    </g>
  </g>
{/snippet}

{#snippet bar(axis, b)}
  <rect class="bar" class:chosen={chosenLine(axis, b.index)} x={b.x} y={b.y} width={b.width} height={b.height} stroke-width={px} />
{/snippet}

{#each d.cells as { panel, ...r } (panel.col + "," + panel.row)}
  {@const [w, h] = [r.width * zoom, r.height * zoom]}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <g class="cell" class:chosen={chosenCell(panel)} data-cell="{panel.col},{panel.row}" onclick={(e) => pick(e, panel)}>
    <rect {...r} fill={FILL[panel.panelType]} />
    {#if opens(panel.panelType)}
      <path d={openingPath(r, panel.openingDirection)} class="opening" stroke-width={px} />
    {/if}
    {#if w > 74 && h > 34}
      <g class="note" transform="translate({r.x + r.width / 2} {r.y + r.height / 2}) scale({px})">
        {#if panel.panelType !== "glass"}<text y="-8">{label(panel.panelType)}</text>{/if}
        <text y={panel.panelType === "glass" ? 0 : 8}>{mm(r.width)} × {mm(r.height)}</text>
      </g>
    {/if}
    {#if chosenCell(panel)}
      <rect x={r.x + px} y={r.y + px} width={Math.max(0, r.width - 2 * px)} height={Math.max(0, r.height - 2 * px)} class="outline" stroke-width={2 * px} />
    {/if}
  </g>
{/each}

{#each d.transoms as b}{@render bar("transom", b)}{/each}
{#each d.mullions as b}{@render bar("mullion", b)}{/each}

<!-- easy to grab: at least 12 pixels wide -->
{#each d.ys as y, index}
  {@const h = Math.max(vg.transomWidth, 12 * px)}
  <rect class="grip rows" data-line="transom-{index}" x="0" y={H - y - h / 2} width={vg.overallWidth} height={h} role="slider" tabindex="-1"
    aria-label={$_("facade.transom")} aria-valuenow={y} onpointerdown={(e) => grab(e, "transom", index)} />
{/each}
{#each d.xs as x, index}
  {@const w = Math.max(vg.mullionWidth, 12 * px)}
  <rect class="grip" data-line="mullion-{index}" x={x - w / 2} y="0" width={w} height={H} role="slider" tabindex="-1"
    aria-label={$_("facade.mullion")} aria-valuenow={x} onpointerdown={(e) => grab(e, "mullion", index)} />
{/each}

{#if preview}
  {@const flat = preview.axis === "transom"}
  <path class="preview" d={flat ? `M0 ${H - preview.at}H${vg.overallWidth}` : `M${preview.at} 0V${H}`} stroke-width={2 * px} stroke-dasharray="{6 * px} {4 * px}" />
  <text class="preview-size" font-size={11 * px} text-anchor={flat ? "start" : "middle"}
    x={flat ? vg.overallWidth + 6 * px : preview.at} y={flat ? H - preview.at : -6 * px}>{mm(preview.at)}</text>
{/if}

{#each axes as { axis, list }}
  {#if list.length > 1}
    {#each list as [from, to], index}
      {@render measure(axis, axis + index, from, to, 26, { op: "bay", axis, index })}
    {/each}
  {/if}
  {@render measure(axis, axis, 0, total(vg, axis), list.length > 1 ? 56 : 26, { op: "resize", axis })}
{/each}

<style>
  .bar { fill: #7d858f; stroke: #4b5563; pointer-events: none; }
  .bar.chosen { fill: var(--amber); }
  .grip { fill: transparent; cursor: ew-resize; outline: none; touch-action: none; }
  .grip.rows { cursor: ns-resize; }
  .grip:hover { fill: var(--amber); fill-opacity: 0.35; }
  .cell:hover > rect:first-child { filter: brightness(1.15); }
  .outline { fill: var(--amber); fill-opacity: 0.12; stroke: var(--amber); pointer-events: none; }
  .opening { fill: none; stroke: var(--editor-dimension); pointer-events: none; }
  .note text { font: 500 11px var(--font-body); fill: var(--editor-dimension); text-anchor: middle; dominant-baseline: central; pointer-events: none; }
  .measure path { stroke: var(--editor-dimension); }
  .number { cursor: pointer; }
  .number.locked { cursor: default; }
  .number rect { fill: var(--editor-bg); opacity: 0.9; }
  .number text { font: 600 12px var(--font-body); fill: var(--editor-dimension); }
  .number:not(.locked):hover text { fill: var(--amber); }
  .measure input { box-sizing: border-box; width: 100%; height: 100%; border: 0; border-radius: 4px; outline: none; background: var(--amber); color: #fff; text-align: center; font: 700 12px var(--font-body); }
  .preview { stroke: var(--amber); fill: none; pointer-events: none; }
  .preview-size { fill: var(--amber); font-family: var(--font-body); pointer-events: none; }
</style>
