// Cells and opening directions of a window or door out of an IFCX file.
// The boxes come from the reader: mm from the lower left corner on the outside,
// [x, y, z, X, Y, Z] with x along the wall, y inwards and z up.
import { branches, panel } from "./ifcScene.js";

const PAD = 20; // a sash lies over the rebate of its frame
const size = (b, axis) => b[axis + 3] - b[axis];
const inside = (a, b) => [0, 2].every((i) => a[i] >= b[i] - 2 && a[i + 3] <= b[i + 3] + 2);
const middle = (b, axis) => (b[axis] + b[axis + 3]) / 2;
const union = (boxes) => boxes.reduce((a, b) => a.map((v, i) => (i < 3 ? Math.min(v, b[i]) : Math.max(v, b[i]))));
const KINDS = { fixed_glass: "fixed" };
const TURNS = /^(door|turn|turn_tilt):/;

function codeOf({ panelType, openingDirection: way, hingeSide, isDouble }) {
  const side = hingeSide || (/^(left|right)$/.test(way) ? way : "");
  const motion = /^(inward|outward)$/.test(way) ? ":" + way : "";
  return (isDouble ? "double" : KINDS[panelType] ?? panelType) + ":" + (isDouble ? "" : side) + motion;
}

// The cells as OFS wrote them.
function named(fit) {
  const cells = new Map();
  for (const p of fit.parts ?? []) if (p.cell != null) cells.set(p.cell, [...(cells.get(p.cell) ?? []), p]);
  if (cells.size !== fit.cells.length) return null;
  return [...cells].map(([index, parts]) => ({ box: union(parts.map((p) => p.box)), code: codeOf(fit.cells[index]), detail: fit.cells[index].detail }));
}

// The numbers `branches` gave to the leaves, in the order of the tree.
const leaves = (node) => (node.kind === "leaf" ? [+node.id.slice(4)] : node.children.flatMap((c) => leaves(c.node)));

// What fills the frame, seen from the shapes: a leaf, a sash with its glass, or glass.
function found(fit, host) {
  const { width, height, parts = [] } = fit;
  const fills = parts.filter(({ box: b, glass, class: c }) => {
    const [w, d, h] = [0, 1, 2].map((i) => size(b, i));
    // timber round glass is a sash, unless it is the frame itself at the edge
    const sash = c === "IfcMember" && b[0] > 5 && b[3] < width - 5 && b[5] < height - 5 && parts.some((q) => q.glass && inside(q.box, b));
    if (!sash && /^Ifc(Member|Beam|Column|Covering|DiscreteAccessory|MechanicalFastener)/.test(c)) return false;
    return w <= width - 30 && w > 130 && h > (glass ? 100 : 200) && d >= 3 && d <= 110 && h <= height + 2;
  });
  // the same body twice counts once
  const outer = fills.filter((p, i) => !fills.some((q, j) => q !== p && inside(p.box, q.box) && (!inside(q.box, p.box) || j < i)));
  const frame = parts.filter((p) => size(p.box, 0) > width - 30 && size(p.box, 2) > height - 60).map((p) => p.box);
  const [front, back] = frame.length ? [union(frame)[1], union(frame)[4]] : [0, fit.depth ?? 0];
  // glass within the outline of other glass, as in a horseshoe: no grid shows that
  const nested = outer.some((p) => p.glass && fills.some((q) => q !== p && q.glass && inside(q.box, p.box) && size(q.box, 0) < size(p.box, 0) - 60));
  const list = outer.map((p) => {
    const b = p.box;
    const holdsGlass = fills.some((q) => q !== p && q.glass && inside(q.box, b));
    const door = p.class === "IfcDoor" || (host.kind === "Deur" && !p.glass && size(b, 2) > 1700 && b[2] < 200);
    const own = panel(p.name, "").split(":");
    let kind = door ? "door" : p.glass ? "fixed" : own[0] !== "fixed" && own[0] !== "door" ? own[0]
      : holdsGlass || p.class === "IfcWindow" ? "turn" : size(b, 1) <= 60 && host.kind !== "Deur" ? "fixed" : "panel";
    if (door && own[0] === "sliding") kind = "sliding";
    // A leaf lies against the side it turns to.
    const lean = b[1] - front - (back - b[4]);
    const motion = TURNS.test(kind + ":") && Math.abs(lean) > 15 ? (lean > 0 ? "inward" : "outward") : "";
    return { box: b, kind, side: TURNS.test(kind + ":") ? own[1] : "", motion, seen: !!motion };
  });
  return { list, nested };
}

