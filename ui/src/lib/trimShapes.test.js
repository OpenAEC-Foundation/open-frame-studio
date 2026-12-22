import test from "node:test";
import assert from "node:assert/strict";
import { TRIM_SHAPES, outlineFromMotif, shapeOf, trimShape } from "./trimShapes.js";

test("every shape fills its blank and is found back", () => {
  for (const id of TRIM_SHAPES) {
    const shape = trimShape(id);
    assert.equal(shapeOf(shape), id);
    if (id === "block") continue;
    for (const axis of [0, 1]) {
      const values = shape.map((p) => p[axis]);
      assert.ok(Math.min(...values) >= 0 && Math.min(...values) < 0.01, `${id} ${axis}`);
      assert.ok(Math.max(...values) <= 1 && Math.max(...values) > 0.99, `${id} ${axis}`);
    }
  }
  assert.equal(shapeOf([[0, 0], [1, 0], [0.4, 1]]), "own");
});

test("the outline of a drawing is its largest closed line, in its own box", () => {
  const box = (x0, y0, x1, y1) => [[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]];
  const found = outlineFromMotif({ aspect: 2, paths: [box(0.4, 0.4, 0.5, 0.5), box(0, 0, 0.5, 1), [[0, 0], [1, 1]]] });
  assert.deepEqual(found.outline, [[0, 0], [1, 0], [1, 1], [0, 1]]);
  assert.equal(found.aspect, 1);
  assert.equal(outlineFromMotif({ aspect: 1, paths: [[[0, 0], [1, 1]]] }), null);
});
