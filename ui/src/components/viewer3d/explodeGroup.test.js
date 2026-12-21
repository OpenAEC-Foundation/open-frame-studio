import { test } from "node:test";
import assert from "node:assert/strict";
import * as THREE from "three";
import { applyExplode, assembledPoint } from "./explodeGroup.js";
import { sectionCapsAt } from "./systemSection.js";

const kozijn = { frame: { outerWidth: 1000, outerHeight: 1500, frameDepth: 114 }, cells: [{ openingDirection: "inward" }, {}] };
const geometry = { cellRects: [
  { cellIndex: 0, rect: { x: 67, y: 67, width: 400, height: 1366 } },
  { cellIndex: 1, rect: { x: 534, y: 67, width: 399, height: 1366 } },
] };

// Boxes by 2D rect (y down), as frameGroup makes them: geometry at the origin, placed by position.
function box(role, x, y, w, h, depth, z) {
  const mesh = new THREE.Mesh(new THREE.BoxGeometry(w, h, depth), new THREE.MeshBasicMaterial());
  mesh.position.set(x + w / 2, -(y + h / 2), z);
  mesh.userData.role = role;
  return mesh;
}

function build() {
  const group = new THREE.Group();
  const add = (...a) => { const m = box(...a); group.add(m); return m; };
  const parts = {
    left: add("frame-member", 0, 0, 67, 1500, 114, 0),
    right: add("frame-member", 933, 0, 67, 1500, 114, 0),
    top: add("frame-member", 67, 0, 866, 67, 114, 0),
    mullion: add("divider", 467, 67, 67, 1366, 114, 0),
    sash: add("sash", 60, 60, 60, 1380, 68, 30),
    sashGlass: add("glass", 120, 120, 300, 1260, 24, 30),
    sashBead: add("bead", 120, 120, 20, 1260, 15, 10),
    hinge: add("hardware", 55, 300, 15, 80, 15, 70),
    glass: add("glass", 534, 67, 399, 1366, 24, -10),
    bead: add("bead", 534, 67, 20, 1366, 15, 12),
    innerSeal: add("seal", 534, 67, 399, 1366, 3, 3.5),
    outerSeal: add("seal", 534, 67, 399, 1366, 3, -23.5),
    wall: add("masonry", -300, -300, 300, 2100, 100, 0),
    helper: add(undefined, 0, 0, 10, 10, 10, 0),
  };
  // The viewer mirrors and centres the group; the explosion works in its own coordinates.
  group.scale.x = -1;
  group.position.set(500, 750, 0);
  return { group, parts };
}

const positions = group => group.children.map(c => c.position.toArray());

test("uit elkaar en terug geeft exact de oorspronkelijke posities", () => {
  const { group } = build();
  const before = positions(group);
  for (const f of [0.37, 1, 0.5, 0]) applyExplode(THREE, group, f, kozijn, geometry);
  assert.deepEqual(positions(group), before);
  assert.ok(group.children.every(c => !("exploded" in c.userData)));
  // Zonder schuif gebeurt er niets, ook niet aan de userData.
  applyExplode(THREE, group, 0, kozijn, geometry);
  assert.deepEqual(positions(group), before);
});

test("dezelfde stand opnieuw toepassen stapelt niet", () => {
  const { group } = build();
  applyExplode(THREE, group, 0.6, kozijn, geometry);
  const once = positions(group);
  applyExplode(THREE, group, 0.6, kozijn, geometry);
  applyExplode(THREE, group, 1, kozijn, geometry);
  applyExplode(THREE, group, 0.6, kozijn, geometry);
  assert.deepEqual(positions(group), once);
});

test("elke rol gaat de bedoelde kant op", () => {
  const { group, parts } = build();
  const before = new Map(Object.entries(parts).map(([k, m]) => [k, m.position.clone()]));
  applyExplode(THREE, group, 1, kozijn, geometry);
  const d = Object.fromEntries(Object.entries(parts).map(([k, m]) => [k, m.position.clone().sub(before.get(k))]));
  assert.ok(d.left.x < 0 && d.right.x > 0 && d.top.y > 0);
  assert.ok(d.mullion.x > 0 && d.mullion.x < d.right.x);
  for (const k of ["left", "right", "top", "mullion"]) assert.equal(d[k].z, 0);
  for (const k of ["wall", "helper"]) assert.deepEqual(d[k].toArray(), [0, 0, 0]);
  // Vast glas: glaslat binnen, dus alles naar binnen in de volgorde rubber, glas, rubber, lat.
  assert.ok(0 < d.outerSeal.z && d.outerSeal.z < d.glass.z && d.glass.z < d.innerSeal.z && d.innerSeal.z < d.bead.z);
  assert.equal(d.glass.x, d.bead.x);
  // Draairaam naar binnen: raam en beslag als geheel, glaslat buiten blijft tussen kozijn en glas.
  assert.deepEqual(d.sash.toArray(), d.hinge.toArray());
  assert.ok(d.sash.z > 0 && d.sash.x < 0);
  assert.ok(0 < d.sashBead.z && d.sashBead.z < d.sashGlass.z && d.sashGlass.z < d.sash.z);
});

