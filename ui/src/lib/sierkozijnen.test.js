import test from "node:test";
import assert from "node:assert/strict";
import { historicalForms, historicalContour } from "./historicalContours.js";
import { historicalHead, ornamentPaths } from "./ornamentDesign.js";
import { panelDetailPaths } from "./panelDetail.js";

const frame = { outerWidth: 1200, outerHeight: 1800 };

// What the properties panel asks of a contour it accepts from the user.
function assertContour(points, name) {
  assert.ok(points.length >= 3 && points.length <= 100, `${name}: ${points.length} punten`);
  for (const [x, y] of points) {
    assert.ok(Number.isFinite(x) && Number.isFinite(y), `${name}: geen getal`);
    assert.ok(x >= 0 && x <= frame.outerWidth && y >= 0 && y <= frame.outerHeight, `${name}: [${x}, ${y}] buiten het kozijn`);
  }
}

test("historicalContour: every listed form fits the frame and reaches its full width", () => {
  assert.equal(historicalForms.length, 6);
  for (const [kind] of historicalForms) {
    const points = historicalContour(kind, frame);
    assertContour(points, kind);
    const xs = points.map((p) => p[0]);
    // a sampled arc may miss its outermost point by a fraction of a millimetre
    assert.ok(Math.min(...xs) < 1, `${kind}: begint niet links`);
    assert.ok(Math.max(...xs) > frame.outerWidth - 1, `${kind}: reikt niet tot rechts`);
    assert.equal(Math.max(...points.map((p) => p[1])), frame.outerHeight, `${kind}: staat niet op de dorpel`);
  }
});

test("historicalContour: left and right side lights mirror each other", () => {
  const key = (x, y) => `${x.toFixed(1)},${y.toFixed(1)}`;
  const left = historicalContour("left", frame).map(([x, y]) => key(frame.outerWidth - x, y));
  const right = new Set(historicalContour("right", frame).map(([x, y]) => key(x, y)));
  for (const point of left) assert.ok(right.has(point), `${point} ontbreekt in het gespiegelde zijlicht`);
});

test("historicalHead: the whiplash head touches the top, stands on the sill and mirrors", () => {
  const head = historicalHead(frame);
  assertContour(head, "zweepslag");
  assert.deepEqual(head.slice(0, 2), [[0, 1800], [1200, 1800]]);
  assert.equal(Math.min(...head.slice(2).map((p) => p[1])), 0, "de kop raakt de bovenkant");
  const mirrored = historicalHead(frame, true);
  assertContour(mirrored, "gespiegeld");
  // the same heights, read from the other side
  const heights = (points) => points.slice(2).map((p) => p[1]);
  assert.deepEqual(heights(mirrored), heights(head).reverse());
  assert.notDeepEqual(heights(mirrored), heights(head), "de kop is niet symmetrisch");
});

test("ornamentPaths: each built-in ornament draws, an unknown one draws nothing", () => {
  for (const kind of ["iris", "scrollwork", "foliate", "rosette", "quatrefoil"]) {
    const paths = ornamentPaths({ kind });
    assert.ok(paths.length > 0, `${kind} tekent niets`);
  }
  assert.deepEqual(ornamentPaths({ kind: "onbekend" }), []);
});

test("ornamentPaths: a drawn ornament is its strokes, centred on a 100-unit box", () => {
  assert.deepEqual(ornamentPaths({ kind: "drawn" }), []);
  const drawn = ornamentPaths({ kind: "drawn", strokes: [[[0, 0], [1, 1]], [[0.5, 0.5]]] });
  assert.equal(drawn.length, 1, "een lijn van één punt is geen lijn");
  assert.ok(JSON.stringify(drawn[0]).includes("M-50 -50 L50 50"));
});

test("panelDetailPaths: a plain panel without divisions draws nothing", () => {
  const rect = { x: 100, y: 200, width: 600, height: 900 };
  assert.deepEqual(panelDetailPaths(rect, null), []);
  assert.deepEqual(panelDetailPaths(rect, { relief: "plain", horizontalDivisions: 0, verticalDivisions: 0, ornament: "none" }), []);
});

test("panelDetailPaths: relief, divisions, ornament and own lines each add their lines", () => {
  const rect = { x: 100, y: 200, width: 600, height: 900 };
  const count = (composition) => panelDetailPaths(rect, composition).length;
  assert.equal(count({ relief: "raised" }), 2, "twee kaders");
  assert.equal(count({ horizontalDivisions: 2, verticalDivisions: 1 }), 3);
  assert.equal(count({ horizontalDivisions: 9 }), 4, "nooit meer dan vier verdelingen");
  assert.equal(count({ ornament: "rosette" }), 1);
  assert.equal(count({ ornament: "fanlight" }), 6, "vijf stralen en een boog");
  assert.equal(count({ ornament: "art_nouveau" }), 1);
  // own lines are stored 0..1 and land inside the panel
  const [own] = panelDetailPaths(rect, { strokes: [[[0, 0], [1, 1]], [[0.2, 0.2]]] });
  assert.equal(own.d, "M100 200 L700 1100");
});
