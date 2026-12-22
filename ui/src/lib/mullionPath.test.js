import test from "node:test";
import assert from "node:assert/strict";
import { addPoint, dayLevels, movePoint, mullionPoints, previewPath, removePoint, toCanvas } from "./mullionPath.js";

const geometry = { innerRect: { x: 67, y: 67, width: 866, height: 1866 }, vDividers: [{ x: 466.5, y: 67, width: 67, height: 1866 }] };
const kozijn = { grid: { columns: [{ size: 400 }, { size: 400 }] } };

test("a straight mullion starts with five points on its own line", () => {
  assert.deepEqual(mullionPoints(kozijn, geometry, 0), [[0, 0], [0, 0.25], [0, 0.5], [0, 0.75], [0, 1]]);
  assert.deepEqual(toCanvas(geometry, 0, [[0, 0], [20, 1]]), [[500, 67], [520, 1933]]);
});

test("a drawn mullion gives its own points, a zweepslag those of its S", () => {
  const drawn = { grid: { columns: [{ size: 400 }, { size: 400, path: [[0, 0], [30, 0.5], [0, 1]] }] } };
  assert.deepEqual(mullionPoints(drawn, geometry, 0), [[0, 0], [30, 0.5], [0, 1]]);
  const line = [{ kind: "line", from: [500, 67], to: [540, 1000] }, { kind: "line", from: [540, 1000], to: [500, 1933] }];
  assert.deepEqual(mullionPoints(kozijn, { ...geometry, mullionLines: [{ segments: line }] }, 0).map(p => p[0]), [0, 20, 40, 20, 0]);
});

test("under an arch the height is that of the day at the mullion", () => {
  const day = { segments: [
    { kind: "arc", center: [500, 500], radius: 433, startAngle: -Math.PI, sweepAngle: Math.PI, from: [67, 500], to: [933, 500] },
    { kind: "line", from: [933, 500], to: [933, 1933] }, { kind: "line", from: [933, 1933], to: [67, 1933] }, { kind: "line", from: [67, 1933], to: [67, 500] }] };
  const [top, sill] = dayLevels({ ...geometry, curvedFrame: { day } }, 500);
  assert.ok(Math.abs(top - 67) < 0.1 && Math.abs(sill - 1933) < 1e-9);
});

test("a dragged point keeps its order and the ends stay on the head and the sill", () => {
  const points = [[0, 0], [0, 0.5], [0, 1]];
  assert.deepEqual(movePoint(geometry, 0, points, 1, [540, 1000])[1], [40, 0.5]);
  assert.deepEqual(movePoint(geometry, 0, points, 0, [480, 900])[0], [-20, 0]);
  assert.ok(movePoint(geometry, 0, points, 1, [500, 5000])[1][1] < 1);
  assert.deepEqual(addPoint(points, 0), [[0, 0], [0, 0.25], [0, 0.5], [0, 1]]);
  assert.deepEqual(removePoint(points, 1), [[0, 0], [0, 1]]);
  assert.equal(removePoint(points, 0), points);
  assert.match(previewPath([[0, 0], [10, 50], [0, 100]]), /^M0,0 C/);
});
