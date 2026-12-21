import test from "node:test";
import assert from "node:assert/strict";
import { BUILTIN_MOTIFS, MAX_PATHS, MAX_POINTS, builtinMotif, normalizeMotif } from "./carvingMotifs.js";

// What the backend asks of a motif (ofs-core carving.rs `check`).
function assertMotif(motif, name) {
  assert.ok(motif.paths.some((line) => line.length >= 2), `${name}: geen lijnen`);
  assert.ok(motif.paths.length <= MAX_PATHS, `${name}: te veel lijnen`);
  assert.ok(motif.paths.reduce((sum, line) => sum + line.length, 0) <= MAX_POINTS, `${name}: te veel punten`);
  for (const [x, y] of motif.paths.flat()) {
    assert.ok(Number.isFinite(x) && Number.isFinite(y) && x >= 0 && x <= 1 && y >= 0 && y <= 1, `${name}: [${x}, ${y}] buiten de tegel`);
  }
  assert.ok(motif.aspect >= 0.05 && motif.aspect <= 50, `${name}: verhouding ${motif.aspect}`);
}

test("the built-in motifs are motifs the backend takes, and are found by id", () => {
  assert.ok(BUILTIN_MOTIFS.length >= 4);
  for (const motif of BUILTIN_MOTIFS) assertMotif(motif, motif.id);
  assert.equal(builtinMotif("wave").aspect, 2);
  assert.equal(builtinMotif("gargoyle"), null);
  assert.equal(new Set(BUILTIN_MOTIFS.map((m) => m.id)).size, BUILTIN_MOTIFS.length, "elke id één keer");
});

test("a wave runs from one end of its tile to the other, so tiles join", () => {
  const [line] = builtinMotif("wave").paths;
  assert.deepEqual([line[0][0], line.at(-1)[0]], [0, 1]);
  assert.equal(line[0][1], line.at(-1)[1], "begin en eind op dezelfde hoogte");
});

test("normalizeMotif: a drawing anywhere, in any unit, is fitted to its own box", () => {
  const motif = normalizeMotif([[[100, 50], [300, 150]], [[100, 150], [300, 50]]]);
  assert.deepEqual(motif.paths, [[[0, 0], [1, 1]], [[0, 1], [1, 0]]]);
  assert.equal(motif.aspect, 2, "200 breed op 100 hoog");
  assertMotif(motif, "kruis");
});

test("normalizeMotif: nothing to carve gives null; a single straight line still carves", () => {
  assert.equal(normalizeMotif([]), null);
  assert.equal(normalizeMotif([[[1, 1]]]), null);
  assert.equal(normalizeMotif([[[5, 5], [5, 5]]]), null, "twee keer hetzelfde punt");
  assert.equal(normalizeMotif([[[0, NaN], [1, 1]]]), null);
  const lying = normalizeMotif([[[0, 7], [90, 7]]]);
  assert.deepEqual(lying.paths, [[[0, 0.5], [1, 0.5]]]);
  assertMotif(lying, "liggende lijn");
  assertMotif(normalizeMotif([[[3, 0], [3, 40]]]), "staande lijn");
});

test("normalizeMotif: a drawing that is too fine is thinned to the limits, ends kept", () => {
  const fine = Array.from({ length: 20000 }, (_, i) => [i, Math.sin(i / 50) * 100]);
  const motif = normalizeMotif([fine]);
  assertMotif(motif, "fijne lijn");
  assert.deepEqual([motif.paths[0][0][0], motif.paths[0].at(-1)[0]], [0, 1]);
  const many = Array.from({ length: 900 }, (_, i) => [[i, 0], [i, i + 1]]);
  const kept = normalizeMotif(many);
  assert.equal(kept.paths.length, MAX_PATHS, "de langste lijnen blijven");
  assertMotif(kept, "veel lijnen");
});

// A DXF drawing in text form, from group code and value pairs.
const dxf = (...pairs) => ["0", "SECTION", "2", "ENTITIES", ...pairs.flat().map(String), "0", "ENDSEC", "0", "EOF"].join("\r\n");
const near = (a, b, eps = 1e-6) => Math.abs(a - b) < eps;

