// Exploded view: how far a part of the frame moves, from its role and where it sits.
//
// Coordinates are those of the frame group in the 3D viewer: x across the
// width, y along the height, z through the depth with the outside at −z and
// the frame centred on z = 0. Nothing here depends on three.js.

/** Share of the distance to the frame centre that a part moves in the plane at 100 %. */
export const IN_PLANE = 0.3;

/** Steps out of the plane, in units of `explodeUnit`. */
export const LEVELS = {
  sealBehind: 0.25, // rubber between the rebate and the glass
  glass: 0.5,
  roede: 0.25,      // on top of the glass step, away from the pane
  sealFront: 0.75,  // rubber between the glass and the bead
  bead: 1,
  leafSeal: 0.75,   // rubber between the frame and the sash
  leaf: 1.5,        // sash, door and their hardware; clears a bead on the other side
  trim: 0.75,
};

const CLASSES = {
  "frame-member": "frame", divider: "frame", "timber-joint": "frame",
  "sill-profile": "frame", "system-stop": "frame", "system-return": "frame",
  glass: "glass", panel: "glass",
  bead: "bead", seal: "seal", roede: "roede",
  sash: "leaf", door: "leaf", hardware: "leaf",
  "hs-sliding": "leaf", "hs-fixed": "leaf", "hs-lock": "leaf", "hs-lever": "leaf",
  "sash-seal": "leafSeal",
  "trim-part": "trim", carving: "trim", ornament: "trim",
};

/** Roles that make a cell an opening one: its glazing travels with them. */
export const LEAF_ROLES = ["sash", "door", "hs-sliding", "hs-fixed"];

/**
 * The kind of movement of a role, or null for what stays where it is: the
 * wall and its build-up, section caps, helper geometry and unknown roles.
 */
export function explodeClass(role) {
  if (typeof role !== "string") return null;
  if (role.startsWith("dts-")) return "sill";
  return CLASSES[role] ?? null;
}

/** True for classes that move with the cell they sit in instead of on their own. */
export function movesWithCell(kind) {
  return ["glass", "bead", "seal", "roede", "leaf", "leafSeal"].includes(kind);
}

/**
 * The out-of-plane step in mm at 100 %: a share of the smaller frame size,
 * but always enough for the glass to come clear of the frame depth.
 */
export function explodeUnit({ width = 0, height = 0, depth = 0 } = {}) {
  const unit = Math.max(0.16 * Math.min(width, height), 1.4 * depth);
  const cap = 0.6 * Math.max(width, height);
  return cap > 0 ? Math.min(unit, cap) : unit;
}

/**
 * Displacement of one part.
 *
 * role    role tag of the mesh
 * centre  {x,y,z} centre of its bounding box
 * frame   {cx,cy,width,height,depth}: centre and size of the frame
 * factor  0 (assembled) to 1 (fully apart); the result is linear in it
 * anchor  {x,y} centre of the cell (or other unit) the part moves with in the plane
 * side    −1 or 1: the side of the glass the bead is on
 * leaf    −1, 0 or 1: the side the sash or door of this cell comes out, 0 without one
 * zRef    z of the glass of this cell, to tell the two rubbers and roeden apart
 */
export function explodeOffset({ role, centre, frame, factor = 0, anchor, side = -1, leaf = 0, zRef } = {}) {
  const kind = explodeClass(role);
  const f = Number.isFinite(factor) ? Math.max(0, Math.min(1, factor)) : 0;
  if (!kind || !f || !centre || !frame) return { x: 0, y: 0, z: 0 };
  const from = (kind === "frame" || kind === "trim" ? null : anchor) ?? centre;
  const k = f * IN_PLANE;
  // `|| 0` keeps a part on the centre line from getting −0.
  const x = k * (from.x - frame.cx) || 0, y = k * (from.y - frame.cy) || 0;
  const s = side < 0 ? -1 : 1;
  const carried = (leaf > 0 ? 1 : leaf < 0 ? -1 : 0) * LEVELS.leaf;
  const beyond = zRef != null && Number.isFinite(centre.z) ? Math.sign(centre.z - zRef) : 0;
  let steps = 0;
  if (kind === "glass") steps = carried + s * LEVELS.glass;
  else if (kind === "bead") steps = carried + s * LEVELS.bead;
  else if (kind === "seal") steps = carried + s * (beyond && beyond !== s ? LEVELS.sealBehind : LEVELS.sealFront);
  else if (kind === "roede") steps = carried + s * LEVELS.glass + (beyond || -1) * LEVELS.roede;
  else if (kind === "leaf") steps = carried;
  else if (kind === "leafSeal") steps = Math.sign(carried) * LEVELS.leafSeal;
  else if (kind === "trim") steps = -LEVELS.trim;
  return { x, y, z: f * steps * explodeUnit(frame) || 0 };
}

/**
 * The cell nearest to a point in the plane. `cells` hold {x0,x1,y0,y1}; a
 * point inside a cell is at distance 0 from it.
 */
export function nearestCell(cells, point) {
  let best = null, least = Infinity;
  for (const cell of cells || []) {
    const dx = Math.max(cell.x0 - point.x, 0, point.x - cell.x1);
    const dy = Math.max(cell.y0 - point.y, 0, point.y - cell.y1);
    const d = Math.hypot(dx, dy);
    if (d < least) { least = d; best = cell; }
  }
  return best;
}