test("een aangewezen punt op een verschoven onderdeel is terug te leggen", () => {
  const { group, parts } = build();
  const local = parts.glass.position.clone();
  applyExplode(THREE, group, 1, kozijn, geometry);
  const back = assembledPoint(group, parts.glass, parts.glass.position.clone());
  assert.deepEqual(back.toArray(), local.toArray());
  assert.deepEqual(assembledPoint(group, parts.wall, new THREE.Vector3(1, 2, 3)).toArray(), [1, 2, 3]);
});

test("de doorsnede volgt de verschoven onderdelen zonder fouten", () => {
  const { group, parts } = build();
  applyExplode(THREE, group, 1, kozijn, geometry);
  group.updateWorldMatrix(true, true);
  const caps = sectionCapsAt(THREE, group, 750, "y", true);
  assert.ok(caps.children.length >= 8);
  // Snedevlakken horen bij de hulpgeometrie en schuiven zelf niet nog eens mee.
  group.add(caps);
  const at = positions(group);
  applyExplode(THREE, group, 1, kozijn, geometry);
  assert.deepEqual(positions(group), at);
  assert.deepEqual(caps.position.toArray(), [0, 0, 0]);
  assert.ok(parts.glass.userData.exploded && !caps.userData.exploded);
});

// A real group from the builder: an inward-opening PVC sash with a handle.
import { readFileSync } from "node:fs";
import { buildFrameGroup } from "./frameGroup.js";
import { insetOpening } from "../../lib/glazingFit.js";
import { resolveProfileSnapshot } from "../../lib/profileSnapshot.js";

test("een opgebouwd draairaam schuift per rol uit elkaar en sluit weer exact", () => {
  const profiles = JSON.parse(readFileSync(new URL("../../../../profiles/pvc/veka.json", import.meta.url)));
  const profile = profiles.find(p => p.sealingLevels === 3);
  const snapshot = resolveProfileSnapshot(profile), w = profile.width;
  const rect = (x, y, width, height) => ({ x, y, width, height });
  const opening = insetOpening(rect(0, 0, 1200, 1200), w);
  const face = snapshot.sashFaceWidth || w;
  const sashOuter = insetOpening(opening, -(snapshot.sashOverlap || 0));
  const day = insetOpening(sashOuter, face);
  const h = snapshot.sponningHoogte;
  const fit = { day, sashOuter, rebate: insetOpening(day, -h), glass: insetOpening(day, 4 - h), glassThickness: 24,
    beadHeight: snapshot.glaslatHoogte || h, beadWidth: 15, beadPosition: "binnen",
    systemSeals: { hinged: true, sealingLevels: snapshot.sealingLevels, sashClearanceMm: snapshot.sashClearance, sashOverlapMm: snapshot.sashOverlap } };
  const frame = { material: profile.material, profile, frameWidth: w, frameDepth: profile.depth, outerWidth: 1200, outerHeight: 1200 };
  const handle = { kind: "handle", mount: "sash", side: "left", position: [sashOuter.x + face / 2, 710], tangent: [0, -1] };
  const model = { frame, cells: [{ panelType: "turn", openingDirection: "inward" }] };
  const shape = { cellRects: [{ cellIndex: 0, rect: opening, fit, hardwareLeaves: [{ leaf: null, opensOutward: false, components: [handle] }] }],
    outerRect: rect(0, 0, 1200, 1200), vDividers: [], hDividers: [],
    frameRects: [rect(0, 0, 1200, w), rect(0, 1200 - w, 1200, w), rect(0, w, w, 1200 - 2 * w), rect(1200 - w, w, w, 1200 - 2 * w)] };
  const group = buildFrameGroup(THREE, model, shape, profiles);
  const before = positions(group);
  applyExplode(THREE, group, 1, model, shape);
  const moved = new Map();
  group.children.forEach((c, i) => {
    const d = c.position.clone().sub(new THREE.Vector3(...before[i]));
    const role = c.userData.role;
    if (!moved.has(role)) moved.set(role, []);
    moved.get(role).push(d);
  });
  for (const role of ["frame-member", "sash", "glass", "bead", "hardware"]) assert.ok(moved.has(role), role);
  assert.ok(moved.get("frame-member").every(d => d.z === 0));
  assert.ok(moved.get("frame-member").some(d => d.x < 0) && moved.get("frame-member").some(d => d.x > 0));
  assert.ok(moved.get("frame-member").some(d => d.y < 0) && moved.get("frame-member").some(d => d.y > 0));
  const z = role => [...new Set(moved.get(role).map(d => +d.z.toFixed(6)))];
  // Raam naar binnen als één geheel met zijn beslag; glas en glaslat elk op eigen afstand.
  assert.equal(z("sash").length, 1);
  assert.ok(z("sash")[0] > 0);
  assert.deepEqual(z("hardware"), z("sash"));
  assert.equal(z("glass").length, 1);
  assert.equal(z("bead").length, 1);
  assert.ok(z("glass")[0] > z("sash")[0] && z("bead")[0] > z("glass")[0]);
  applyExplode(THREE, group, 0, model, shape);
  assert.deepEqual(positions(group), before);
});