// Two leaves against each other without a post are one double door.
function pairs(fills, posts) {
  const doors = fills.filter((f) => f.kind === "door").sort((a, b) => a.box[0] - b.box[0]);
  for (let i = 1; i < doors.length; i++) {
    const [a, b] = [doors[i - 1], doors[i]];
    const gap = b.box[0] - a.box[3];
    if (Math.abs(gap) > 30 || Math.abs(a.box[5] - b.box[5]) > 30) continue;
    if (posts.some((p) => middle(p, 0) > a.box[3] - 30 && middle(p, 0) < b.box[0] + 30 && size(p, 0) > 30)) continue;
    fills = fills.filter((f) => f !== a && f !== b);
    fills.push({ ...a, box: union([a.box, b.box]), kind: "double", side: "" });
    i++;
  }
  return fills;
}

// Below a light that ends higher than its neighbour there may be no frame at
// all: masonry, as with a door and a side light on a parapet.
function parapets(fills, parts) {
  const floor = Math.min(...fills.map((f) => f.box[2]));
  return fills.flatMap(({ box: b }) => {
    const x = middle(b, 0);
    if (b[2] - floor < 200 || fills.some(({ box: q }) => q[0] < x && q[3] > x && q[2] < b[2] - 30)) return [];
    // the underside of the timber round the light
    const under = Math.min(...parts.filter(({ box: q }) => q[0] < x && q[3] > x).map(({ box: q }) => q[2]));
    if (under - floor < 200 || under > b[2] - 15) return [];
    return [{ box: [b[0], b[1], floor, b[3], b[4], under], code: "outside:" }];
  });
}

// The bands of a grid along one axis, or null when they overlap.
function bands(fills, axis) {
  const list = [];
  for (const { box: b } of [...fills].sort((p, q) => p.box[axis] - q.box[axis])) {
    const last = list.at(-1);
    if (last && b[axis] < last[1]) last[1] = Math.max(last[1], b[axis + 3]);
    else list.push([b[axis], b[axis + 3]]);
  }
  return list;
}
const between = (list, posts, axis) =>
  list.slice(1).map(([start], i) => {
    const [from, to] = [list[i][1], start];
    const post = posts.find((p) => middle(p, axis) > from && middle(p, axis) < to);
    return post ? { at: middle(post, axis), wide: size(post, axis) } : { at: (from + to) / 2 };
  });

