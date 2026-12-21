<script>
  import { _ } from "svelte-i18n";
  import { roundedOutline } from "../../lib/sponningFiguur.js";
  import { profileEditor, editorProfile, editorVertices, editorInnerWalls, editorBounds, editorSelectedVertex, editorSnap, editorJointPlanes } from "../../stores/profileEditor.js";
  import { systemProfileSolids } from "../../lib/systemProfileSolids.js";
  import SystemProfileFill from "../panels/SystemProfileFill.svelte";
  import VertexHandles from "./VertexHandles.svelte";
  import EdgeSegments from "./EdgeSegments.svelte";

  let svgEl;
  let containerEl;
  let zoom = $state(4);
  let pan = $state({ x: 200, y: 200 });
  let isPanning = $state(false);
  let panStart = $state({ x: 0, y: 0 });
  let panOffset = $state({ x: 0, y: 0 });
  let containerRect = $state({ width: 800, height: 600 });

  $effect(() => {
    if (containerEl) {
      const r = containerEl.getBoundingClientRect();
      containerRect = { width: r.width, height: r.height };
    }
  });

  function handleWheel(e) {
    e.preventDefault();
    const delta = e.deltaY > 0 ? -0.3 : 0.3;
    const oldZoom = zoom;
    const newZoom = Math.max(0.5, Math.min(20, zoom + delta));
    const rect = containerEl.getBoundingClientRect();
    const mx = e.clientX - rect.left;
    const my = e.clientY - rect.top;
    const scale = newZoom / oldZoom;
    pan = {
      x: mx - (mx - pan.x) * scale,
      y: my - (my - pan.y) * scale,
    };
    zoom = newZoom;
  }

  function handleMouseDown(e) {
    if (e.button === 1 || (e.button === 0 && e.altKey)) {
      e.preventDefault();
      isPanning = true;
      panStart = { x: e.clientX, y: e.clientY };
      panOffset = { ...pan };
    }
  }

  // Joint planes (liitostasot): horizontal lines across the depth. A plane
  // is dragged up and down; it snaps to the section's corner depths.
  let planeDrag = $state(null); // { index, y }

  function startPlaneDrag(e, index) {
    if (e.button !== 0) return;
    e.stopPropagation();
    e.preventDefault();
    planeDrag = { index, y: $editorJointPlanes[index] };
  }

  function planeDepthAt(clientY) {
    const { y } = screenToModel(0, clientY);
    const b = $editorBounds;
    const near = $editorVertices.map(v => v.y).find(v => Math.abs(v - y) < 4 / zoom);
    const value = near ?? ($editorSnap ? Math.round(y * 2) / 2 : Math.round(y * 10) / 10);
    return Math.min(b.maxY - 0.5, Math.max(b.minY + 0.5, value));
  }

  // Layers between the planes, from the room side (largest y) outwards:
  // the first belongs to the through member, then they alternate.
  let fingerLayers = $derived.by(() => {
    const planes = planeDrag
      ? $editorJointPlanes.map((v, i) => i === planeDrag.index ? planeDrag.y : v).sort((a, b) => a - b)
      : $editorJointPlanes;
    if (!planes.length) return [];
    const b = $editorBounds;
    const levels = [b.minY, ...planes.filter(v => v > b.minY && v < b.maxY), b.maxY];
    const layers = [];
    for (let i = levels.length - 1; i > 0; i--) {
      layers.push({ y0: levels[i - 1], y1: levels[i], through: (levels.length - 1 - i) % 2 === 0 });
    }
    return layers;
  });

  function handleMouseMove(e) {
    if (planeDrag) {
      planeDrag = { ...planeDrag, y: planeDepthAt(e.clientY) };
      return;
    }
    if (isPanning) {
      pan = {
        x: panOffset.x + (e.clientX - panStart.x),
        y: panOffset.y + (e.clientY - panStart.y),
      };
    }
  }

  function handleMouseUp() {
    isPanning = false;
    if (planeDrag) {
      const { index, y } = planeDrag;
      planeDrag = null;
      if (y !== $editorJointPlanes[index]) profileEditor.setJointPlane(index, y);
    }
  }

  function handleCanvasClick(e) {
    if (e.target === svgEl || e.target.classList.contains("grid-bg")) {
      profileEditor.deselectAll();
    }
  }

  function screenToModel(clientX, clientY) {
    const rect = containerEl.getBoundingClientRect();
    return {
      x: (clientX - rect.left - pan.x) / zoom,
      y: $editorBounds.minY+$editorBounds.maxY-(clientY - rect.top - pan.y) / zoom,
    };
  }

  function zoomToFit() {
    if (!containerEl || $editorVertices.length === 0) return;
    const b = $editorBounds;
    const rect = containerEl.getBoundingClientRect();
    const padding = 80;
    const availW = rect.width - padding * 2;
    const availH = rect.height - padding * 2;
    const w = b.width || 100;
    const h = b.height || 100;
    const fitZoom = Math.min(availW / w, availH / h, 15);
    zoom = fitZoom;
    pan = {
      x: rect.width / 2 - (b.minX + w / 2) * fitZoom,
      y: rect.height / 2 - (b.minY + h / 2) * fitZoom,
    };
  }

  // Auto zoom-to-fit on first load
  let hasAutoFit = false;
  $effect(() => {
    if ($editorVertices.length > 0 && containerEl && !hasAutoFit) {
      requestAnimationFrame(() => {
        zoomToFit();
        hasAutoFit = true;
      });
    }
  });

  // Grid rendering helpers
  function getGridLines() {
    if (!containerEl) return { minor: [], major: [] };
    const rect = containerEl.getBoundingClientRect();
    const minor = [];
    const major = [];

    const startX = Math.floor(-pan.x / zoom);
    const endX = Math.ceil((rect.width - pan.x) / zoom);
    const startY = Math.floor(-pan.y / zoom);
    const endY = Math.ceil((rect.height - pan.y) / zoom);

    const step = zoom > 2 ? 1 : zoom > 0.8 ? 5 : 10;
    const majorStep = step * 10;

    for (let x = Math.floor(startX / step) * step; x <= endX; x += step) {
      if (x % majorStep === 0) major.push({ x1: x, y1: startY, x2: x, y2: endY });
      else minor.push({ x1: x, y1: startY, x2: x, y2: endY });
    }
    for (let y = Math.floor(startY / step) * step; y <= endY; y += step) {
      if (y % majorStep === 0) major.push({ x1: startX, y1: y, x2: endX, y2: y });
      else minor.push({ x1: startX, y1: y, x2: endX, y2: y });
    }

    return { minor, major };
  }

  let gridLines = $derived.by(() => {
    // Re-derive when zoom or pan changes
    void zoom;
    void pan;
    void containerRect;
    return getGridLines();
  });

  // Polygon path string — supports rounded corners via vertex radius
  let profilePathD = $derived.by(() => {
    const verts = $editorVertices;
    if (verts.length < 3) return "";

    const hasRadius = verts.some(v => (v.radius || 0) > 0);
    if (hasRadius) {
      return "M " + roundedOutline(verts).map(([x, y]) => `${x} ${y}`).join(" L ") + " Z";
    }
    if (!hasRadius) {
      // Simple polygon (no radii)
      return "M " + verts.map(v => `${v.x} ${v.y}`).join(" L ") + " Z";
    }

    // Build path with arc segments for rounded corners
    let d = "";
    for (let i = 0; i < verts.length; i++) {
      const prev = verts[(i - 1 + verts.length) % verts.length];
      const curr = verts[i];
      const next = verts[(i + 1) % verts.length];
      const r = curr.radius || 0;

      if (r <= 0) {
        d += (i === 0 ? "M " : " L ") + `${curr.x} ${curr.y}`;
      } else {
        // Calculate tangent points
        const dx1 = prev.x - curr.x, dy1 = prev.y - curr.y;
        const dx2 = next.x - curr.x, dy2 = next.y - curr.y;
        const len1 = Math.sqrt(dx1 * dx1 + dy1 * dy1);
        const len2 = Math.sqrt(dx2 * dx2 + dy2 * dy2);
        const maxR = Math.min(r, len1 / 2, len2 / 2);

        const t1x = curr.x + (dx1 / len1) * maxR;
        const t1y = curr.y + (dy1 / len1) * maxR;
        const t2x = curr.x + (dx2 / len2) * maxR;
        const t2y = curr.y + (dy2 / len2) * maxR;

        d += (i === 0 ? "M " : " L ") + `${t1x} ${t1y}`;
        d += ` Q ${curr.x} ${curr.y} ${t2x} ${t2y}`;
      }
    }
    d += " Z";
    return d;
  });

  // Binnenstructuur (kamers, staalversterking, isolatoren, alu-schaal):
  // impliciet gesloten polygonen uit profiel.innerWalls
  let innerWallPaths = $derived(
    ($editorInnerWalls || [])
      .filter((poly) => Array.isArray(poly) && poly.length > 2)
      .map((poly) => "M " + poly.map((p) => `${p[0]} ${p[1]}`).join(" L ") + " Z")
  );
  let solids = $derived(systemProfileSolids({ ...$editorProfile,
    crossSection: $editorVertices.map(v => [v.x, v.y]), innerWalls: $editorInnerWalls }));

  // Dimension labels
  let dims = $derived.by(() => {
    const b = $editorBounds;
    const invZ = 1 / zoom;
    return {
      width: { x: b.minX + b.width / 2, y: b.minY - 8 * invZ, label: `${Math.round(b.width * 10) / 10}`, fontSize: 11 * invZ },
      height: { x: b.maxX + 8 * invZ, y: b.minY + b.height / 2, label: `${Math.round(b.height * 10) / 10}`, fontSize: 11 * invZ },
    };
  });
