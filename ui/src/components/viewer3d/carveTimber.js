import { Brush, Evaluator, SUBTRACTION } from "three-bvh-csg";
import { mergeGeometries } from "three/addons/utils/BufferGeometryUtils.js";
import { contourSlab } from "./curvedMesh.js";

// The points of a ring a model needs: what lies within `tolerance` mm of the
// line between its neighbours is left out (Douglas-Peucker, from two far ends).
export function simplified(ring, tolerance = 0.1) {
  if (ring.length < 8) return ring;
  let far = 0, most = 0;
  ring.forEach(([x, y], i) => { const d = Math.hypot(x - ring[0][0], y - ring[0][1]); if (d > most) { most = d; far = i; } });
  const keep = new Set([0, far]), closed = [...ring, ring[0]], work = [[0, far], [far, ring.length]];
  while (work.length) {
    const [a, b] = work.pop();
    const [x0, y0] = closed[a], dx = closed[b][0] - x0, dy = closed[b][1] - y0, l = Math.hypot(dx, dy);
    let at = -1, worst = tolerance;
    for (let i = a + 1; i < b; i++) {
      const [x, y] = closed[i];
      const d = l > 1e-9 ? Math.abs((x - x0) * dy - (y - y0) * dx) / l : Math.hypot(x - x0, y - y0);
      if (d > worst) { worst = d; at = i; }
    }
    if (at >= 0) { keep.add(at); work.push([a, at], [at, b]); }
  }
  return keep.size < 3 ? ring : ring.filter((_, i) => keep.has(i));
}

// The same faces in triangles with no edge over `longest` mm. An edge is
// halved for both its triangles alike, so the body stays closed.
export function inPieces(THREE, geometry, longest = 60) {
  const from = geometry.index ? geometry.toNonIndexed() : geometry;
  const p = from.getAttribute("position"), n = from.getAttribute("normal"), points = [], normals = [];
  for (let i = 0; i < p.count; i += 3) {
    const work = [[i, i + 1, i + 2].map(j => [p.getX(j), p.getY(j), p.getZ(j), n.getX(j), n.getY(j), n.getZ(j)])];
    while (work.length) {
      const t = work.pop();
      const long = t.map((a, j) => { const b = t[(j + 1) % 3]; return Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]); });
      const most = Math.max(...long), at = long.indexOf(most);
      if (!(most > longest + 1e-6)) {
        for (const v of t) { points.push(v[0], v[1], v[2]); normals.push(v[3], v[4], v[5]); }
        continue;
      }
      const a = t[at], b = t[(at + 1) % 3], c = t[(at + 2) % 3], mid = a.map((v, j) => (v + b[j]) / 2);
      work.push([a, mid, c], [mid, b, c]);
    }
  }
  const out = new THREE.BufferGeometry();
  out.setAttribute("position", new THREE.Float32BufferAttribute(points, 3));
  out.setAttribute("normal", new THREE.Float32BufferAttribute(normals, 3));
  return out;
}

// The model is built anew at every change of the frame, most of which leave
// the carved members as they were: the last ones cut are kept.
const cutBefore = new Map();
const KEEP = 24;
function stamp(...lists) {
  let h = 2166136261;
  for (const list of lists) for (const v of list) h = Math.imul(h ^ Math.round(v * 100), 16777619);
  return `${lists.map(l => l.length)}:${h >>> 0}`;
}

/**
 * Cuts the carvings of the frame timber (#17) into its members, from the
 * outside face at `face` inwards; as deep as the frame is right through. Gives the carvings that are cut; a member
 * the cut fails on keeps its plain shape and the carving its line on top.
 */
export function carveTimber(THREE, group, cuts, face, frameDepth) {
  const done = new Set();
  if (!cuts?.length) return done;
  const csg = new Evaluator();
  csg.useGroups = false;
  // Not with CDT clipping: that loses the wood a groove goes all the way
  // round, as the eyes of a rope. Faces in small pieces make it quick enough.
  csg.attributes = ["position", "normal"];
  group.updateMatrixWorld(true);
  const inverse = group.matrixWorld.clone().invert();
  const members = group.children.filter(o => o.isMesh && o.userData.role === "frame-member");
  for (const cut of cuts) {
    const parts = cut.shapes
      .map(([outer, ...holes]) => contourSlab(THREE, simplified(outer), holes.map(h => simplified(h)), face - 1, cut.depthMm + (cut.depthMm >= frameDepth ? 2 : 1), null))
      .filter(Boolean)
      .map(mesh => {
        mesh.updateMatrix();
        const g = mesh.geometry.applyMatrix4(mesh.matrix);
        for (const name of Object.keys(g.attributes)) if (!csg.attributes.includes(name)) g.deleteAttribute(name);
        return g.index ? g.toNonIndexed() : g;
      });
    if (!parts.length) continue;

    const tool = new Brush(mergeGeometries(parts));
    tool.updateMatrixWorld(true);
    tool.geometry.computeBoundingBox();
    for (const mesh of members) {
      const blank = new Brush(inPieces(THREE, mesh.geometry), mesh.material);
      blank.applyMatrix4(inverse.clone().multiply(mesh.matrixWorld));
      blank.updateMatrixWorld(true);
      const box = new THREE.Box3().setFromObject(blank);
      if (!box.intersectsBox(tool.geometry.boundingBox)) continue;
      try {
        const key = stamp(mesh.geometry.getAttribute("position").array, mesh.geometry.index?.array ?? [], blank.matrixWorld.elements, tool.geometry.getAttribute("position").array);
        const next = cutBefore.get(key)?.clone() ?? csg.evaluate(blank, tool, SUBTRACTION).geometry;
        if (!next.getAttribute("position")?.count) continue;
        if (!cutBefore.has(key)) cutBefore.set(key, next.clone());
        if (cutBefore.size > KEEP) cutBefore.delete(cutBefore.keys().next().value);
        mesh.geometry.dispose();
        mesh.geometry = next;
        done.add(cut.index);
      } catch { /* the member keeps its plain shape */ }
    }
    tool.geometry.dispose();
  }
  return done;
}
