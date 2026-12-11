import test from "node:test";
import assert from "node:assert/strict";
import {
  MAX_ENTRIES, MAX_ENTRY_POINTS, addEntry, builtinElements, builtinMotifEntries, cleanEntry, elementEntry,
  mergeLibrary, motifEntry, parseLibrary, placeElement, removeEntry, serializeLibrary,
} from "./ornamentLibrary.js";
import { trimPartProblem } from "./trimParts.js";

const frame = { outerWidth: 1000, outerHeight: 1400, frameWidth: 67, material: { wood: "meranti" } };
const cross = { paths: [[[0, 0], [1, 1]], [[0, 1], [1, 0]]], aspect: 1 };
const cap = { kind: "cap", name: "Kap Tomsk", material: "eiken", widthMm: 1200, heightMm: 240, thicknessMm: 32, x: -100, y: -240, quantity: 1 };

test("the starter set: elements that can be made on a frame, and the built-in motifs", () => {
  const elements = builtinElements(frame);
  assert.ok(elements.length >= 4);
  for (const element of elements) {
    assert.equal(trimPartProblem({ ...element.part, x: 0, y: 0 }), null, element.id);
    assert.ok(element.builtin && element.id.startsWith("builtin-"));
    assert.ok(!("x" in element.part), "een element bewaart geen plaats");
  }
  assert.ok(elements.some((e) => e.carving?.technique === "cut_out"));
  assert.ok(builtinMotifEntries().every((m) => m.kind === "motif" && m.paths.length));
});

test("an element is placed where its kind belongs, in its own size, with its carving on it", () => {
  const kozijn = { frame, trimParts: [{ ...cap, name: "al aanwezig" }], carvings: [] };
  const entry = cleanEntry({ kind: "element", name: "Kap Tomsk", part: cap, carving: { ...cross, technique: "cut_out", depthMm: 32 } });
  const { trimParts, carvings } = placeElement(kozijn, entry);
  assert.equal(trimParts.length, 2);
  const placed = trimParts[1];
  assert.deepEqual([placed.widthMm, placed.heightMm, placed.material], [1200, 240, "eiken"]);
  assert.deepEqual([placed.x, placed.y], [-100, -240], "gecentreerd boven het kozijn");
  assert.equal(carvings.length, 1);
  assert.deepEqual([carvings[0].on, carvings[0].index, carvings[0].technique], ["trim", 1, "cut_out"]);
  // consoles keep their place under the sill, and a motif is not placed
  const [consoles] = builtinElements(frame).filter((e) => e.part.kind === "console");
  const under = placeElement({ frame }, consoles).trimParts[0];
  assert.deepEqual([under.x, under.y, under.quantity], [0, 1400, 2]);
  assert.equal(placeElement(kozijn, cleanEntry({ kind: "motif", ...cross })), null);
});

test("a part of a kozijn becomes an element with the carving that is on it", () => {
  const kozijn = { frame, trimParts: [cap], carvings: [{ on: "frame_top", ...cross }, { on: "trim", index: 0, name: "Kruis", ...cross }] };
  const entry = elementEntry(kozijn, 0);
  assert.deepEqual([entry.kind, entry.name, entry.part.kind, entry.carving.name], ["element", "Kap Tomsk", "cap", "Kruis"]);
  assert.ok(!("x" in entry.part) && !("index" in entry.carving));
  assert.equal(elementEntry(kozijn, 5), null);
  assert.equal(elementEntry({ frame, trimParts: [cap] }, 0).carving, undefined);
});

test("a carving becomes a motif; what is not an entry is not taken", () => {
  const motif = motifEntry({ name: "Kruis", technique: "cut_out", ...cross });
  assert.deepEqual([motif.kind, motif.name, motif.aspect], ["motif", "Kruis", 1]);
  assert.ok(!("technique" in motif));
  for (const bad of [
    null, "tekst", { kind: "motif", paths: [] }, { kind: "motif", paths: [[[0, 0], [2, 2]]], aspect: 1 },
    { kind: "motif", ...cross, aspect: 0 }, { kind: "element", part: { kind: "gargoyle" } },
    { kind: "element", part: { ...cap, widthMm: 0 } }, { kind: "other", ...cross },
  ]) {
    assert.equal(cleanEntry(bad), null, JSON.stringify(bad));
  }
  // nothing else comes along from a file
  const kept = cleanEntry({ kind: "motif", ...cross, name: "x".repeat(200), onclick: "alert(1)", id: "<script>" });
  assert.deepEqual(Object.keys(kept).sort(), ["aspect", "id", "kind", "name", "paths"]);
  assert.equal(kept.name.length, 60);
  assert.match(kept.id, /^own-/);
});

test("a motif that is very fine is thinned when it is kept", () => {
  const fine = { kind: "motif", aspect: 2, paths: [Array.from({ length: 5000 }, (_, i) => [i / 4999, 0.5 + 0.4 * Math.sin(i / 40)])] };
  const kept = cleanEntry(fine);
  assert.ok(kept.paths[0].length <= MAX_ENTRY_POINTS);
  assert.deepEqual([kept.paths[0][0][0], kept.paths[0].at(-1)[0]], [0, 1]);
});

test("the library takes entries up to its limit, keeps ids apart and lets go of one", () => {
  let library = addEntry([], { kind: "motif", id: "kruis", name: "Kruis", ...cross });
  library = addEntry(library, { kind: "motif", id: "kruis", name: "Nog een kruis", ...cross });
  assert.equal(library.length, 2);
  assert.notEqual(library[0].id, library[1].id);
  assert.equal(addEntry(library, { kind: "motif", paths: [] }), library, "geen entry: niets verandert");
  assert.deepEqual(removeEntry(library, "kruis").map((e) => e.name), ["Nog een kruis"]);
  let full = [];
  for (let i = 0; i < MAX_ENTRIES + 5; i++) full = addEntry(full, { kind: "motif", name: `m${i}`, ...cross });
  assert.equal(full.length, MAX_ENTRIES);
});

test("a library goes to a file and comes back; another file is refused", () => {
  const library = mergeLibrary([], [
    { kind: "motif", name: "Kruis", ...cross },
    { kind: "element", name: "Kap Tomsk", part: cap, carving: { ...cross, technique: "cut_out", depthMm: 32 } },
  ]);
  const back = parseLibrary(serializeLibrary(library));
  assert.deepEqual(back, library);
  assert.throws(() => parseLibrary("geen json"), /not-json/);
  assert.throws(() => parseLibrary('{"format":"iets anders","entries":[]}'), /not-a-library/);
  // a file with rubbish among its entries gives the good ones
  const mixed = JSON.stringify({ format: "ofs-ornament-library", version: 1, entries: [{ kind: "motif", ...cross }, { kind: "virus" }, 7] });
  assert.equal(parseLibrary(mixed).length, 1);
  // reading a file twice adds its entries twice, under ids of their own
  const twice = mergeLibrary(library, back);
  assert.equal(twice.length, 4);
  assert.equal(new Set(twice.map((e) => e.id)).size, 4);
});
