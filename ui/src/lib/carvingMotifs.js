// Motifs for carving (#17): a few built-in ones to start with, and reading a
// motif from a drawing (SVG). A motif is lines in a tile 0..1 along and 0..1
// across the member, with the length of the tile over its height (`aspect`).

const r4 = (value) => Math.round(value * 10000) / 10000;
const sample = (steps, at) => Array.from({ length: steps + 1 }, (_, i) => at(i / steps).map(r4));

// The limits of a motif, as the backend checks them.
export const MAX_PATHS = 400;
export const MAX_POINTS = 6000;

const wave = (phase = 0, low = 0.15, high = 0.85) =>
  sample(48, (t) => [t, (low + high) / 2 - ((high - low) / 2) * Math.sin(2 * Math.PI * t + phase)]);

// A leaf on the stem: a pointed oval from `from`, leaning by `lean`.
function leaf([x, y], lean, size) {
  const tip = [x + lean * size, y - size];
  const side = (bulge) => sample(8, (t) => {
    const bx = x + (tip[0] - x) * t, by = y + (tip[1] - y) * t;
    const off = bulge * size * 0.32 * Math.sin(Math.PI * t);
    return [Math.min(1, Math.max(0, bx + off)), Math.min(1, Math.max(0, by + off * 0.3))];
  });
  return [side(1), side(-1)];
}

/** The built-in motifs: an id, the length of the tile over its height, and its lines. */
export const BUILTIN_MOTIFS = [
  { id: "wave", aspect: 2, paths: [wave()] },
  { id: "rope", aspect: 2, paths: [wave(0), wave(Math.PI)] },
  { id: "zigzag", aspect: 1, paths: [[[0, 0.9], [0.5, 0.1], [1, 0.9]]] },
  {
    id: "diamond",
    aspect: 1,
    paths: [
      [[0.5, 0.05], [0.95, 0.5], [0.5, 0.95], [0.05, 0.5], [0.5, 0.05]],
      [[0.5, 0.3], [0.7, 0.5], [0.5, 0.7], [0.3, 0.5], [0.5, 0.3]],
    ],
  },
  {
    id: "leafScroll",
    aspect: 3,
    paths: [
      wave(0, 0.3, 0.7),
      ...leaf([0.25, 0.3], 0.4, 0.26),
      ...leaf([0.75, 0.7], 0.4, 0.26).map((line) => line.map(([x, y]) => [x, r4(1.4 - y)])),
    ],
  },
];

export const builtinMotif = (id) => BUILTIN_MOTIFS.find((motif) => motif.id === id) || null;

/**
 * Lines from a drawing, in any unit and anywhere, as a motif: fitted to its
 * own box, thinned to the limits. `null` when the drawing has no line of at
 * least two points.
 */
export function normalizeMotif(polylines) {
  let lines = (polylines || [])
    .map((line) => (line || []).filter((p) => Array.isArray(p) && Number.isFinite(p[0]) && Number.isFinite(p[1])))
    .filter((line) => line.length >= 2);
  if (!lines.length) return null;
  // the longest lines first, should there be more than fit
  const length = (line) => line.slice(1).reduce((sum, p, i) => sum + Math.hypot(p[0] - line[i][0], p[1] - line[i][1]), 0);
  if (lines.length > MAX_PATHS) lines = lines.map((line) => [length(line), line]).sort((a, b) => b[0] - a[0]).slice(0, MAX_PATHS).map(([, line]) => line);
  const total = lines.reduce((sum, line) => sum + line.length, 0);
  if (total > MAX_POINTS) {
    // every line keeps its ends; of the points between, every so-many-th
    const keep = Math.ceil(total / (MAX_POINTS - 2 * lines.length));
    lines = lines.map((line) => line.filter((_, i) => i === 0 || i === line.length - 1 || i % keep === 0));
  }
  const xs = lines.flat().map((p) => p[0]), ys = lines.flat().map((p) => p[1]);
  const [left, right, top, bottom] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
  const [width, height] = [right - left, bottom - top];
  if (!(width > 0) && !(height > 0)) return null;
  const paths = lines.map((line) => line.map(([x, y]) => [
    width > 0 ? r4((x - left) / width) : 0.5,
    height > 0 ? r4((y - top) / height) : 0.5,
  ]));
  const aspect = height > 0 && width > 0 ? width / height : width > 0 ? 50 : 0.05;
  return { paths, aspect: Math.min(50, Math.max(0.05, Math.round(aspect * 1000) / 1000)) };
}

/**
 * The lines of an SVG drawing, read with the loader the 3D viewer already
 * uses: every shape and path, with its transforms, as runs of points. Only in
 * the app (it needs the browser's parser).
 */