</script>

<div
  class="canvas-container"
  bind:this={containerEl}
  onwheel={handleWheel}
  onmousedown={handleMouseDown}
  onmousemove={handleMouseMove}
  onmouseup={handleMouseUp}
  onmouseleave={handleMouseUp}
>
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <svg
    bind:this={svgEl}
    width="100%"
    height="100%"
    onclick={handleCanvasClick}
    style="cursor: {isPanning ? 'grabbing' : 'default'}"
  >
    <g transform="translate({pan.x}, {pan.y}) scale({zoom})">
      <!-- Grid -->
      {#each gridLines.minor as l}
        <line x1={l.x1} y1={l.y1} x2={l.x2} y2={l.y2}
          stroke="var(--border-color, #333)" stroke-width={0.5 / zoom} opacity="0.15" />
      {/each}
      {#each gridLines.major as l}
        <line x1={l.x1} y1={l.y1} x2={l.x2} y2={l.y2}
          stroke="var(--border-color, #555)" stroke-width={0.8 / zoom} opacity="0.3" />
      {/each}

      <!-- Origin axes -->
      <line x1="-2000" y1="0" x2="2000" y2="0"
        stroke="var(--text-muted)" stroke-width={0.8 / zoom} opacity="0.4" stroke-dasharray="{4 / zoom} {3 / zoom}" />
      <line x1="0" y1="-2000" x2="0" y2="2000"
        stroke="var(--text-muted)" stroke-width={0.8 / zoom} opacity="0.4" stroke-dasharray="{4 / zoom} {3 / zoom}" />

      <g transform={"translate(0 "+($editorBounds.minY+$editorBounds.maxY)+") scale(1 -1)"}>
      <!-- Profile polygon -->
      {#if $editorVertices.length >= 3}
        {#if solids}
          <SystemProfileFill {solids} />
        {:else}
        <path
          d={profilePathD}
          fill="var(--bg-surface-alt, #2a2a32)"
          fill-opacity="0.6"
          stroke="var(--amber, #D97706)"
          stroke-width={2 / zoom}
          stroke-linejoin="miter"
        />

        <!-- Sponningzone overlay verwijderd — profielvorm toont de inkeping al -->

        <!-- Binnenstructuur: kamer-holtes, staal, isolatoren (niet interactief) -->
        {#each innerWallPaths as wallD}
          <path
            d={wallD}
            fill="var(--bg-app, #17171c)"
            fill-opacity="0.45"
            stroke="var(--amber, #D97706)"
            stroke-width={0.8 / zoom}
            stroke-linejoin="miter"
            opacity="0.85"
            pointer-events="none"
          />
        {/each}
        {/if}
      {/if}

      <!-- Joint planes (liitostasot) and the finger layers between them -->
      {#if $editorVertices.length >= 3 && fingerLayers.length}
        {@const b = $editorBounds}
        {@const invZ = 1 / zoom}
        <g class="joint-planes" data-testid="joint-planes">
          <clipPath id="joint-layer-clip"><path d={profilePathD} /></clipPath>
          {#each fingerLayers as layer}
            <rect x={b.minX} y={layer.y0} width={b.width} height={layer.y1 - layer.y0}
              fill={layer.through ? "#a855f7" : "#22c55e"} fill-opacity="0.16" pointer-events="none"
              clip-path="url(#joint-layer-clip)" />
          {/each}
          {#each $editorJointPlanes as y, index}
            {@const shown = planeDrag?.index === index ? planeDrag.y : y}
            <line x1={b.minX - 4 * invZ} y1={shown} x2={b.maxX + 4 * invZ} y2={shown}
              stroke="#a855f7" stroke-width={1.6 * invZ} stroke-dasharray="{5 * invZ} {3 * invZ}" pointer-events="none" />
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <line class="plane-hit" x1={b.minX - 4 * invZ} y1={shown} x2={b.maxX + 4 * invZ} y2={shown}
              stroke="transparent" stroke-width={8 * invZ} onmousedown={(e) => startPlaneDrag(e, index)} />
            <!-- the canvas is drawn Y-up; flip the label back so it reads upright -->
            <text transform="translate(0 {2 * shown}) scale(1 -1)" x={b.minX - 6 * invZ} y={shown} text-anchor="end" dominant-baseline="middle" font-size={9 * invZ} font-family="Inter, sans-serif"
              fill="#a855f7" pointer-events="none">{Math.round(shown * 100) / 100}</text>
          {/each}
        </g>
      {/if}

      </g>
      <!-- Dimension labels -->
      {#if $editorVertices.length >= 3}
        <!-- Width -->
        {@const b = $editorBounds}
        {@const invZ = 1 / zoom}
        <line x1={b.minX} y1={b.minY - 5 * invZ} x2={b.maxX} y2={b.minY - 5 * invZ}
          stroke="var(--text-muted)" stroke-width={0.8 * invZ} />
        <line x1={b.minX} y1={b.minY - 3 * invZ} x2={b.minX} y2={b.minY - 7 * invZ}
          stroke="var(--text-muted)" stroke-width={0.8 * invZ} />
        <line x1={b.maxX} y1={b.minY - 3 * invZ} x2={b.maxX} y2={b.minY - 7 * invZ}
          stroke="var(--text-muted)" stroke-width={0.8 * invZ} />
        <text x={dims.width.x} y={dims.width.y}
          text-anchor="middle" fill="var(--text-primary)"
          font-size={dims.width.fontSize} font-family="Inter, sans-serif">
          {dims.width.label}mm
        </text>

        <!-- Height -->
        <line x1={b.maxX + 5 * invZ} y1={b.minY} x2={b.maxX + 5 * invZ} y2={b.maxY}
          stroke="var(--text-muted)" stroke-width={0.8 * invZ} />
        <line x1={b.maxX + 3 * invZ} y1={b.minY} x2={b.maxX + 7 * invZ} y2={b.minY}
          stroke="var(--text-muted)" stroke-width={0.8 * invZ} />
        <line x1={b.maxX + 3 * invZ} y1={b.maxY} x2={b.maxX + 7 * invZ} y2={b.maxY}
          stroke="var(--text-muted)" stroke-width={0.8 * invZ} />
        <text x={b.maxX + 10 * invZ} y={dims.height.y}
          text-anchor="start" dominant-baseline="middle" fill="var(--text-primary)"
          font-size={dims.height.fontSize} font-family="Inter, sans-serif">
          {dims.height.label}mm
        </text>
      {/if}

      <!-- Edge hit areas (for adding points) -->
      <g transform={"translate(0 "+($editorBounds.minY+$editorBounds.maxY)+") scale(1 -1)"}>
      <EdgeSegments {zoom} {screenToModel} />

      <!-- Vertex handles -->
      <VertexHandles {zoom} {screenToModel} />
      </g>
    </g>
    <text x="50%" y="62" text-anchor="middle" fill="var(--text-primary)" font-size="12">BINNEN</text>
    <text x="50%" y="97%" text-anchor="middle" fill="var(--text-primary)" font-size="12">BUITEN</text>
  </svg>

  <!-- Zoom indicator -->
  <div class="zoom-indicator">
    <button class="zoom-btn" onclick={zoomToFit} title={$_("profileEditor.zoomFit")}>
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
        <path d="M15 3h6v6M9 21H3v-6M21 3l-7 7M3 21l7-7"/>
      </svg>
    </button>
    <span>{Math.round(zoom * 100)}%</span>
  </div>
</div>

<style>
  .canvas-container {
    width: 100%;
    height: 100%;
    overflow: hidden;
    position: relative;
  }

  svg {
    display: block;
  }

  .zoom-indicator {
    position: absolute;
    bottom: 10px;
    right: 10px;
    display: flex;
    align-items: center;
    gap: 6px;
    background: var(--bg-surface);
    border: var(--border-default);
    border-radius: var(--radius-sm);
    padding: 4px 8px;
    font-size: 11px;
    color: var(--text-muted);
    box-shadow: var(--shadow-sm);
  }

  .zoom-btn {
    display: flex;
    align-items: center;
    padding: 2px;
    border-radius: 2px;
    color: var(--text-muted);
    transition: color 0.15s;
  }
  .zoom-btn:hover {
    color: var(--amber);
  }

  .plane-hit {
    cursor: ns-resize;
  }
</style>
