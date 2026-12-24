/**
 * The vliesgevel as the editor draws it. Positions run from the left and from
 * the bottom, as in ofs-core; the drawing counts down from the top.
 */
export const MIN_DAY = 50; // as MIN_DAY_MM in ofs-core/src/vliesgevel/edit.rs

export const total = (vg, axis) => (axis === "mullion" ? vg.overallWidth : vg.overallHeight);
export const face = (vg, axis) => (axis === "mullion" ? vg.mullionWidth : vg.transomWidth);
export const positions = (vg, axis) =>
  axis === "mullion" ? vg.mullions.map((m) => m.xPosition) : vg.transoms.map((t) => t.yPosition);

/** Lines with their bay starts and ends: [from, to] centre to centre. */
export function bays(lines, size) {
  const edges = [0, ...lines, size];
  return lines.concat(size).map((to, i) => [edges[i], to]);
}

/** The daylight between the members, in the order of the lines. */
export function zones(lines, size, width) {
  return bays(lines, size).map(([a, b], i) => [
    i === 0 ? width : a + width / 2,
    i === lines.length ? size - width : b - width / 2,
  ]);
}

/** Everything to draw; `moved` = { axis, index, to } while a line is dragged. */
export function drawing(vg, moved = null) {
  const lines = (axis) => positions(vg, axis).map((p, i) => (moved?.axis === axis && moved.index === i ? moved.to : p));
  const [W, H] = [vg.overallWidth, vg.overallHeight];
  const [mw, tw] = [vg.mullionWidth, vg.transomWidth];
  const [xs, ys] = [lines("mullion"), lines("transom")];
  const cols = zones(xs, W, mw), rows = zones(ys, H, tw);
  const cells = vg.panels
    .filter((p) => cols[p.col] && rows[p.row])
    .map((panel) => {
      const [x1, x2] = cols[panel.col], [y1, y2] = rows[panel.row];
      return { panel, x: x1, y: H - y2, width: Math.max(0, x2 - x1), height: Math.max(0, y2 - y1) };
    });
  // the mullions run through, the transoms fit between them
  const transoms = [tw / 2, ...ys, H - tw / 2].flatMap((c, i) =>
    cols.map(([x1, x2]) => ({ index: i - 1, x: x1, y: H - c - tw / 2, width: x2 - x1, height: tw })));
  const mullions = [mw / 2, ...xs, W - mw / 2].map((c, i) => ({ index: i - 1, x: c - mw / 2, y: 0, width: mw, height: H }));
  return { cells, mullions, transoms, xs, ys, columns: bays(xs, W), rows: bays(ys, H) };
}

/** How far a line can go before a bay beside it has too little daylight. */
export function limits(vg, axis, index) {
  const lines = positions(vg, axis), w = face(vg, axis), size = total(vg, axis);
  return [
    index === 0 ? 1.5 * w + MIN_DAY : lines[index - 1] + w + MIN_DAY,
    index === lines.length - 1 ? size - 1.5 * w - MIN_DAY : lines[index + 1] - w - MIN_DAY,
  ];
}

/** On a round measure where that fits, and never past the limits. */
export function dragged(value, [min, max], step = 10) {
  return Math.min(max, Math.max(min, Math.round(value / step) * step));
}

/** The middle of the bay with this number, or else of the widest one. */
export function widestGap(vg, axis, index) {
  const all = bays(positions(vg, axis), total(vg, axis));
  const [a, b] = all[index] ?? all.reduce((best, bay) => (bay[1] - bay[0] > best[1] - best[0] ? bay : best));
  return Math.round((a + b) / 2);
}

export const sameCell = (a, b) => a.col === b.col && a.row === b.row;

/** The cells chosen after a click: one, one more or less (ctrl), or a block (shift). */
export function choose(cells, cell, { toggle = false, block = false } = {}) {
  if (block && cells.length) {
    const from = cells[0], out = [from];
    for (let row = Math.min(from.row, cell.row); row <= Math.max(from.row, cell.row); row++)
      for (let col = Math.min(from.col, cell.col); col <= Math.max(from.col, cell.col); col++)
        if (!sameCell(from, { col, row })) out.push({ col, row });
    return out;
  }
  if (!toggle) return [cell];
  return cells.some((c) => sameCell(c, cell)) ? cells.filter((c) => !sameCell(c, cell)) : [...cells, cell];
}

/** The chosen cells with the rest of their rows or columns. */
export function widen(vg, cells, key) {
  return vg.panels.filter((p) => cells.some((c) => c[key] === p[key])).map(({ col, row }) => ({ col, row }));
}

export const opens = (type) => type === "door" || type === "openable_window";

/** EN 12519: the base of the triangle on the hinge side. */
export function openingPath({ x, y, width, height }, side) {
  const [hinge, handle] = side === "right" ? [x + width, x] : [x, x + width];
  return `M${hinge},${y} L${handle},${y + height / 2} L${hinge},${y + height}`;
}

export const typed = (text) => parseFloat(String(text).replace(",", "."));
