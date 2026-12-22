import test from "node:test";
import assert from "node:assert/strict";
import { vullingSymbols } from "./vullingSymbols.js";
import { cellFits, hingeSide } from "./glazingFit.js";

test("a folding door draws each leaf, hinged in turn", () => {
  const box = { x: 0, y: 0, width: 2600, height: 2200 };
  const v = { type: "deur", doorKind: "vouw" };
  assert.equal(vullingSymbols(v, box).length, 3);
  const drawn = vullingSymbols({ ...v, leaves: 4 }, box).map((s) => s.d.match(/^M([\d.]+),[\d.]+ L([\d.]+)/).slice(1).map(Number));
  assert.deepEqual(drawn.map(([base, tip]) => base < tip), [true, false, true, false]);
  assert.equal(cellFits({ fit: 1, secondFit: 2, moreFits: [3, 4] }).length, 4);
});

test("the hinge side is the chosen one, else the stored one, else left", () => {
  const k = (hinge, openingDirection) => ({ studio: { cells: { 0: { hinge } } }, cells: [{ openingDirection }] });
  assert.equal(hingeSide(k("right", "left"), 0), "right");
  assert.equal(hingeSide(k(undefined, "right"), 0), "right");
  assert.equal(hingeSide(k(undefined, "inward"), 0), "left");
});
