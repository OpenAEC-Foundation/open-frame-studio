import test from "node:test";
import assert from "node:assert/strict";
import * as THREE from "three";
import { buildFrameGroup } from "../components/viewer3d/frameGroup.js";
import { copeSteps, fingerBands, fingerEndTrims, jointPlaneDepths, sectionFromPoints } from "./frame3d.js";

// A 67 × 114 frame profile with a 17 × 51 rebate on the room side of the
// opening edge (u = 50 … 67, y = 63 … 114; y = 0 is the outside face).
const profile = (id, planes) => ({
  id, width: 67, depth: 114, material: "wood", applicableAs: ["frame", "sash"],
  sponning: { depth: 17, width: 51, position: "binnen" },
  crossSection: [[0,0], [67,0], [67,63], [50,63], [50,114], [0,114]],
  ...(planes ? { jointPlanes: planes } : {}),
});

test("joint planes become depths from the room-side face and alternate from the through member", () => {
  const def = profile("p", [40, 80]);
  assert.deepEqual(jointPlaneDepths(def, 114), [34, 74]);
  assert.deepEqual(jointPlaneDepths(def, 114, true), [40, 80]);
  assert.deepEqual(fingerBands([34, 74], 114).map(b => [b.t0, b.t1, b.through]),
    [[0, 34, true], [34, 74, false], [74, 114, true]]);
  assert.deepEqual(fingerBands([], 90).map(b => b.through), [true]);
});

test("the member that does not own a layer ends on the owner's profile", () => {
  const stock = sectionFromPoints("p", profile("p").crossSection);
  // Room side 0 … 51 lies in the rebate: the owner reaches 50 mm there.
  assert.deepEqual(copeSteps(stock, 114, 0, 114), [{ t0: 0, t1: 51, reach: 50 }, { t0: 51, t1: 114, reach: 67 }]);
  const trims = fingerEndTrims(fingerBands([74], 114), false, stock, 114);
  assert.deepEqual(trims, [
    { t0: 0, t1: 51, reach: 50, trim: 50 }, { t0: 51, t1: 74, reach: 67, trim: 67 },
    { t0: 74, t1: 114, trim: 0 },
  ]);
  assert.deepEqual(fingerEndTrims(fingerBands([74], 114), true, stock, 114).map(t => t.trim), [0, 67]);
});

