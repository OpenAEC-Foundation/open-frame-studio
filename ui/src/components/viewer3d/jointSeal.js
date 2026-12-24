import { contourPoints } from "./curvedMesh.js";

export const SEAL_COLORS = { kit: 0x7d838a, compriband: 0x3a3d42, pur: 0xe6c65c, tape: 0x6f7f8f };

/**
 * The opening in the wall round a frame that is no rectangle: the wall side
 * of its joints, one after another. Null when the head has no joint, or
 * nothing is known of it: the wall then meets the frame.
 */
export function wallHole(lines = []) {
  const bySide = side => lines.filter(l => l.kind === "joint" && l.side === side).flatMap(l => l.path);
  if (!bySide(2).length) return null;
  const path = [0, 2, 1, 3].flatMap(bySide);
  const points = path.flatMap(seg => [...contourPoints({ segments: [seg] }), seg.to]);
  return points.filter(([x, y], i) => { const [u, v] = points[(i + 1) % points.length]; return Math.hypot(u - x, v - y) > 0.01; });
}

/**
 * The joint beside one piece of the outline: `seg` is its wall side, `offset`
 * mm outside the frame. Returns the ring between it and the frame. The core
 * runs all pieces of an outline the same way round, clockwise on the screen
 * (y down), so the frame is on the right of each.
 */
export function jointBand(seg, offset) {
  const outside = [...contourPoints({ segments: [seg] }), seg.to];
  const inside = seg.kind === "arc"
    ? outside.map(([x, y]) => {
      const [cx, cy] = seg.center, r = Math.hypot(x - cx, y - cy);
      // swept the way of the outline: bulging outwards; against it: a hollow
      const to = r + (seg.sweepAngle > 0 ? -offset : offset);
      return [cx + (x - cx) * to / r, cy + (y - cy) * to / r];
    })
    : (() => {
      const dx = seg.to[0] - seg.from[0], dy = seg.to[1] - seg.from[1], l = Math.hypot(dx, dy) || 1;
      return outside.map(([x, y]) => [x - dy / l * offset, y + dx / l * offset]);
    })();
  return [...outside, ...inside.reverse()];
}
