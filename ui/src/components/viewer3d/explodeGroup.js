import { explodeFacade } from "./facadeGroup.js";
import { explodeOffset, explodeClass, movesWithCell, nearestCell, LEAF_ROLES } from "../../lib/explodedView.js";

// Moves the parts of a built frame group apart, by role. Each moved part keeps
// its assembled position in userData.exploded, so the slider goes back and
// forth exactly; at factor 0 every position is restored and the mark removed.

function roleOf(part) {
  let role = part.userData.role;
  if (!role) part.traverse(o => { role ??= o.userData.role; });
  return role;
}

/**
 * factor  0 to 1
 * kozijn  the frame (frame sizes, cells with their opening direction)
 * geometry  its computed geometry (cellRects)
 */
export function applyExplode(THREE, group, factor, kozijn, geometry) {
  if (!group) return;
  if (group.userData.facade) return explodeFacade(group, factor);
  for (const part of group.children) {
    const kept = part.userData.exploded;
    if (kept) part.position.copy(kept.base);
  }
  if (!(factor > 0) || !kozijn?.frame) {
    for (const part of group.children) delete part.userData.exploded;
    return;
  }
  const f = kozijn.frame;
  const frame = { cx: f.outerWidth / 2, cy: -f.outerHeight / 2, width: f.outerWidth, height: f.outerHeight, depth: f.frameDepth || 114 };
  const cells = (geometry?.cellRects || []).map(({ cellIndex, rect: r }) => ({
    index: cellIndex, x0: r.x, x1: r.x + r.width, y0: -r.y - r.height, y1: -r.y,
    x: r.x + r.width / 2, y: -r.y - r.height / 2, glass: [], bead: [], leafZ: [], hs: false,
  }));

  // Centres in the coordinates of the group, measured in the assembled state.
  group.updateWorldMatrix(true, true);
  const inverse = group.matrixWorld.clone().invert();
  const box = new THREE.Box3(), piece = new THREE.Box3(), relative = new THREE.Matrix4();
  const parts = [];
  for (const part of group.children) {
    let kept = part.userData.exploded;
    if (!kept) {
      const role = roleOf(part), kind = explodeClass(role);
      if (!kind) continue;
      box.makeEmpty();
      part.traverse(o => {
        const g = o.geometry;
        if (!g?.getAttribute?.("position")) return;
        if (!g.boundingBox) g.computeBoundingBox();
        if (g.boundingBox.isEmpty()) return;
        box.union(piece.copy(g.boundingBox).applyMatrix4(relative.multiplyMatrices(inverse, o.matrixWorld)));
      });
      if (box.isEmpty()) continue;
      const centre = box.getCenter(new THREE.Vector3());
      kept = part.userData.exploded = { base: part.position.clone(), role, kind, centre: { x: centre.x, y: centre.y, z: centre.z } };
    }
    const item = { part, ...kept, cell: null };
    if (movesWithCell(kept.kind)) {
      const own = part.userData.hardware?.cellIndex ?? part.userData.systemSeal?.cellIndex;
      item.cell = cells.find(c => c.index === own) ?? nearestCell(cells, kept.centre);
      if (item.cell) {
        if (kept.kind === "glass") item.cell.glass.push(kept.centre.z);
        if (kept.kind === "bead") item.cell.bead.push(kept.centre.z);
        if (LEAF_ROLES.includes(kept.role)) {
          item.cell.leafZ.push(kept.centre.z);
          if (kept.role.startsWith("hs-")) item.cell.hs = true;
        }
      }
    }
    parts.push(item);
  }

  const mean = list => list.reduce((sum, v) => sum + v, 0) / list.length;
  for (const cell of cells) {
    cell.zRef = cell.glass.length ? mean(cell.glass) : undefined;
    const beadSide = cell.bead.length && cell.zRef !== undefined ? mean(cell.bead) - cell.zRef : 0;
    cell.side = Math.abs(beadSide) > 0.5 ? Math.sign(beadSide) : -1;
    cell.leaf = 0;
    if (cell.leafZ.length) {
      // A lift-slide leaf comes out on the side of its own track; a sash or
      // door on the side it opens to.
      if (cell.hs) cell.leaf = mean(cell.leafZ) < -0.5 ? -1 : 1;
      else cell.leaf = kozijn.cells?.[cell.index]?.openingDirection === "outward" ? -1 : 1;
    }
  }

  const sill = { x: frame.cx, y: -frame.height };
  for (const { part, base, role, kind, centre, cell } of parts) {
    const d = explodeOffset({
      role, centre, frame, factor,
      anchor: kind === "sill" ? sill : cell ?? undefined,
      side: cell?.side, leaf: cell?.leaf, zRef: cell?.zRef,
    });
    part.position.set(base.x + d.x, base.y + d.y, base.z + d.z);
  }
}

/** A point on an exploded part, in group coordinates, back where it is when assembled. */
export function assembledPoint(group, object, point) {
  let top = object;
  while (top?.parent && top.parent !== group) top = top.parent;
  const kept = top?.userData.exploded;
  return kept ? point.sub(top.position).add(kept.base) : point;
}