/** { columns, rows, panels, ... } for `ofs_core::ifc_marks::Measure`. */
export function cellsOf(fit, host) {
  const parts = fit.parts ?? [];
  const { width, height } = fit;
  const text = [host.name, host.typeName].join(" ");
  // the way the placement tells goes before one in the name
  const told = panel(host.kind + " " + text, host.operation ?? "");
  const whole = fit.swing ? told.replace(/:(in|out)ward$/, "") + ":" + fit.swing : told;
  const own = fit.cells?.length ? named(fit) : null;
  const upright = parts.map((p) => p.box).filter((b) => size(b, 0) >= 20 && size(b, 0) <= 200 && size(b, 2) > 3 * size(b, 0));
  const level = parts.map((p) => p.box).filter((b) => size(b, 2) >= 20 && size(b, 2) <= 200 && size(b, 0) > 3 * size(b, 2));
  const notes = [];
  if (fit.cells?.length && !own && !fit.grid) notes.push("Niet elk vak heeft een vorm in het bestand · controleer de vakken");
  let fills = own ?? [];
  if (!own && !fit.grid) {
    const { list, nested } = found(fit, host);
    if (nested) notes.push("Een vak ligt binnen een ander vak · handmatig indelen");
    fills = pairs(list, upright);
    const turning = fills.filter((f) => /^(door|turn|double)$/.test(f.kind));
    // What the name of the whole says goes for its only leaf.
    const [kind, side, motion] = whole.split(":");
    const [only] = turning.length === 1 ? turning : fills.length === 1 ? fills : [];
    if (only && only.kind !== "double") {
      if (/^(sliding|turn|turn_tilt|tilt|top_hung|pivot)$/.test(kind)) only.kind = kind;
      if (TURNS.test(only.kind + ":")) only.side ||= side;
      else only.motion = "";
      if (motion && !/^(fixed|panel)$/.test(only.kind)) [only.motion, only.seen] = [motion, false];
    } else if (only && fit.swing) [only.motion, only.seen] = [fit.swing, false];
    if (fills.some((f) => f.seen && f.motion)) notes.push("Draairichting afgeleid uit de ligging van het blad");
    fills = fills.map((f) => ({ box: f.box, code: f.kind + ":" + f.side + (f.motion ? ":" + f.motion : "") }));
  }
  const edge = upright.filter((b) => b[0] < 5 && size(b, 2) > height * 0.7 && size(b, 0) <= 140);
  const result = { columns: [], columnWidths: [], rows: [], panels: [], layout: null, details: [], face: fit.face ? fit.face : edge.length ? Math.max(...edge.map((b) => size(b, 0))) : null };

  if (fit.grid) {
    result.grid = fit.grid;
    result.panels = fit.cells.map(codeOf);
    result.details = fit.cells.map((c) => c.detail ?? null);
  } else if (!fills.length) {
    result.panels = [whole];
    notes.push("Vakindeling controleren");
  } else {
    fills = [...fills, ...parapets(fills, parts)];
    fills = fills.map((f) => {
      const pad = [0, 2].map((axis) => Math.min(PAD, size(f.box, axis) / 4));
      return { ...f, box: f.box.map((v, i) => (i % 3 === 1 ? v : v + (i < 3 ? 1 : -1) * pad[(i % 3) / 2])) };
    });
    const [across, up] = [bands(fills, 0), bands(fills, 2)];
    const cells = up.toReversed().flatMap((r) => across.map((c) => fills.filter(({ box: b }) =>
      b[0] >= c[0] && b[3] <= c[1] && b[2] >= r[0] && b[5] <= r[1])));
    const plain = cells.length === fills.length && cells.every((c) => c.length === 1) && !fills.some((f) => /^(double|outside)/.test(f.code));
    if (plain && across.length < 22 && up.length < 22) {
      const columns = between(across, upright, 0);
      result.columns = columns.map((c) => c.at);
      if (columns.length && columns.every((c) => c.wide)) result.columnWidths = columns.map((c) => c.wide);
      result.rows = between(up, level, 2).toReversed().map((r) => height - r.at);
      result.panels = cells.map(([f]) => f.code);
      if (own) result.details = cells.map(([f]) => f.detail ?? null);
    } else {
      result.layout = fills.length < 201 ? branches(fills.map((f, i) => ({ id: i + 1, b: f.box, code: f.code })), 0, 2 * PAD) : null;
      if (own && result.layout) result.details = leaves(result.layout).map((n) => fills[n - 1].detail ?? null);
      if (!result.layout) notes.push("Verspringende vakken · handmatig indelen");
      else if (!own) notes.push("Vrije vakken · controleer de indeling");
    }
  }
  const codes = result.panels.length ? result.panels : result.layout ? fills.map((f) => f.code).filter((c) => c !== "outside:") : [];
  if (codes.some((c) => TURNS.test(c) && !c.split(":")[1])) notes.push("Scharnierzijde staat niet in het bestand");
  if (codes.some((c) => /^(door|turn|turn_tilt|double):/.test(c) && !/:(in|out)ward$/.test(c))) notes.push("Draairichting staat niet in het bestand");
  return { ...result, codes, note: notes.join(" · ") };
}
