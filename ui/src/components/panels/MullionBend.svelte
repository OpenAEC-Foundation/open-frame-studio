<script>
  // A bent mullion: draw it in the canvas, or set its points in mm.
  import { currentGeometry, currentKozijn, mullionDrawing, updateMullionPath } from "../../stores/kozijn.js";
  import { toast } from "../../stores/toast.js";
  import { addPoint, dayLevels, mullionPoints, mullionX, removePoint } from "../../lib/mullionPath.js";
  import { _ } from "svelte-i18n";

  let { index } = $props();
  let path = $derived($currentKozijn?.grid?.columns?.[index + 1]?.path ?? []);
  let bent = $derived(path.length > 0);
  let points = $derived(bent || $mullionDrawing ? mullionPoints($currentKozijn, $currentGeometry, index) : []);
  let height = $derived.by(() => {
    const [top, sill] = dayLevels($currentGeometry, mullionX($currentGeometry, index));
    return Math.max(1, sill - top);
  });

  async function save(next) {
    try {
      await updateMullionPath(index, next);
    } catch (error) {
      toast.warning(String(error?.message || error));
      currentKozijn.update((k) => k);
    }
  }
  function straighten() {
    mullionDrawing.set(false);
    save([]);
  }
  function set(i, axis, value) {
    if (!Number.isFinite(value)) return currentKozijn.update((k) => k);
    save(points.map((p, k) => k !== i ? p : axis ? [p[0], value / height] : [value, p[1]]));
  }
</script>

<div class="mullion-bend">
  <h4>{$_("mullion.title")}</h4>
  {#if !points.length}
    <button type="button" class="convert-btn" onclick={() => mullionDrawing.set(true)}>{$_("mullion.draw")}</button>
  {:else}
    <p class="hint-text">{$_("mullion.hint")}</p>
    <table>
      <thead><tr><th></th><th>{$_("mullion.aside")}</th><th>{$_("mullion.below")}</th><th></th></tr></thead>
      <tbody>
        {#each points as p, i}
          <tr>
            <td>{i + 1}</td>
            <td><input type="number" step="1" value={Math.round(p[0])} aria-label={`${$_("mullion.aside")} ${i + 1}`} onchange={(e) => set(i, 0, e.currentTarget.valueAsNumber)} /></td>
            <td><input type="number" step="1" value={Math.round(p[1] * height)} disabled={i === 0 || i === points.length - 1}
              aria-label={`${$_("mullion.below")} ${i + 1}`} onchange={(e) => set(i, 1, e.currentTarget.valueAsNumber)} /></td>
            <td>
              {#if i < points.length - 1}<button type="button" title={$_("mullion.add")} aria-label={$_("mullion.add")} onclick={() => save(addPoint(points, i))}>+</button>{/if}
              {#if i > 0 && i < points.length - 1}<button type="button" title={$_("mullion.remove")} aria-label={$_("mullion.remove")} onclick={() => save(removePoint(points, i))}>−</button>{/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
    <button type="button" class="convert-btn" onclick={straighten}>{$_("mullion.straight")}</button>
  {/if}
</div>

<style>
  .mullion-bend { margin: 10px 0; }
  h4 { margin: 0 0 6px; font-size: 12px; }
  table { width: 100%; border-collapse: collapse; font-size: 12px; margin: 6px 0; }
  th { font-weight: 500; text-align: left; color: var(--text-secondary); }
  td { padding: 1px 3px 1px 0; }
  input { width: 100%; min-width: 0; }
  td button { width: 22px; height: 22px; padding: 0; }
  .convert-btn { width: 100%; padding: 6px 8px; }
  .hint-text { font-size: 11px; color: var(--text-secondary); margin: 0; }
</style>
