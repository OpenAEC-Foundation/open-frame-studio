<script>
  // The points of a bent mullion: drag one, click a small one to add a point,
  // double-click one to take it away.
  import { selectedMember, mullionDrawing, updateMullionPath } from "../../stores/kozijn.js";
  import { toast } from "../../stores/toast.js";
  import { addPoint, movePoint, mullionPoints, previewPath, removePoint, toCanvas } from "../../lib/mullionPath.js";
  import { _ } from "svelte-i18n";

  let { geometry, kozijn, zoom = 0.35 } = $props();
  let index = $derived($selectedMember?.type === "divider_v" ? $selectedMember.index : -1);
  let bendable = $derived(index >= 0 && !kozijn.layout && !["pvc", "aluminum"].includes(kozijn.frame.material)
    && (!geometry.innerArch || geometry.innerArch.whiplash || geometry.mullionLines?.length) && !!geometry.vDividers?.[index]);
  let shown = $derived(bendable && ($mullionDrawing || !!kozijn.grid.columns[index + 1]?.path?.length));
  let drag = $state(null);
  let points = $derived(drag?.points ?? (shown ? mullionPoints(kozijn, geometry, index) : []));
  let places = $derived(shown ? toCanvas(geometry, index, points) : []);

  async function save(next) {
    try {
      await updateMullionPath(index, next);
    } catch (error) {
      toast.warning(String(error?.message || error));
    }
  }
  function down(i, e) {
    if (e.button) return;
    e.stopPropagation();
    e.preventDefault();
    e.currentTarget.setPointerCapture(e.pointerId);
    drag = { i, from: places[i], x: e.clientX, y: e.clientY, points, moved: false };
  }
  function move(e) {
    if (!drag) return;
    const dx = (e.clientX - drag.x) / zoom, dy = (e.clientY - drag.y) / zoom;
    if (!drag.moved && Math.hypot(dx, dy) * zoom < 2) return;
    drag = { ...drag, moved: true, points: movePoint(geometry, index, drag.points, drag.i, [drag.from[0] + dx, drag.from[1] + dy]) };
  }
  async function up() {
    const done = drag;
    if (done?.moved) await save(done.points);
    drag = null;
  }
  function nudge(i, e) {
    const step = { ArrowLeft: [-5, 0], ArrowRight: [5, 0], ArrowUp: [0, -10], ArrowDown: [0, 10] }[e.key];
    if (e.key === "Delete") { e.stopPropagation(); return save(removePoint(points, i)); }
    if (!step) return;
    e.preventDefault();
    e.stopPropagation();
    save(movePoint(geometry, index, points, i, [places[i][0] + step[0], places[i][1] + step[1]]));
  }
</script>

{#if shown}
  <g class="mullion-handles">
    {#if drag?.moved}
      <path d={previewPath(places)} fill="none" stroke="var(--amber, #D97706)" stroke-width="2" stroke-dasharray="6 4" vector-effect="non-scaling-stroke" pointer-events="none" />
    {/if}
    {#if !drag}
      {#each places.slice(1) as q, i}
        <circle cx={(places[i][0] + q[0]) / 2} cy={(places[i][1] + q[1]) / 2} r={4 / zoom} class="extra" role="button" tabindex="-1"
          aria-label={$_("mullion.add")} onclick={(e) => { e.stopPropagation(); save(addPoint(points, i)); }} onkeydown={() => {}} />
      {/each}
    {/if}
    {#each places as p, i}
      <circle cx={p[0]} cy={p[1]} r={7 / zoom} class="point" role="button" tabindex="0"
        aria-label={$_("mullion.point", { values: { n: i + 1 } })}
        onpointerdown={(e) => down(i, e)} onpointermove={move} onpointerup={up} onpointercancel={() => (drag = null)}
        onclick={(e) => e.stopPropagation()} ondblclick={(e) => { e.stopPropagation(); save(removePoint(points, i)); }}
        onkeydown={(e) => nudge(i, e)}><title>{$_("mullion.hint")}</title></circle>
    {/each}
  </g>
{/if}

<style>
  .point { fill: var(--amber, #D97706); stroke: #fff; stroke-width: 1.5; vector-effect: non-scaling-stroke; cursor: move; touch-action: none; }
  .point:focus-visible { outline: none; stroke: var(--text-primary, #000); stroke-width: 3; }
  .extra { fill: #fff; stroke: var(--amber, #D97706); stroke-width: 1.5; vector-effect: non-scaling-stroke; cursor: copy; }
</style>
