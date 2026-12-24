import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import * as THREE from "three";
import * as wasm from "../../public/wasm/ofs_wasm.js";
import { buildFrameGroup } from "../components/viewer3d/frameGroup.js";
import { jointBand } from "../components/viewer3d/jointSeal.js";
import { builtinMotif } from "./carvingMotifs.js";

wasm.initSync({ module: readFileSync(new URL("../../public/wasm/ofs_wasm_bg.wasm", import.meta.url)) });

const seals = { buiten: "kit", midden: "geen", binnen: "compriband" };
function frame(shape, carvings = [], change = {}) {
  const k = JSON.parse(wasm.create_kozijn("Proef", "K1", 1200, 1800));
  const project = JSON.parse(wasm.save_project_json());
  const own = project.kozijnen.find(x => x.id === k.id);
  Object.assign(own.frame.shape, { shapeType: shape, ...change });
  own.frame.edges = Array.from({ length: 4 }, () => ({ stelruimteMm: 10, seals }));
  own.carvings = carvings;
  wasm.open_project_json(JSON.stringify(project));
  const geometry = JSON.parse(wasm.get_kozijn_geometry(k.id));
  const group = buildFrameGroup(THREE, own, geometry, []);
  group.updateMatrixWorld(true);
  return { geometry, group, meshes: role => group.children.filter(m => m.userData.role === role) };
}
const motif = (on, extra) => ({ on, technique: "relief", depthMm: 6, toolMm: 4, marginMm: 12, repeat: 0, name: "Golf", ...builtinMotif("wave"), id: undefined, ...extra });
const strip = ({ id, ...rest }) => rest;
const volume = meshes => meshes.reduce((sum, mesh) => {
  const p = mesh.geometry.index ? mesh.geometry.toNonIndexed().getAttribute("position") : mesh.geometry.getAttribute("position");
  const [a, b, c] = [0, 0, 0].map(() => new THREE.Vector3());
  let v = 0;
  for (let i = 0; i < p.count; i += 3) v += a.fromBufferAttribute(p, i).dot(b.fromBufferAttribute(p, i + 1).cross(c.fromBufferAttribute(p, i + 2))) / 6;
  return sum + Math.abs(v);
}, 0);
const area = ring => Math.abs(ring.reduce((s, [x, y], i) => { const [u, v] = ring[(i + 1) % ring.length]; return s + x * v - u * y; }, 0) / 2);
const cutVolume = cut => cut.depthMm * cut.shapes.reduce((s, [outer, ...holes]) => s + area(outer) - holes.reduce((t, h) => t + area(h), 0), 0);

for (const [shape, on, change] of [["rectangular", "frame_top"], ["rectangular", "frame_left"], ["arched", "frame_arc", { archHeight: 600 }], ["arched", "frame_bottom", { archHeight: 300 }]]) {
  test(`a carving is cut into the timber: ${shape}, ${on}`, () => {
    const plain = frame(shape, [], change), carved = frame(shape, [strip(motif(on))], change);
    const [cut] = carved.geometry.carvedCuts;
    const gone = volume(plain.meshes("frame-member")) - volume(carved.meshes("frame-member"));
    assert.ok(Math.abs(gone / cutVolume(cut) - 1) < 0.03, `${gone} of ${cutVolume(cut)}`);
    // built again, the same member comes back, and the first one is left alone
    assert.equal(volume(frame(shape, [strip(motif(on))], change).meshes("frame-member")), volume(carved.meshes("frame-member")));
    // the line of the motif lies at the bottom of the groove
    const [line] = carved.meshes("carving");
    assert.ok(Math.abs(line.geometry.getAttribute("position").getZ(0) - (-57 + 6 - 0.6)) < 1e-3);
  });
}

test("a cut-out goes right through the member", () => {
  const { meshes } = frame("rectangular", [strip(motif("frame_top", { technique: "cut_out", ...builtinMotif("diamond"), repeat: 1 }))]);
  const box = new THREE.Raycaster(new THREE.Vector3(600, -33.5, -500), new THREE.Vector3(0, 0, 1));
  assert.equal(box.intersectObjects(meshes("frame-member")).length, 0);
  assert.equal(meshes("carving").length, 0);
});

