import test from "node:test";
import assert from "node:assert/strict";
import { choose, dragged, drawing, limits, openingPath, typed, widen, widestGap } from "./facade.js";

const wall = () => ({
  overallWidth: 6000, overallHeight: 3600, mullionWidth: 50, transomWidth: 50,
  mullions: [1500, 3000, 4500].map((xPosition) => ({ xPosition })),
  transoms: [1200, 2400].map((yPosition) => ({ yPosition })),
  panels: [0, 1, 2].flatMap((row) => [0, 1, 2, 3].map((col) => ({ col, row, panelType: "glass" }))),
});

test("the drawing has the daylight of the core, counted down from the top", () => {
  const d = drawing(wall());
  // as test_grid_zones in ofs-core/src/vliesgevel/core.rs: (50, 1475) and (50, 1175)
  assert.deepEqual({ ...d.cells[0], panel: 0 }, { panel: 0, x: 50, y: 3600 - 1175, width: 1425, height: 1125 });
  assert.deepEqual(d.columns.map(([a, b]) => b - a), [1500, 1500, 1500, 1500]);
  assert.equal(d.mullions.length, 5);
  assert.equal(d.transoms.length, 4 * 4);
});

test("a dragged line takes its cells along and stops at the next one", () => {
  const vg = wall();
  const reach = limits(vg, "mullion", 0);
  assert.deepEqual(reach, [125, 2900]);
  assert.equal(dragged(1733, reach), 1730);
  assert.equal(dragged(1733, reach, 1), 1733);
  assert.equal(dragged(9999, reach), 2900);
  const d = drawing(vg, { axis: "mullion", index: 0, to: 1730 });
  assert.deepEqual([d.cells[0].width, d.cells[1].width], [1655, 1220]);
  assert.equal(vg.mullions[0].xPosition, 1500);
});

test("a new line comes in the chosen cell, or in the widest bay", () => {
  const vg = wall();
  assert.equal(widestGap(vg, "mullion", 2), 3750);
  vg.mullions[2].xPosition = 4000;
  assert.equal(widestGap(vg, "mullion"), 5000);
});

test("cells are chosen one by one, as a block, or by the row", () => {
  const a = { col: 0, row: 0 }, b = { col: 1, row: 1 };
  assert.deepEqual(choose([a], b), [b]);
  assert.deepEqual(choose([a], b, { toggle: true }), [a, b]);
  assert.deepEqual(choose([a, b], a, { toggle: true }), [b]);
  assert.equal(choose([a], b, { block: true }).length, 4);
  assert.equal(widen(wall(), [b], "row").length, 4);
  assert.equal(widen(wall(), [b], "col").length, 3);
});

test("the opening symbol has its base on the hinge side", () => {
  const rect = { x: 0, y: 0, width: 10, height: 20 };
  assert.equal(openingPath(rect, "left"), "M0,0 L10,10 L0,20");
  assert.equal(openingPath(rect, "right"), "M10,0 L0,10 L10,20");
  assert.equal(typed("1250,5"), 1250.5);
});
