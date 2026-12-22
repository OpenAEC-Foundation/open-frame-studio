/** The centre line of a bent mullion as points. Each point is [dx, share]:
 * how far it lies to the right of the straight mullion (mm) and its share of
 * the height, 0 at the head and 1 at the sill. */

const samples = segment => {
  if (segment.kind !== "arc") return [segment.from, segment.to];
  const n = Math.max(2, Math.ceil(Math.abs(segment.sweepAngle) / 0.02));
  return Array.from({ length: n + 1 }, (_, i) => {
    const a = segment.startAngle + segment.sweepAngle * i / n;
    return [segment.center[0] + segment.radius * Math.cos(a), segment.center[1] + segment.radius * Math.sin(a)];
  });
};

/** Where an open or closed line of points crosses a level of the other axis. */
function crossings(points, axis, value) {
  const out = [];
  for (let i = 1; i < points.length; i++) {
    const [p, q] = [points[i - 1], points[i]];
    const [a, b] = [p[axis] - value, q[axis] - value];
    if (a === b || a * b > 0) continue;
    out.push(p[1 - axis] + (q[1 - axis] - p[1 - axis]) * a / (a - b));
  }
  return out;
}

/** The head and the sill of the day at `x`. */
export function dayLevels(geometry, x) {
  const contour = geometry?.curvedFrame?.day;
  if (contour?.segments?.length) {
    const ys = crossings(contour.segments.flatMap(samples), 0, x);
    if (ys.length >= 2) return [Math.min(...ys), Math.max(...ys)];
  }
  const r = geometry?.innerRect;
  return r ? [r.y, r.y + r.height] : [0, 0];
}

export const mullionX = (geometry, index) => {
  const r = geometry?.vDividers?.[index];
  return r ? r.x + r.width / 2 : null;
};

/** The points a mullion has, or the five to start drawing from: on its line
 * as it stands now (straight, or the S of a zweepslag). */
export function mullionPoints(kozijn, geometry, index) {
  const own = kozijn?.grid?.columns?.[index + 1]?.path;
  if (own?.length) return own.map(p => [...p]);
  const x = mullionX(geometry, index), [top, sill] = dayLevels(geometry, x);
  const line = (geometry?.mullionLines?.[index]?.segments ?? []).flatMap(samples);
  return [0, 0.25, 0.5, 0.75, 1].map(share => {
    const at = crossings(line, 1, top + share * (sill - top))[0];
    return [at == null ? 0 : Math.round(at - x), share];
  });
}

export function toCanvas(geometry, index, points) {
  const x = mullionX(geometry, index), [top, sill] = dayLevels(geometry, x);
  return points.map(([dx, share]) => [x + dx, top + share * (sill - top)]);
}

/** The points with point `i` at a place in the drawing. The first stays on
 * the head and the last on the sill; the others keep their order. */
export function movePoint(geometry, index, points, i, [x, y]) {
  const x0 = mullionX(geometry, index), [top, sill] = dayLevels(geometry, x0);
  const height = Math.max(1, sill - top), gap = 40 / height;
  let share = Math.round(y - top) / height;
  if (i === 0) share = 0;
  else if (i === points.length - 1) share = 1;
  else share = Math.min(points[i + 1][1] - gap, Math.max(points[i - 1][1] + gap, share));
  return points.map((p, k) => k === i ? [Math.round(x - x0), Math.round(share * 1e5) / 1e5] : p);
}

/** One point more between `i` and the next. */
export function addPoint(points, i) {
  const [a, b] = [points[i], points[i + 1]];
  if (!b) return points;
  return [...points.slice(0, i + 1), [Math.round((a[0] + b[0]) / 2), Math.round((a[1] + b[1]) / 2 * 1e5) / 1e5], ...points.slice(i + 1)];
}

/** Without point `i`; the ends stay. */
export function removePoint(points, i) {
  return i <= 0 || i >= points.length - 1 ? points : points.filter((_, k) => k !== i);
}

/** A smooth line through the points, to show while a point is dragged. The
 * kozijn itself is worked out in arcs when the point is let go. */
export function previewPath(points) {
  if (points.length < 2) return "";
  const at = i => points[Math.min(points.length - 1, Math.max(0, i))];
  let d = `M${points[0]}`;
  for (let i = 0; i + 1 < points.length; i++) {
    const [p, a, b, q] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
    d += ` C${a[0] + (b[0] - p[0]) / 6},${a[1] + (b[1] - p[1]) / 6} ${b[0] - (q[0] - a[0]) / 6},${b[1] - (q[1] - a[1]) / 6} ${b}`;
  }
  return d;
}