test("the joint with the wall is filled where the frame says so", () => {
  const { meshes } = frame("rectangular");
  const joints = meshes("joint-seal");
  assert.equal(joints.length, 8);
  const all = new THREE.Box3();
  joints.forEach(m => all.expandByObject(m));
  assert.deepEqual([all.min.x, all.max.x, all.min.y, all.max.y].map(Math.round), [-10, 1210, -1810, 10]);
  // no two lie in one another, and none in the timber
  const wood = volume(joints), ring = 2 * 12 * (1220 * 1820 - 1200 * 1800);
  assert.ok(Math.abs(wood / ring - 1) < 1e-6, `${wood} ${ring}`);
});

for (const [shape, change] of [["arched", { archHeight: 600 }], ["arched", { archHeight: 200 }], ["round"], ["elliptical"],
  ["polygon", { polygonPoints: [[0, 1800], [0, 500], [600, 0], [1200, 500], [1200, 1800]] }],
  ["polygon", { polygonPoints: [[1200, 1800], [1200, 500], [600, 0], [0, 500], [0, 1800]] }]]) {
  test(`the joint follows the outline outside the frame: ${shape} ${JSON.stringify(change ?? {}).slice(0, 40)}`, () => {
    const { geometry, meshes } = frame(shape, [], change);
    // seen from outside: the joint, not the wall, in each point of it
    const seen = new THREE.Raycaster();
    for (const l of geometry.edgeLines.filter(l => l.kind === "joint")) for (const seg of l.path) {
      const ring = jointBand(seg, l.offsetMm), n = ring.length / 2, i = Math.floor(n / 2);
      const at = [0, 1].map(a => (ring[i][a] + ring[i - 1][a] + ring[2 * n - 1 - i][a] + ring[2 * n - i][a]) / 4);
      seen.set(new THREE.Vector3(at[0], -at[1], -500), new THREE.Vector3(0, 0, 1));
      assert.equal(seen.intersectObjects([...meshes("wall"), ...meshes("joint-seal"), ...meshes("frame-member")])[0]?.object.userData.role, "joint-seal", `${l.side} ${at}`);
    }
    const joints = meshes("joint-seal");
    const outline = geometry.edgeLines.filter(l => l.kind === "joint");
    assert.ok(joints.length && outline.length);
    const length = outline.flatMap(l => l.path).reduce((s, p) => s + (p.kind === "arc" ? p.radius * Math.abs(p.sweepAngle) : Math.hypot(p.to[0] - p.from[0], p.to[1] - p.from[1])), 0);
    const got = volume(joints) / (2 * 12 * 10);
    assert.ok(Math.abs(got / length - 1) < 0.03, `${got} ${length}`);
    // just outside, never in the wall beyond the joint
    const all = new THREE.Box3();
    joints.forEach(m => all.expandByObject(m));
    const height = -all.min.y;
    assert.ok(all.min.x > -10.6 && all.min.x < -9.4 && all.max.x < 1210.6 && all.max.x > 1209.4 && all.max.y < 14 && height > 1000, JSON.stringify(all));
  });
}

// What of the face at `z` is wood: the area of the triangles that look out.
const faceAt = (meshes, z) => meshes.reduce((sum, mesh) => {
  const g = mesh.geometry.index ? mesh.geometry.toNonIndexed() : mesh.geometry, p = g.getAttribute("position");
  const v = [0, 1, 2].map(() => new THREE.Vector3());
  for (let i = 0; i < p.count; i += 3) {
    v.forEach((q, j) => q.fromBufferAttribute(p, i + j).applyMatrix4(mesh.matrixWorld));
    if (v.some(q => Math.abs(q.z - z) > 0.01)) continue;
    const n = v[1].clone().sub(v[0]).cross(v[2].clone().sub(v[0]));
    if (n.z < 0) sum += n.length() / 2;
  }
  return sum;
}, 0);

for (const id of ["rope", "wave", "zigzag", "diamond", "leafScroll"]) {
  for (const on of ["frame_top", "frame_left"]) test(`the face keeps the wood between the grooves: ${id}, ${on}`, () => {
    const plain = frame("rectangular"), carved = frame("rectangular", [strip({ ...motif(on), ...builtinMotif(id), id: undefined })]);
    const [cut] = carved.geometry.carvedCuts;
    const gone = faceAt(plain.meshes("frame-member"), -57) - faceAt(carved.meshes("frame-member"), -57);
    const floor = faceAt(carved.meshes("frame-member"), -57 + cut.depthMm), groove = cutVolume(cut) / cut.depthMm;
    assert.ok(Math.abs(gone / groove - 1) < 0.04, `gone ${gone}, groove ${groove}`);
    assert.ok(Math.abs(floor / groove - 1) < 0.04, `floor ${floor}, groove ${groove}`);
  });
}
