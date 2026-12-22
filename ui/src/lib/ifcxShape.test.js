import test from "node:test";
import assert from "node:assert/strict";
import { insetShape } from "./ifcxShape.js";
import { frameMeasure } from "./ifcxOpenings.js";

test("an arch in an arched hole has the same centre", () => {
  // half a circle stays half a circle
  const half = insetShape({ shape: { shapeType: "arched", archHeight: 600 }, width: 1200, height: 2000 }, 10);
  assert.deepEqual([half.shape.archHeight, half.width, half.height, half.x, half.z], [590, 1180, 1980, 10, 10]);
  const flat = insetShape({ shape: { shapeType: "arched", archHeight: 200 }, width: 1200, height: 2000 }, 10);
  // radius 1000 with its centre 800 under the springing: 990 at 590 from the middle
  assert.equal(flat.shape.archHeight, Math.round((990 - Math.sqrt(990 ** 2 - 590 ** 2)) * 10) / 10);
});

test("every side of a gable stays the same distance away", () => {
  const points = [[0, 1800], [1200, 1800], [1200, 600], [600, 0], [0, 600]];
  for (const list of [points, points.toReversed()]) {
    const m = insetShape({ shape: { shapeType: "polygon", polygonPoints: list }, width: 1200, height: 1800 }, 10);
    // the top of a corner of 90 degrees lies the root of 2 times as far down
    assert.deepEqual([m.width, m.height, m.x, m.z], [1180, 1776, 10, 10]);
    const top = m.shape.polygonPoints.find((p) => p[1] === 0);
    assert.equal(top[0], 590);
  }
});

test("a frame in a hole gets the smaller shape, a window its own", () => {
  const fit = { width: 1200, height: 1800, depth: 300, opening: true, note: "", shape: { shapeType: "polygon", polygonPoints: [[0, 1800], [1200, 1800], [600, 0]] }, parts: [], cells: [] };
  const hole = frameMeasure(fit, { gap: 10, reveal: 0 });
  assert.ok(hole.width < 1180 && hole.height < 1780 && hole.offset[0] > 10 && hole.offset[2] === 10);
  const own = frameMeasure({ ...fit, opening: false }, { gap: 10 }, { kind: "Raam", name: "" });
  assert.deepEqual([own.width, own.height, own.shape, own.offset[0]], [1200, 1800, fit.shape, 0]);
  assert.match(frameMeasure({ ...fit, shape: null, shapeKnown: false }).note, /Vorm niet herkend/);
  assert.notEqual(own.signature, frameMeasure({ ...fit, shape: null, opening: false }, {}, { kind: "Raam", name: "" }).signature);
});

test("frames that only differ in colour are no one mark", () => {
  const fit = { width: 1000, height: 1200, depth: 114, opening: false, note: "", shape: null, parts: [], cells: [] };
  const of = (outside) => frameMeasure({ ...fit, colors: { outside } }, {}, { kind: "Raam", name: "" });
  assert.equal(of("RAL7016").colors.outside, "RAL7016");
  assert.notEqual(of("RAL7016").signature, of("RAL9010").signature);
});
