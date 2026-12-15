import test from "node:test";
import assert from "node:assert/strict";
import {
  DAG_TEMPLATES, MEMBER_PRESETS, MUUR_TEMPLATES, asFree, composeMember, defaultFigure, figurePoints, rebateOf, roundedOutline,
} from "./sponningFiguur.js";

const xy = (vertices) => vertices.map((v) => [v.x, v.y]);
const area = (points) => Math.abs(points.reduce((sum, [x, y], i) => {
  const [nx, ny] = points[(i + 1) % points.length];
  return sum + x * ny - nx * y;
}, 0)) / 2;

test("a stijl is a rebate on the daylight side and a flat wall side", () => {
  const section = composeMember({ width: 67, depth: 114, ...MEMBER_PRESETS.stijl, corner: 0 });
  // the same outline the library draws for 67 x 114 with BI 17 x 51
  assert.deepEqual(xy(section), [[0, 0], [0, 114], [50, 114], [50, 63], [67, 63], [67, 0]]);
  // the inner corner of the rebate is R2, as the sheets round it
  assert.equal(section.find((v) => v.x === 50 && v.y === 63).radius, 2);
  assert.deepEqual(rebateOf(MEMBER_PRESETS.stijl.dag), { width: 51, depth: 17, position: "binnen", sponningType: "binnensponning" });
});

test("the four outer corners are R3 unless a figure says otherwise", () => {
  const section = composeMember({ width: 67, depth: 114, ...MEMBER_PRESETS.stijl });
  const corners = section.filter((v) => (v.x === 0 || v.x === 67 || v.x === 50) && (v.y === 0 || v.y === 114));
  assert.deepEqual(corners.map((v) => v.radius), [3, 3, 3, 3]);
});

test("a rebate from the outside, and a fore-rebate before it", () => {
  const outside = figurePoints("dag", { template: "sponning", params: { kant: "buiten", diep: 17, breed: 67 } }, 114);
  assert.deepEqual(outside.map((p) => [p.y, p.d]), [[0, 17], [67, 17], [67, 0], [114, 0]]);
  const double = figurePoints("dag", { template: "dubbel", params: { kant: "buiten", diep: 17, breed: 67, diep2: 22, breed2: 19 } }, 114);
  assert.deepEqual(double.map((p) => [p.y, p.d]), [[0, 22], [19, 22], [19, 17], [67, 17], [67, 0], [114, 0]]);
});

test("a head has a waterhol with a sloped flank near the outside face", () => {
  const head = figurePoints("dag", defaultFigure("dag", "bovendorpel"), 114);
  // 5 from the face, down 6 over 4, a bottom of 10, and back up
  assert.deepEqual(head.slice(0, 5).map((p) => [p.y, p.d]), [[0, 0], [5, 0], [9, 6], [19, 6], [19, 0]]);
  assert.deepEqual(head.slice(-2).map((p) => [p.y, p.d]), [[63, 17], [114, 17]]);
});

test("a sill falls 10 degrees to the outside, with an upstand and a flat part inside", () => {
  const sill = figurePoints("dag", defaultFigure("dag", "onderdorpel"), 114);
  const [nose, foot, top, inside] = sill;
  assert.deepEqual([foot.y, foot.d, top.d, inside.y], [69, 17, 0, 114]);
  const degrees = (Math.atan2(nose.d - foot.d, foot.y - nose.y) * 180) / Math.PI;
  assert.ok(Math.abs(degrees - 10) < 0.05, `${degrees}`);
});

test("the wall side: kalksponning, renovatie, groef, waterslag", () => {
  const line = (template, params) => figurePoints("muur", { template, params }, 114).map((p) => [p.y, p.d]);
  assert.deepEqual(line("kalksponning", {}), [[0, 0], [20, 0], [20, 10], [94, 10], [94, 0], [114, 0]]);
  assert.deepEqual(line("renovatie", {}), [[0, 0], [30, 0], [30, 13], [114, 13]]);
  assert.deepEqual(line("renovatie", { kant: "achter", diep: 10, lip: 20 }), [[0, 10], [94, 10], [94, 0], [114, 0]]);
  assert.deepEqual(line("groef", {}), [[0, 0], [24, 0], [24, 10], [39, 10], [39, 0], [114, 0]]);
  assert.deepEqual(line("groef", { kant: "achter", uit: 18 }), [[0, 0], [81, 0], [81, 10], [96, 10], [96, 0], [114, 0]]);
  // the cut for the waterslag: 14 deep over 8, from 14 mm, then 45 long
  assert.deepEqual(line("waterslag", {}), [[0, 0], [14, 0], [22, 14], [67, 14], [67, 0], [114, 0]]);
  assert.deepEqual(line("vlak", {}), [[0, 0], [114, 0]]);
});

test("every template gives a section that closes and loses timber, never gains it", () => {
  for (const dag of DAG_TEMPLATES.filter((t) => t !== "vrij")) {
    for (const muur of MUUR_TEMPLATES.filter((t) => t !== "vrij")) {
      const section = composeMember({ width: 67, depth: 114, dag: defaultFigure("dag", dag), muur: defaultFigure("muur", muur) });
      const points = xy(section);
      assert.ok(points.length >= 4, `${dag}/${muur}`);
      assert.ok(points.every(([x, y]) => x >= 0 && x <= 67 && y >= 0 && y <= 114), `${dag}/${muur}`);
      assert.ok(area(points) <= 67 * 114 && area(points) > 67 * 114 * 0.4, `${dag}/${muur}: ${area(points)}`);
      assert.ok(area(roundedOutline(section)) <= area(points) + 1e-6, `${dag}/${muur} rounded`);
    }
  }
});