test("dxfPolylines: lines, polylines, arcs and circles become runs of points, y downward (#17)", async () => {
  const { dxfPolylines } = await import("./carvingMotifs.js");
  const lines = dxfPolylines(dxf(
    [0, "LINE", 8, "0", 10, 0, 20, 0, 11, 100, 21, 50],
    [0, "LWPOLYLINE", 90, 3, 70, 1, 10, 0, 20, 0, 10, 10, 20, 0, 10, 10, 20, 10],
    [0, "ARC", 10, 0, 20, 0, 40, 10, 50, 0, 51, 90],
    [0, "CIRCLE", 10, 5, 20, 5, 40, 2],
    [0, "POLYLINE", 70, 0], [0, "VERTEX", 10, 1, 20, 1], [0, "VERTEX", 10, 2, 20, 3], [0, "SEQEND"],
  ));
  assert.equal(lines.length, 5);
  // the line, with its y turned over
  assert.deepEqual(lines[0], [[0, -0], [100, -50]]);
  // a closed polyline comes back to its first point
  assert.deepEqual(lines[1], [[0, -0], [10, -0], [10, -10], [0, -0]]);
  // a quarter arc from (10, 0) to (0, 10), every point on its circle
  const arc = lines[2];
  assert.ok(near(arc[0][0], 10) && near(arc[0][1], 0) && near(arc.at(-1)[0], 0) && near(arc.at(-1)[1], -10));
  assert.ok(arc.length > 4 && arc.every(([x, y]) => near(Math.hypot(x, y), 10)));
  // a circle closes
  const circle = lines[3];
  assert.ok(near(circle[0][0], circle.at(-1)[0]) && near(circle[0][1], circle.at(-1)[1]));
  assert.ok(circle.every(([x, y]) => near(Math.hypot(x - 5, y + 5), 2)));
  // an old-style polyline with its vertices
  assert.deepEqual(lines[4], [[1, -1], [2, -3]]);
});

test("dxfPolylines: a bulge bends a polyline, and a spline is walked along its curve (#17)", async () => {
  const { dxfPolylines } = await import("./carvingMotifs.js");
  // a bulge of 1 is a half circle: from (0, 0) to (10, 0) over the point (5, -5)
  const [half] = dxfPolylines(dxf([0, "LWPOLYLINE", 70, 0, 10, 0, 20, 0, 42, 1, 10, 10, 20, 0]));
  assert.ok(half.length > 8);
  assert.ok(half.every(([x, y]) => near(Math.hypot(x - 5, y), 5)), "on the circle about the middle of the chord");
  assert.ok(half.some(([x, y]) => near(x, 5, 1e-3) && near(y, 5, 1e-3)), "the bend lies to the right of the way it is walked");
  // a quadratic spline with a clamped knot vector is a parabola through its ends
  const [curve] = dxfPolylines(dxf([0, "SPLINE", 71, 2, 40, 0, 40, 0, 40, 0, 40, 1, 40, 1, 40, 1, 10, 0, 20, 0, 10, 5, 20, 10, 10, 10, 20, 0]));
  assert.ok(curve.length > 8);
  assert.deepEqual(curve[0], [0, -0]);
  assert.ok(near(curve.at(-1)[0], 10) && near(curve.at(-1)[1], 0));
  const top = curve.reduce((best, p) => (p[1] < best[1] ? p : best));
  assert.ok(near(top[0], 5, 0.5) && near(top[1], -5, 0.05), `the top of the parabola, not its control point: ${top}`);
  // fit points are the curve itself
  const [fitted] = dxfPolylines(dxf([0, "SPLINE", 71, 3, 11, 0, 21, 0, 11, 4, 21, 2, 11, 8, 21, 0]));
  assert.deepEqual(fitted, [[0, -0], [4, -2], [8, -0]]);
});

test("motifFromDxf: a drawing becomes a motif the backend takes; one without lines is refused (#17)", async () => {
  const { motifFromDxf, dxfPolylines } = await import("./carvingMotifs.js");
  const motif = motifFromDxf(dxf([0, "LINE", 10, 100, 20, 200, 11, 300, 21, 200], [0, "CIRCLE", 10, 200, 20, 250, 40, 50]));
  assertMotif(motif, "dxf");
  assert.equal(motif.aspect, 2, "200 wide over 100 high");
  // up in the drawing is up in the motif: the line under the circle lies at the bottom of the tile
  assert.deepEqual(motif.paths[0], [[0, 1], [1, 1]]);
  assert.throws(() => motifFromDxf(dxf([0, "TEXT", 1, "geen lijnen"])), /no-lines/);
  assert.throws(() => motifFromDxf(""), /no-lines/);
  // a file without sections is read as a list of entities; what sits in a block is not read
  assert.equal(dxfPolylines(["0", "LINE", "10", "0", "20", "0", "11", "1", "21", "1"].join("\n")).length, 1);
  assert.equal(dxfPolylines(dxf([0, "INSERT", 2, "ROZET", 10, 0, 20, 0])).length, 0);
});
