<script>
  import { _ } from "svelte-i18n";
  import KozijnCanvas from "../editor/KozijnCanvas.svelte";
  import { invoke } from "../../lib/tauri.js";
  let { members, kozijnen } = $props();
  let frames = $derived(members.map(m => ({ member: m, kozijn: kozijnen.find(k => k.id === m.kozijnId) })).filter(item => item.kozijn));
  let geometry = $state({});
  $effect(() => {
    const ids = [...new Set(frames.map(f => f.kozijn.id))];
    let active = true;
    Promise.all(ids.map(async id => [id, await invoke("get_kozijn_geometry", {id})]))
      .then(items => { if (active) geometry = Object.fromEntries(items); })
      .catch(() => { if (active) geometry = {}; });
    return () => {active = false;};
  });
  let bounds = $derived.by(() => {
    if (!frames.length) return "0 0 1 1";
    const left = Math.min(...frames.map(f=>f.member.offsetX)), top = Math.min(...frames.map(f=>f.member.offsetY));
    const right = Math.max(...frames.map(f=>f.member.offsetX + f.kozijn.frame.outerWidth));
    const bottom = Math.max(...frames.map(f=>f.member.offsetY + f.kozijn.frame.outerHeight));
    const gap = Math.max(right-left,bottom-top)*.09;
    return [left-gap,top-gap,right-left+2*gap,bottom-top+2*gap].join(" ");
  });
</script>
{#if frames.length}
  <div inert><svg viewBox={bounds} role="img" aria-label={$_('combination.elevation')}>
    {#each frames as f}
      {#if geometry[f.kozijn.id]}
        <g transform={`translate(${f.member.offsetX} ${f.member.offsetY})`}>
          <KozijnCanvas kozijn={f.kozijn} geometry={geometry[f.kozijn.id]} zoom={0.55} />
        </g>
      {/if}
    {/each}
  </svg></div>
{/if}
<style>
  svg {width:100%;height:clamp(240px,48vh,640px);display:block;background:var(--bg-surface);pointer-events:none}
</style>
