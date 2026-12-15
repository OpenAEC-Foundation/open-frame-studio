<script>
  import { _ } from "svelte-i18n";
  import { allProfiles } from "../../stores/profiles.js";
  import { aansluitDoorsnede, aansluitSvg } from "../../lib/aansluitDoorsnede.js";
  import { carrierOf, overigOf } from "../../lib/edgeLatten.js";

  let { kozijn, side } = $props();

  // the same reading of older projects as the panel has
  let section = $derived(aansluitDoorsnede(kozijn, side, {
    profiles: $allProfiles,
    carrier: carrierOf(kozijn.frame.edges?.[side]) || null,
    overig: overigOf(kozijn.frame.edges?.[side]),
  }));
  let box = $derived(section.box);
  const path = (points, closed) => "M " + points.map(([x, y]) => `${x} ${y}`).join(" L ") + (closed ? " Z" : "");
  // The section as a file for print, 1:5 on paper, with its legend.
  function download() {
    const rows = section.legend.map((item) =>
      `${item.n}  ${$_("edge.legend." + item.kind)}, ${item.detail}${item.delivery ? " (" + $_("edge.delivery." + item.delivery) + ")" : ""}`);
    const title = `${kozijn.mark} ${kozijn.name} — ${$_("edge.side." + section.name)}`;
    const svg = aansluitSvg(section, { title, outside: $_("edge.outside"), rows });
    const url = URL.createObjectURL(new Blob([svg], { type: "image/svg+xml" }));
    const name = `${kozijn.mark}-aansluiting-${section.name}.svg`.replace(/[^\w.-]+/g, "_");
    const link = Object.assign(document.createElement("a"), { href: url, download: name });
    link.click();
    URL.revokeObjectURL(url);
  }
  const centre = (points) => [
    points.reduce((sum, p) => sum + p[0], 0) / points.length,
    points.reduce((sum, p) => sum + p[1], 0) / points.length,
  ];
</script>

<div class="doorsnede">
  <svg viewBox="{box.x0} {box.y0} {box.width} {box.height}" role="img" aria-label={$_("edge.section")}>
    {#each section.shapes as shape}
      {#if shape.line}
        <path d={path(shape.points, false)} class="line {shape.kind}" stroke-dasharray={shape.dash} />
      {:else}
        <path d={path(shape.points, true)} class="part {shape.kind}" stroke-dasharray={shape.dash} />
      {/if}
    {/each}
    {#each section.shapes.filter((s) => s.n) as shape}
      {@const [x, y] = centre(shape.points)}
      <g class="tag">
        <circle cx={x} cy={y} r="5.5" />
        <text {x} {y} dy="2.4">{shape.n}</text>
      </g>
    {/each}
    <text class="face" x={box.x0 + 3} y={box.y0 + 8}>{$_("edge.outside")}{section.orientation === "plan" ? " ↑" : " ←"}</text>
  </svg>

  <ol class="legend">
    {#each section.legend as item}
      <li>
        <span class="n">{item.n}</span>
        <span class="what">{$_("edge.legend." + item.kind)} <small>{item.detail}</small></span>
        {#if item.delivery}<span class="who {item.delivery}">{$_("edge.delivery." + item.delivery)}</span>{/if}
      </li>
    {/each}
  </ol>
  {#each section.notes as note}<p class="note">{$_("edge.sectionNote." + note)}</p>{/each}
  <p class="note">{$_("edge.sectionHint")}</p>
  <button class="save" type="button" onclick={download}>{$_("edge.saveSection")}</button>
</div>

<style>
  .doorsnede { margin-top: 8px; }
  svg { width: 100%; max-height: 240px; background: var(--bg-surface-alt); border: var(--border-default); border-radius: var(--radius-sm); }
  .part { stroke: var(--text-primary); stroke-width: 0.5; vector-effect: non-scaling-stroke; fill: none; }
  .part.frame { fill: #d9b98a; }
  .part.carrier, .part.lat { fill: #b8864b; }
  .part.existing { fill: none; stroke-width: 1; }
  .part.outerLeaf { fill: #b5654a; }
  .part.innerLeaf { fill: #9a9a9a; }
  .part.insulation { fill: #e6d36a; }
  .part.seal { fill: #4a90d9; }
  .line { fill: none; stroke: #1f2933; stroke-width: 1.6; vector-effect: non-scaling-stroke; }
  .line.water { stroke: #2b6a3a; stroke-width: 2.4; }
  .line.folie { stroke: #c0392b; stroke-width: 1.4; }
  .tag circle { fill: var(--bg-surface, #fff); stroke: var(--amber); stroke-width: 0.8; }
  .tag text { font-size: 6.5px; text-anchor: middle; fill: var(--text-primary); }
  .face { font-size: 6.5px; fill: var(--text-muted); }
  .legend { margin: 6px 0 0; padding: 0; list-style: none; font-size: 10px; }
  .legend li { display: flex; gap: 6px; align-items: baseline; margin: 2px 0; }
  .n { flex: 0 0 14px; text-align: center; color: var(--amber); font-weight: 600; }
  .what { flex: 1; min-width: 0; color: var(--text-primary); }
  .what small { color: var(--text-muted); }
  .who { flex: 0 0 auto; padding: 0 5px; border-radius: 8px; border: 1px solid var(--border-color, #444); color: var(--text-muted); }
  .who.fabriek, .who.los { border-color: var(--amber); color: var(--text-primary); }
  .note { margin: 4px 0 0; font-size: 10px; color: var(--text-muted); }
  .save { margin-top: 6px; padding: 4px 9px; border: 1px solid var(--amber); border-radius: var(--radius-sm); background: transparent; color: var(--text-primary); cursor: pointer; font-size: 11px; }
</style>