function frameModel(planes, through = "dorpel", asRects = false) {
  const p = profile("jamb", planes);
  const joint = { jointType: "finger", throughMember: through, angle: 90, penLength: 0 };
  const kozijn = { frame: { profile: p, material: { wood: "meranti" }, frameWidth: 67, frameDepth: 114,
    outerWidth: 800, outerHeight: 1000, cornerJoints: [joint, joint, joint, joint], jointsConfigured: true },
  cells: [{ panelType: "fixed_glass", glazing: { thicknessMm: 24 } }] };
  const rect = (x, y, w, h) => [[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
  const geometry = { outerRect: { x: 0, y: 0, width: 800, height: 1000 },
    framePolygons: through === "dorpel"
      ? [rect(0, 0, 800, 67), rect(0, 933, 800, 67), rect(0, 67, 67, 866), rect(733, 67, 67, 866)]
      : [rect(67, 0, 666, 67), rect(67, 933, 666, 67), rect(0, 0, 67, 1000), rect(733, 0, 67, 1000)],
    cornerSettings: [joint, joint, joint, joint],
    cellRects: [{ cellIndex: 0, rect: { x: 67, y: 67, width: 666, height: 866 } }] };
  if (asRects) {
    // The app's rectangular frames come as plain rects, not polygons.
    geometry.frameRects = geometry.framePolygons.map(([[x0, y0], , [x1, y1]]) => ({ x: x0, y: y0, width: x1 - x0, height: y1 - y0 }));
    delete geometry.framePolygons;
  }
  const group = buildFrameGroup(THREE, kozijn, geometry, [p]);
  group.updateMatrixWorld();
  return group.children.filter(m => m.userData.role === "frame-member");
}

// The first member a ray meets from the room side (or the outside) at (x, y).
function firstHit(meshes, x, y, inside = true) {
  const dir = inside ? -1 : 1;
  const ray = new THREE.Raycaster(new THREE.Vector3(x, -y, -dir * 500), new THREE.Vector3(0, 0, dir));
  const hit = ray.intersectObjects(meshes).find(r => r.object.isMesh);
  if (!hit) return null;
  const box = new THREE.Box3().setFromObject(hit.object);
  return { z: hit.point.z, member: box.max.x - box.min.x > box.max.y - box.min.y ? "rail" : "stile" };
}

test("finger layers alternate across the depth at the corner square", () => {
  // Two planes: rail (through) on both faces, the stile's tenon in the middle.
  const two = frameModel([40, 80]);
  assert.equal(firstHit(two, 20, 20).member, "rail");
  assert.equal(firstHit(two, 20, 20, false).member, "rail");
  // One plane: the outside layer is the stile's.
  const one = frameModel([60]);
  assert.equal(firstHit(one, 20, 20).member, "rail");
  assert.equal(firstHit(one, 20, 20, false).member, "stile");
  // Stiles through: the room-side layer is the stile's.
  assert.equal(firstHit(frameModel([60], "stijl"), 20, 20).member, "stile");
  // Same corner when the geometry gives plain member rects.
  const rects = frameModel([60], "dorpel", true);
  assert.equal(firstHit(rects, 20, 20).member, "rail");
  assert.equal(firstHit(rects, 20, 20, false).member, "stile");
});

test("the stile's room-side layer runs up into the head's rebate", () => {
  // At u = 60 from the head's outer edge the head has no wood in the room-side
  // 51 mm, so the coped stile fills it up to the head's rebate face.
  const meshes = frameModel([60]);
  const hit = firstHit(meshes, 20, 60);
  assert.equal(hit.member, "stile");
  assert.ok(Math.abs(hit.z - 57) < 1e-6, String(hit.z));
  // Next to it, beyond the corner square, the stile is the only member.
  assert.equal(firstHit(meshes, 20, 300).member, "stile");
  // At u = 30 the head is solid through the whole depth of the room-side layer.
  assert.equal(firstHit(meshes, 20, 30).member, "rail");
});

function sashModel(sashJoint) {
  const jamb = profile("jamb");
  const vent = { ...profile("vent", [45]), crossSection: [[0,0],[69,0],[69,39],[52,39],[52,90],[0,90]], width: 69, depth: 90 };
  const sashOuter = { x: 53, y: 53, width: 694, height: 894 };
  const inset = (r, by) => ({ x: r.x + by, y: r.y + by, width: r.width - 2 * by, height: r.height - 2 * by });
  const fit = { sashOuter, day: inset(sashOuter, 69), rebate: inset(sashOuter, 52), glass: inset(sashOuter, 57),
    beadHeight: 17, beadWidth: 15, beadMitered: true, beadPosition: "binnen" };
  const kozijn = { frame: { profile: jamb, material: { wood: "meranti" }, frameWidth: 67, frameDepth: 114,
    outerWidth: 800, outerHeight: 1000, sashJoint },
  cells: [{ panelType: "turn", sashProfile: vent, sashDepth: 90, glazing: { thicknessMm: 24 }, glaslat: { position: "binnen" } }] };
  const geometry = { outerRect: { x: 0, y: 0, width: 800, height: 1000 },
    frameRects: [{ x: 0, y: 0, width: 800, height: 67 }, { x: 0, y: 933, width: 800, height: 67 },
      { x: 0, y: 67, width: 67, height: 866 }, { x: 733, y: 67, width: 67, height: 866 }],
    cellRects: [{ cellIndex: 0, rect: { x: 67, y: 67, width: 666, height: 866 }, fit }] };
  const group = buildFrameGroup(THREE, kozijn, geometry, [jamb, vent]);
  group.updateMatrixWorld();
  return group.children.filter(m => m.userData.role === "sash");
}

test("a finger-jointed sash alternates its layers at the corner and both members reach the corner", () => {
  const finger = sashModel({ jointType: "finger", throughMember: "stijl", angle: 90, penLength: 0 });
  // Corner square of the sash (53 … 122): room side stile, outside rail.
  assert.equal(firstHit(finger, 70, 70).member, "stile");
  assert.equal(firstHit(finger, 70, 70, false).member, "rail");
  // Rails through instead: the room side is the rail's.
  const rails = sashModel({ jointType: "finger", throughMember: "dorpel", angle: 90, penLength: 0 });
  assert.equal(firstHit(rails, 70, 70).member, "rail");
  // Without a sash joint the stiles run through over the whole depth.
  const plain = sashModel(undefined);
  assert.equal(firstHit(plain, 70, 70).member, "stile");
  assert.equal(firstHit(plain, 70, 70, false).member, "stile");
});

test("suggested joint planes sit on the profile steps so every finger is a plain rectangle", async () => {
  const { suggestJointPlanes, stepsOffPlanes } = await import("../stores/profileEditor.js");
  const vertices = profile("p").crossSection.map(([x, y]) => ({ x, y }));
  // 67 × 114 with the rebate step at 63: 63 and 51 mm split in two.
  assert.deepEqual(suggestJointPlanes(vertices), [31.5, 63, 88.5]);
  assert.deepEqual(stepsOffPlanes(vertices, [38, 76]), [63]);
  assert.deepEqual(stepsOffPlanes(vertices, [31.5, 63, 88.5]), []);
});

const gapSection = [[0,0],[67,0],[67,63],[50,63],[50,114],[0,114]];
function inPoly(pts, u, v) { let c = false; for (let i = 0, j = pts.length - 1; i < pts.length; j = i++) { const [xi, yi] = pts[i], [xj, yj] = pts[j]; if ((yi > v) !== (yj > v) && u < (xj - xi) * (v - yi) / (yj - yi) + xi) c = !c; } return c; }
function gapModel(planes, through) {
  const p = { id: "jamb", width: 67, depth: 114, material: "wood", applicableAs: ["frame"], sponning: { depth: 17, width: 51, position: "binnen" }, crossSection: gapSection, jointPlanes: planes };
  const joint = { jointType: "finger", throughMember: through, angle: 90, penLength: 0 };
  const kozijn = { frame: { profile: p, material: { wood: "meranti" }, frameWidth: 67, frameDepth: 114, outerWidth: 800, outerHeight: 1000, cornerJoints: [joint, joint, joint, joint], jointsConfigured: true }, cells: [{ panelType: "fixed_glass", glazing: { thicknessMm: 24 } }] };
  const R = (x, y, width, height) => ({ x, y, width, height });
  const geometry = { outerRect: R(0,0,800,1000), frameRects: through === "dorpel" ? [R(0,0,800,67), R(0,933,800,67), R(0,67,67,866), R(733,67,67,866)] : [R(67,0,666,67), R(67,933,666,67), R(0,0,67,1000), R(733,0,67,1000)], cornerSettings: [joint, joint, joint, joint], cellRects: [{ cellIndex: 0, rect: R(67,67,666,866) }] };
  const g = buildFrameGroup(THREE, kozijn, geometry, [p]); g.updateMatrixWorld();
  const ms = g.children.filter(m => m.userData.role === "frame-member");
  ms.forEach(m => { m.material = m.material.clone(); m.material.side = THREE.DoubleSide; });
  return ms;
}
function count(ms, x, y, z) {
  // ray along +X from far left, count crossings before x per mesh
  const r = new THREE.Raycaster(new THREE.Vector3(-500, -y, z), new THREE.Vector3(1, 0, 0));
  let n = 0;
  for (const m of ms) { const hits = r.intersectObject(m).filter(h => h.point.x < x); const uniq = new Set(hits.map(h => h.point.x.toFixed(4))); if (uniq.size % 2) n++; }
  return n;
}

// Counter-cutter rule: at the corner every point of either profile is wood of
// exactly one member, so no air gaps and no overlaps.
for (const [planes, through] of [[[38,76],"dorpel"],[[38,76],"stijl"],[[30,63,89],"dorpel"],[[30,63,89],"stijl"]]) test(`finger corner closes without gaps: planes ${planes}, ${through} through`, () => {
  const ms = gapModel(planes, through);
  const box = new THREE.Box3(); ms.forEach(m => box.expandByObject(m));
  const zmin = box.min.z, zmax = box.max.z;
  const bad = [];
  for (let x = 0.7; x < 67; x += 3) for (let y = 0.9; y < 67; y += 3) for (let v = 0.55; v < 114; v += 3) {
    // which z is v? outside face is -Z
    const z = zmin + v;
    const want = (inPoly(gapSection, x, v) || inPoly(gapSection, y, v)) ? 1 : 0;
    const got = count(ms, x, y, z);
    if (got !== want) bad.push([+x.toFixed(1), +y.toFixed(1), +v.toFixed(1), want, got]);
  }
  assert.ok(Math.abs(zmax - zmin - 114) < 1e-6);
  assert.deepEqual(bad.slice(0, 5), []);
});
