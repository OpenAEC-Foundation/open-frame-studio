<script>
  import { _, locale } from "svelte-i18n";
  import { connectionSection } from "../../stores/kozijn.js";
  import { aansluitSvg, legendRow, pathOf, tagsOf } from "../../lib/coreDoorsnede.js";
  import { hatchOf, patternDefs, patternId } from "../../lib/hatches.js";

  // the section of one side, or one that is given with its title
  let { kozijn, side = 0, given = null } = $props();

  // The section is made in the core, in the language of the app; it is asked
  // again whenever the frame, its window or the language changes.
  let section = $state(null);
  let asked = 0;
  $effect(() => {
    const id = kozijn.id, which = side, language = $locale;
    void kozijn;
    const mine = ++asked;
    if (given) { section = given.section; return; }
    connectionSection(id, which, language)
      .then((result) => { if (mine === asked) section = result; })
      .catch(() => { if (mine === asked) section = null; });
  });

  let box = $derived(section?.bounds || [0, 0, 100, 100]);
  // each part in the hatch of its material, as the detail model draws it
  let hatched = $derived((section?.shapes || []).map((shape) => (shape.line ? null : hatchOf(shape.kind, kozijn.frame.material))));

  // The section as a file for print, 1:5 on paper, with its legend.
  function download() {
    if (!section) return;
    const title = `${kozijn.mark} ${kozijn.name} — ${given?.title ?? $_("edge.side." + ["left", "right", "top", "bottom"][side])}`;
    const svg = aansluitSvg(section, { material: kozijn.frame.material, title, outside: $_("edge.outside"), rows: section.legend.map(legendRow) });
    const url = URL.createObjectURL(new Blob([svg], { type: "image/svg+xml" }));
    const name = `${kozijn.mark}-${given?.title ?? "aansluiting-" + ["links", "rechts", "boven", "onder"][side]}.svg`.replace(/[^\w.-]+/g, "_");
    const link = Object.assign(document.createElement("a"), { href: url, download: name });
    link.click();
    URL.revokeObjectURL(url);
  }
</script>

{#if section}
  <div class="doorsnede">
    <svg viewBox="{box[0]} {box[1]} {box[2] - box[0]} {box[3] - box[1]}" role="img" aria-label={$_("edge.section")}>
      <defs>{@html patternDefs(hatched)}</defs>
      {#each section.shapes as shape, i}
        {@const hatch = hatched[i]}
        {#if shape.line}
          <path d={pathOf(shape.points, false)} class="line {shape.kind}"
            stroke-dasharray={shape.dash ? `${shape.dash[0]} ${shape.dash[1]}` : null} />
        {:else}
          <path d={pathOf(shape.points, true)} class="part {shape.kind}" style:fill={hatch?.background}
            stroke-dasharray={shape.dash ? `${shape.dash[0]} ${shape.dash[1]}` : null} />
          {#each hatch?.lines || [] as _line, j}
            <path d={pathOf(shape.points, true)} fill="url(#{patternId(hatch, j)})" stroke="none" pointer-events="none" />
          {/each}
        {/if}
      {/each}
      {#each tagsOf(section) as { n, at, tag: [x, y] }}
        <g class="tag">
          {#if at[0] !== x || at[1] !== y}
            <path d="M {at[0]} {at[1]} L {x} {y}" />
            <circle class="dot" cx={at[0]} cy={at[1]} r="1.1" />
          {/if}
          <circle cx={x} cy={y} r="5.5" />
          <text {x} {y} dy="2.4">{n}</text>
        </g>
      {/each}
      <text class="face" x={box[0] + 3} y={box[1] + 8}>{$_("edge.outside")}{section.side < 2 ? " ↑" : " ←"}</text>
    </svg>

    <ol class="legend">
      {#each section.legend as item}
        <li>
          <span class="n">{item.n}</span>
          <span class="what">{item.text}</span>
          {#if item.delivery}<span class="who {item.deliveryCode}">{item.delivery}</span>{/if}
        </li>
      {/each}
    </ol>
    {#each section.notes as note}<p class="note">{$_("edge.sectionNote." + note)}</p>{/each}
    <p class="note">{$_("edge.sectionHint")}</p>
    <button class="save" type="button" onclick={download}>{$_("edge.saveSection")}</button>
  </div>
{/if}

<style>
  .doorsnede { margin-top: 8px; }
  svg { width: 100%; max-height: 420px; background: var(--bg-surface-alt); border: var(--border-default); border-radius: var(--radius-sm); }
  .part { stroke: var(--text-primary); stroke-width: 0.5; vector-effect: non-scaling-stroke; fill: none; }
  .part.frame, .part.sash { fill: #d9b98a; }
  .part.glass { fill: #bde0f7; }
  .part.threshold { fill: #8fcdff; }
  .part.cavity { fill: #ffffff; }
  .part.carrier, .part.lat, .part.bead { fill: #b8864b; }
  .part.existing { fill: none; stroke-width: 1; }
  .part.outerLeaf { fill: #b5654a; }
  .part.innerLeaf { fill: #9a9a9a; }
  .part.insulation { fill: #e6d36a; }
  .part.seal { fill: #4a90d9; }
  .line { fill: none; stroke: #1f2933; stroke-width: 1.6; vector-effect: non-scaling-stroke; }
  .line.water { stroke: #2b6a3a; stroke-width: 2.4; }
  .line.folie { stroke: #c0392b; stroke-width: 1.4; }
  .line.drawn { stroke: #333; stroke-width: 0.8; }
  .part.plaster { fill: #dcdbd6; }
  .part.mortar { fill: #ccc7ba; }
  .part.trim { fill: #dcc8a0; }
  .part.sillBrick { fill: #5b5b5b; }
  .part.sheet { fill: #8c99a6; }
  .part.floor { fill: #cccccc; }
  .tag path { stroke: var(--amber); stroke-width: 0.8; }
  .tag .dot { fill: var(--amber); stroke: none; }
  .tag circle:not(.dot) { fill: var(--bg-surface, #fff); stroke: var(--amber); stroke-width: 0.8; }
  .tag text { font-size: 6.5px; text-anchor: middle; fill: var(--text-primary); }
  .face { font-size: 6.5px; fill: var(--text-muted); }
  .legend { margin: 6px 0 0; padding: 0; list-style: none; font-size: 10px; }
  .legend li { display: flex; gap: 6px; align-items: baseline; margin: 2px 0; }
  .n { flex: 0 0 14px; text-align: center; color: var(--amber); font-weight: 600; }
  .what { flex: 1; min-width: 0; color: var(--text-primary); }
  .who { flex: 0 0 auto; padding: 0 5px; border-radius: 8px; border: 1px solid var(--border-color, #444); color: var(--text-muted); }
  .who.fabriek, .who.los { border-color: var(--amber); color: var(--text-primary); }
  .note { margin: 4px 0 0; font-size: 10px; color: var(--text-muted); }
  .save { margin-top: 6px; padding: 4px 9px; border: 1px solid var(--amber); border-radius: var(--radius-sm); background: transparent; color: var(--text-primary); cursor: pointer; font-size: 11px; }
</style>