export async function svgPolylines(svgText) {
  const { SVGLoader } = await import("three/addons/loaders/SVGLoader.js");
  const data = new SVGLoader().parse(svgText);
  const lines = [];
  for (const path of data.paths) {
    for (const sub of path.subPaths) {
      const points = sub.getPoints(24).map((p) => [p.x, p.y]);
      if (points.length >= 2) lines.push(points);
    }
  }
  return lines;
}

/** A motif from the text of an SVG file; throws when it holds no lines. */
export async function motifFromSvg(svgText) {
  const motif = normalizeMotif(await svgPolylines(svgText));
  if (!motif) throw new Error("no-lines");
  return motif;
}

// ── DXF ─────────────────────────────────────────────────────────────

const TAU = 2 * Math.PI;

// An arc about `c` with radius `r` from angle `a0` over `sweep` (radians), in steps.
function arcPoints(c, r, a0, sweep) {
  const steps = Math.max(4, Math.min(96, Math.ceil(Math.abs(sweep) / (Math.PI / 24))));
  return Array.from({ length: steps + 1 }, (_, i) => {
    const a = a0 + (sweep * i) / steps;
    return [c[0] + r * Math.cos(a), c[1] + r * Math.sin(a)];
  });
}

// The stretch from `p` to `q` of a polyline with a bulge: an arc of 4·atan(bulge).
function bulgePoints(p, q, bulge) {
  const chord = Math.hypot(q[0] - p[0], q[1] - p[1]);
  if (!bulge || chord < 1e-9) return [q];
  const theta = 4 * Math.atan(bulge);
  const r = chord / (2 * Math.sin(Math.abs(theta) / 2));
  // the centre lies beside the middle of the chord, to the left for a positive bulge
  const d = (chord / 2) / Math.tan(theta / 2);
  const mid = [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2];
  const c = [mid[0] - (d * (q[1] - p[1])) / chord, mid[1] + (d * (q[0] - p[0])) / chord];
  return arcPoints(c, r, Math.atan2(p[1] - c[1], p[0] - c[0]), theta).slice(1);
}

// A polyline of vertices [x, y, bulge], closed or not, as a run of points.
function polylinePoints(vertices, closed) {
  if (vertices.length < 2) return [];
  const out = [[vertices[0][0], vertices[0][1]]];
  const last = closed ? vertices.length : vertices.length - 1;
  for (let i = 0; i < last; i++) {
    const p = vertices[i], q = vertices[(i + 1) % vertices.length];
    out.push(...bulgePoints(p, q, p[2] || 0));
  }
  return out;
}

// A point of a B-spline of `degree` over `knots` at `t` (de Boor).
function deBoor(control, knots, degree, t) {
  let k = degree;
  while (k < control.length - 1 && t >= knots[k + 1]) k++;
  const d = Array.from({ length: degree + 1 }, (_, j) => [...control[k - degree + j]]);
  for (let r = 1; r <= degree; r++) {
    for (let j = degree; j >= r; j--) {
      const i = k - degree + j;
      const span = knots[i + degree - r + 1] - knots[i];
      const a = span > 0 ? (t - knots[i]) / span : 0;
      d[j] = [(1 - a) * d[j - 1][0] + a * d[j][0], (1 - a) * d[j - 1][1] + a * d[j][1]];
    }
  }
  return d[degree];
}

function splinePoints(spline) {
  // fit points are on the curve: the drawing itself
  if (spline.fit.length >= 2) return spline.fit;
  const { control, knots, degree } = spline;
  if (control.length < 2) return [];
  if (!(degree >= 1) || control.length <= degree || knots.length !== control.length + degree + 1) return control;
  const [from, to] = [knots[degree], knots[control.length]];
  if (!(to > from)) return control;
  const steps = Math.min(240, control.length * 8);
  return Array.from({ length: steps + 1 }, (_, i) =>
    i === steps ? control[control.length - 1] : deBoor(control, knots, degree, from + ((to - from) * i) / steps));
}

/**
 * The lines of a DXF drawing (text form) as runs of points: lines, polylines
 * (with their bends), arcs, circles, ellipses and splines of the drawing
 * itself. What sits in a block (INSERT) is not read. DXF has its y upward; the
 * points come with y downward, as a motif is drawn.
 */
