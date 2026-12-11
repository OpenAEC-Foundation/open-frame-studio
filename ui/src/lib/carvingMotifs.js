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
