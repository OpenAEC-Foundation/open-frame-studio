import test from "node:test";
import assert from "node:assert/strict";
import { curtainRows, frameMeasure, frameMeasures, sceneParts } from "./ifcxOpenings.js";

test("a frame in a hole leaves room all round and stands behind the outside of the wall", () => {
  const m = frameMeasure({ width: 1200, height: 1500, depth: 330, opening: true, note: "Let op" }, { gap: 10, reveal: 70 });
  assert.deepEqual([m.width, m.height, m.depth, m.offset, m.note], [1180, 1480, 114, [10, 184, 10], "Let op"]);
});

test("a window or door keeps its own size and place", () => {
  const door = { width: 965, height: 2358, depth: 90, opening: false, note: "" };
  const m = frameMeasures([{ guid: "a", kind: "Deur" }, { guid: "b", kind: "Deur" }], { a: door, b: { ...door, depth: null } }, { gap: 10, reveal: 70 });
  assert.deepEqual([m.a.width, m.a.height, m.a.depth, m.a.offset], [965, 2358, 90, [0, 90, 0]]);
  assert.deepEqual([m.b.depth, m.b.offset], [114, [0, 114, 0]]);
});

test("frames that differ only in their ornaments do not become one mark", () => {
  const frame = (name) => ({ ornament: { motifs: [{ kind: name }] } });
  const fit = (f) => ({ width: 900, height: 1200, depth: 114, opening: false, note: "", colors: {}, frame: f });
  const [a, b, c] = ["x", "x", "y"].map((n) => frameMeasure(fit(frame(n))));
  assert.deepEqual(a.frame, frame("x"));
  assert.ok(a.signature === b.signature && a.signature !== c.signature);
});

test("a curtain wall is a row that can be found and chosen", () => {
  assert.deepEqual(curtainRows(undefined), []);
  const [w] = curtainRows([{ guid: "g", name: "Winkelpui", mark: "VG01", level: "Kozijnen", overallWidth: 18000.4, overallHeight: 3600, panels: [{}, {}] }]);
  assert.deepEqual([w.curtain, w.guid, w.tag, w.width, w.height, w.panels], [true, "g", "VG01", 18000, 3600, 2]);
});

test("the viewer gets typed arrays", () => {
  const [p] = sceneParts([{ guid: "g", xyz: [0, 1, 2], idx: [0, 0, 0] }]);
  assert.ok(p.xyz instanceof Float32Array && p.idx instanceof Uint32Array && p.guid === "g");
});
