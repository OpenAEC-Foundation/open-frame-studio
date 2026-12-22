// The outline an ornamental part is sawn to, in shares of its blank (0..1,
// y down). No outline means the whole blank.

const r4 = (v) => Math.round(v * 1e4) / 1e4;
const run = (n, at) => Array.from({ length: n + 1 }, (_, i) => at(i / n));
/** The blank under a head that `y(u)` draws from left to right. */
const under = (y) => [[0, 1], ...run(48, (t) => [t, y(t)]), [1, 1]];

// the side of a console, wide at the top and S-bent to a narrow foot
const console_ = (() => {
  const half = (v) => (v < 0.12 ? 0.5 : v > 0.86 ? 0.24 : 0.37 + 0.13 * Math.cos((Math.PI * (v - 0.12)) / 0.74));
  const right = run(40, (v) => [0.5 + half(v * 0.9), v * 0.9]);
  const foot = run(12, (t) => [0.5 + 0.24 * Math.cos(Math.PI * t), 0.9 + 0.1 * Math.sin(Math.PI * t)]).slice(1, -1);
  return [...right, ...foot, ...right.map(([x, y]) => [1 - x, y]).reverse()];
})();

const ogee = (t) => {
  const u = Math.abs(2 * t - 1);
  return 0.6 * (u <= 0.4 ? 0.5 * Math.sqrt(1 - (1 - u / 0.4) ** 2) : 1 - 0.5 * Math.sqrt(1 - ((u - 0.4) / 0.6) ** 2));
};

const SHAPES = {
  block: [],
  arch: under((t) => 0.6 * (1 - Math.sin(Math.PI * t))),
  gable: [[0, 1], [0, 0.6], [0.5, 0], [1, 0.6], [1, 1]],
  ogee: under(ogee),
  console: console_,
  disc: run(48, (t) => [0.5 + 0.5 * Math.cos(2 * Math.PI * t), 0.5 + 0.5 * Math.sin(2 * Math.PI * t)]).slice(0, -1),
  scallop: [[1, 0], [0, 0], ...run(60, (t) => [t, 0.65 + 0.35 * Math.abs(Math.sin(5 * Math.PI * t))])],
};
for (const id of Object.keys(SHAPES)) SHAPES[id] = SHAPES[id].map((p) => p.map(r4));

export const TRIM_SHAPES = Object.keys(SHAPES);
export const trimShape = (id) => (SHAPES[id] || []).map((p) => [...p]);

/** Which of the shapes an outline is; `own` when it is none of them. */
export function shapeOf(outline) {
  if (!outline?.length) return "block";
  const text = JSON.stringify(outline);
  return TRIM_SHAPES.find((id) => id !== "block" && JSON.stringify(SHAPES[id]) === text) || "own";
}

const area = (line) => Math.abs(line.reduce((sum, a, i) => {
  const b = line[(i + 1) % line.length];
  return sum + a[0] * b[1] - a[1] * b[0];
}, 0)) / 2;

/**
 * The outline in a drawing: its largest closed line, fitted to its own box,
 * with how much wider than high it is. `null` when no line is closed.
 */
export function outlineFromMotif(motif) {
  const { paths = [], aspect = 1 } = motif || {};
  const real = paths.map((line) => line.map(([x, y]) => [x * aspect, y]));
  const closed = real.filter((line) => line.length > 3 && Math.hypot(line[0][0] - line.at(-1)[0], line[0][1] - line.at(-1)[1]) < 0.002 * Math.max(1, aspect));
  if (!closed.length) return null;
  let line = closed.reduce((a, b) => (area(b) > area(a) ? b : a)).slice(0, -1);
  if (line.length > 1500) line = line.filter((_, i) => i % Math.ceil(line.length / 1500) === 0);
  const xs = line.map((p) => p[0]), ys = line.map((p) => p[1]);
  const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
  if (!(x1 - x0 > 1e-6 && y1 - y0 > 1e-6)) return null;
  return { outline: line.map(([x, y]) => [r4((x - x0) / (x1 - x0)), r4((y - y0) / (y1 - y0))]), aspect: (x1 - x0) / (y1 - y0) };
}