test("free points: typed in any order, closed to both faces, kept within the timber", () => {
  const free = { template: "vrij", points: [{ y: 60, d: 12 }, { y: 20, d: 0 }, { y: 20, d: 12, r: 1 }, { y: 60, d: 500 }] };
  const points = figurePoints("muur", free, 114, 66);
  assert.deepEqual(points.map((p) => [p.y, p.d]), [[0, 0], [20, 0], [20, 12], [60, 12], [60, 66], [114, 66]]);
  // a template becomes free points to go on by hand
  const fromTemplate = asFree("muur", defaultFigure("muur", "kalksponning"), 114);
  assert.equal(fromTemplate.template, "vrij");
  assert.equal(fromTemplate.points.length, 6);
  assert.deepEqual(figurePoints("dag", { template: "vrij" }, 90).map((p) => [p.y, p.d]), [[0, 0], [90, 0]]);
  // two figures that would meet leave timber between them
  const thin = composeMember({
    width: 40, depth: 114, corner: 0,
    dag: { template: "sponning", params: { diep: 30, breed: 51 } },
    muur: { template: "renovatie", params: { kant: "voor", diep: 30, lip: 30 } },
  });
  assert.ok(thin.every((v) => v.x >= 0 && v.x <= 40));
  const dayAt = Math.min(...thin.filter((v) => v.y === 114).map((v) => v.x));
  const wallAt = Math.max(...thin.filter((v) => v.y === 114).map((v) => v.x));
  assert.ok(wallAt - dayAt >= 1 || wallAt > dayAt, `${dayAt} ${wallAt}`);
});

test("roundedOutline: a rounded corner is a true arc, tangent to both edges", () => {
  const square = [{ x: 0, y: 0, radius: 3 }, { x: 20, y: 0 }, { x: 20, y: 20 }, { x: 0, y: 20 }];
  const outline = roundedOutline(square);
  const arc = outline.filter(([x, y]) => x <= 3 && y <= 3);
  assert.deepEqual(arc[0], [0, 3]);
  assert.deepEqual(arc[arc.length - 1], [3, 0]);
  for (const [x, y] of arc) assert.ok(Math.abs(Math.hypot(x - 3, y - 3) - 3) < 0.011, `${x},${y}`);
  // a quarter circle of R3 takes away 9 - 9*pi/4 of the square
  assert.ok(Math.abs(area(outline) - (400 - (9 - (9 * Math.PI) / 4))) < 0.06);
  // a radius that does not fit takes half the shorter edge; no radius leaves the corner
  const tight = roundedOutline([{ x: 0, y: 0, radius: 50 }, { x: 4, y: 0 }, { x: 4, y: 20 }, { x: 0, y: 20 }]);
  assert.ok(tight.every(([x, y]) => x >= 0 && y >= 0 && x <= 4 && y <= 20));
  assert.deepEqual(tight[0], [0, 2]);
  assert.deepEqual(roundedOutline(square.map((v) => ({ ...v, radius: 0 }))), [[0, 0], [20, 0], [20, 20], [0, 20]]);
});

test("the editor keeps figures and rounded corners through save and reopen", async () => {
  const { profileEditor } = await import("../stores/profileEditor.js");
  const { get } = await import("svelte/store");
  profileEditor.newProfile();
  profileEditor.setFigures({ ...MEMBER_PRESETS.bovendorpel, corner: 3 });
  const saved = profileEditor.getExportData();
  assert.equal(saved.figures.dag.template, "bovendorpel");
  assert.deepEqual([saved.width, saved.depth], [67, 114]);
  // the drawn-out section has the arcs; the corner points and radii go along
  assert.ok(saved.crossSection.length > saved.outline.length);
  assert.ok(saved.outline.some(([, , radius]) => radius === 3) && saved.outline.some(([, , radius]) => radius === 2));
  assert.deepEqual(saved.sponning.width, 51);
  // reopened it is edited at its corner points again, radii and all
  profileEditor.loadProfile(JSON.parse(JSON.stringify(saved)));
  const reopened = get(profileEditor);
  assert.deepEqual(reopened.vertices.map((v) => [v.x, v.y, v.radius]), saved.outline);
  assert.deepEqual(profileEditor.getExportData().crossSection, saved.crossSection);
  // another timber size keeps the rebate and the waterhol
  assert.equal(profileEditor.scaleToSize(90, 139), true);
  const larger = profileEditor.getExportData();
  assert.deepEqual([larger.width, larger.depth, larger.figures.dag.template], [90, 139, "bovendorpel"]);
  assert.ok(larger.outline.some(([x, y]) => x === 73 && y === 88), JSON.stringify(larger.outline));
  // moved by hand it is a free shape, and the radius of the moved corner stays
  const at = get(profileEditor).vertices.findIndex((v) => v.radius === 2);
  profileEditor.moveVertex(at, 70, 90);
  const free = profileEditor.getExportData();
  assert.equal(free.figures, undefined);
  assert.equal(free.outline[at][2], 2);
  // a section without rounded corners is saved as before
  profileEditor.newProfile();
  const plain = profileEditor.getExportData();
  assert.equal(plain.outline, undefined);
  assert.equal(plain.crossSection.length, 6);
});