export function dxfPolylines(dxfText) {
  const rows = String(dxfText || "").split(/\r\n|\r|\n/);
  const pairs = [];
  for (let i = 0; i + 1 < rows.length; i += 2) {
    const code = Number.parseInt(rows[i], 10);
    if (Number.isFinite(code)) pairs.push([code, rows[i + 1].trim()]);
  }
  // the ENTITIES section, or the whole file where it has no sections
  let begin = 0, end = pairs.length;
  for (let i = 0; i + 1 < pairs.length; i++) {
    if (pairs[i][0] === 0 && pairs[i][1] === "SECTION" && pairs[i + 1][0] === 2 && pairs[i + 1][1] === "ENTITIES") {
      begin = i + 2;
      end = pairs.findIndex((p, j) => j >= begin && p[0] === 0 && p[1] === "ENDSEC");
      if (end < 0) end = pairs.length;
      break;
    }
  }
  const entities = [];
  for (let i = begin; i < end; i++) {
    if (pairs[i][0] === 0) entities.push({ type: pairs[i][1], data: [] });
    else if (entities.length) entities[entities.length - 1].data.push(pairs[i]);
  }
  const num = (text) => Number.parseFloat(text);
  const first = (data, code, fallback = NaN) => {
    const hit = data.find((p) => p[0] === code);
    return hit ? num(hit[1]) : fallback;
  };
  const lines = [];
  const push = (points) => {
    const clean = points.filter((p) => Number.isFinite(p[0]) && Number.isFinite(p[1])).map(([x, y]) => [x, -y]);
    if (clean.length >= 2) lines.push(clean);
  };
  let open = null; // a POLYLINE that waits for its VERTEX rows
  for (const { type, data } of entities) {
    if (type === "VERTEX" && open) {
      open.vertices.push([first(data, 10), first(data, 20), first(data, 42, 0)]);
      continue;
    }
    if (open) {
      push(polylinePoints(open.vertices, open.closed));
      open = null;
    }
    if (type === "LINE") {
      push([[first(data, 10), first(data, 20)], [first(data, 11), first(data, 21)]]);
    } else if (type === "LWPOLYLINE") {
      const vertices = [];
      for (const [code, text] of data) {
        if (code === 10) vertices.push([num(text), NaN, 0]);
        else if (code === 20 && vertices.length) vertices[vertices.length - 1][1] = num(text);
        else if (code === 42 && vertices.length) vertices[vertices.length - 1][2] = num(text);
      }
      push(polylinePoints(vertices, (first(data, 70, 0) & 1) === 1));
    } else if (type === "POLYLINE") {
      open = { vertices: [], closed: (first(data, 70, 0) & 1) === 1 };
    } else if (type === "CIRCLE") {
      push(arcPoints([first(data, 10), first(data, 20)], first(data, 40), 0, TAU));
    } else if (type === "ARC") {
      const [a0, a1] = [(first(data, 50, 0) * Math.PI) / 180, (first(data, 51, 360) * Math.PI) / 180];
      // an arc runs anticlockwise from its start to its end
      const sweep = ((((a1 - a0) % TAU) + TAU) % TAU) || TAU;
      push(arcPoints([first(data, 10), first(data, 20)], first(data, 40), a0, sweep));
    } else if (type === "ELLIPSE") {
      const c = [first(data, 10), first(data, 20)], major = [first(data, 11), first(data, 21)];
      const ratio = first(data, 40, 1), [t0, t1] = [first(data, 41, 0), first(data, 42, TAU)];
      const sweep = ((((t1 - t0) % TAU) + TAU) % TAU) || TAU;
      const steps = Math.max(8, Math.ceil(sweep / (Math.PI / 24)));
      push(Array.from({ length: steps + 1 }, (_, i) => {
        const t = t0 + (sweep * i) / steps;
        return [
          c[0] + major[0] * Math.cos(t) - major[1] * ratio * Math.sin(t),
          c[1] + major[1] * Math.cos(t) + major[0] * ratio * Math.sin(t),
        ];
      }));
    } else if (type === "SPLINE") {
      const spline = { control: [], fit: [], knots: [], degree: first(data, 71, 3) };
      for (const [code, text] of data) {
        if (code === 10) spline.control.push([num(text), NaN]);
        else if (code === 20 && spline.control.length) spline.control[spline.control.length - 1][1] = num(text);
        else if (code === 11) spline.fit.push([num(text), NaN]);
        else if (code === 21 && spline.fit.length) spline.fit[spline.fit.length - 1][1] = num(text);
        else if (code === 40) spline.knots.push(num(text));
      }
      push(splinePoints(spline));
    }
  }
  if (open) push(polylinePoints(open.vertices, open.closed));
  return lines;
}

/** A motif from the text of a DXF file; throws when it holds no lines. */
export function motifFromDxf(dxfText) {
  const motif = normalizeMotif(dxfPolylines(dxfText));
  if (!motif) throw new Error("no-lines");
  return motif;
}
