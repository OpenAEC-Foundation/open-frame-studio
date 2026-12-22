import test from "node:test";
import assert from "node:assert/strict";
import { insetPolygon, isConcave } from "../components/viewer3d/curvedMesh.js";

const area = p => Math.abs(p.reduce((s, a, i) => { const b = p[(i+1)%p.length]; return s + a[0]*b[1]-b[0]*a[1]; }, 0)) / 2;
// a light whose right side bends inward, as beside an S-bent mullion
const light = [[0,0],[500,0],...Array.from({ length: 19 }, (_, i) => {
  const t = (i+1)/20; return [500-80*Math.sin(Math.PI*t), 1000*t];
}),[500,1000],[0,1000]];

test("an inward bend is recognised, a rectangle and an arch are not", () => {
  assert.equal(isConcave(light), true);
  assert.equal(isConcave([...light].reverse()), true);
  assert.equal(isConcave([[0,0],[500,0],[500,1000],[0,1000]]), false);
  const arch = Array.from({ length: 40 }, (_, i) => [Math.cos(Math.PI*i/39)*300, -Math.sin(Math.PI*i/39)*300]);
  assert.equal(isConcave([...arch, [-300,500], [300,500]]), false);
});

test("the offset of a bent light keeps the bend", () => {
  for (const loop of [light, [...light].reverse()]) {
    const inner = insetPolygon(loop, 10), outer = insetPolygon(loop, -10);
    assert.equal(inner.length, loop.length);
    assert.ok(area(inner) < area(loop) && area(loop) < area(outer));
    const waist = Math.max(...inner.filter(p => Math.abs(p[1]-500) < 30).map(p => p[0]));
    assert.ok(Math.abs(waist - 410) < 0.5, `waist at ${waist}`);
  }
});
