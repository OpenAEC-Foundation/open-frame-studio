import test from "node:test";
import assert from "node:assert/strict";
import { gridToLayout, layoutToRects } from "./layout.js";

test("existing arched transoms keep their elevation when converting a weighted grid", () => {
  const frame = { frameWidth: 67, outerHeight: 1500 };
  const grid = { columns: [{ size: 1066 }], rows: [{ size: 649.5 }, { size: 649.5 }] };
  const inner = { x: 67, y: 67, width: 1066, height: 1366 };
  const geometry = { curvedFrame: {}, hDividers: [{ x: 67, y: 833, width: 1066, height: 67 }] };
  const tree = gridToLayout({ grid, frame }, geometry);
  const drawing = layoutToRects(tree, inner, 67);
  assert.deepEqual(drawing.dividers[0].rect, geometry.hDividers[0]);
});

test("glazing bars go with the glass of a vak and are found for its cell rect (#17)", async () => {
  const { cellToVulling, roedenOf } = await import("./layout.js");
  const bars = { pattern: "grid", vertical: 1, horizontal: 2, widthMm: 22 };
  // grid → free layout: the bars stay on glass, a window and a door, not on a panel
  assert.deepEqual(cellToVulling({ panelType: "fixed_glass", roeden: bars }).roeden, bars);
  assert.deepEqual(cellToVulling({ panelType: "turn_tilt", roeden: bars }).roeden, bars);
  assert.deepEqual(cellToVulling({ panelType: "door", roeden: bars }).roeden, bars);
  assert.equal(cellToVulling({ panelType: "panel", roeden: bars }).roeden, undefined);
  assert.equal("roeden" in cellToVulling({ panelType: "fixed_glass" }), false);
  // the grid: the cell's bars
  const grid = { cells: [{ roeden: bars }, {}] };
  assert.deepEqual(roedenOf(grid, { cellIndex: 0 }), bars);
  assert.equal(roedenOf(grid, { cellIndex: 1 }), null);
  // the free layout: the vak's own bars; the cells say nothing where they are not the vakken
  const leaf = (vulling) => ({ kind: "leaf", vulling });
  const tree = { kind: "split", direction: "row", children: [{ size: 1, node: leaf({ type: "glas", roeden: bars }) }, { size: 1, node: leaf({ type: "glas" }) }, { size: 1, node: leaf({ type: "glas" }) }] };
  const free = { layout: tree, cells: [{ roeden: { ...bars, vertical: 5 } }] };
  assert.deepEqual(roedenOf(free, { cellIndex: 0, vulling: { type: "glas", roeden: bars } }), bars);
  assert.equal(roedenOf(free, { cellIndex: 0, vulling: { type: "glas" } }), null);
  assert.equal(roedenOf(null, { cellIndex: 0 }), null);
});
