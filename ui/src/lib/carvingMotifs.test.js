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
