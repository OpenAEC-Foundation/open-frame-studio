// The frame in a hole of another shape: its outline lies `gap` within the hole.
// Elevation in mm from the upper left corner, y down.

/** What is left of a convex outline when every side moves `gap` inwards. */
function inset(points, gap) {
  const area = points.reduce((sum, [x, y], i) => {
    const [X, Y] = points[(i + 1) % points.length];
    return sum + x * Y - X * y;
  }, 0);
  const way = Math.sign(area);
  let left = points;
  points.forEach(([x, y], i) => {
    const [X, Y] = points[(i + 1) % points.length];
    const len = Math.hypot(X - x, Y - y);
    const deep = ([p, q]) => (way * ((X - x) * (q - y) - (Y - y) * (p - x))) / len - gap;
    left = left.flatMap((a, j) => {
      const b = left[(j + 1) % left.length];
      const [da, db] = [deep(a), deep(b)];
      const out = da >= 0 ? [a] : [];
      if (da * db < 0) out.push([0, 1].map((k) => a[k] + ((b[k] - a[k]) * da) / (da - db)));
      return out;
    });
  });
  return left;
}

/** { shape, width, height, x, z }: x and z from the lower left corner of the hole. */
export function insetShape({ shape, width, height }, gap) {
  const plain = { shape, width: width - 2 * gap, height: height - 2 * gap, x: gap, z: gap };
  if (!shape || !gap) return plain;
  if (shape.shapeType === "arched") {
    // the same centre, a smaller radius
    const half = width / 2;
    const rise = shape.archHeight;
    const radius = (half * half / rise + rise) / 2 - gap;
    const archHeight = radius - Math.sqrt(Math.max(0, radius ** 2 - (half - gap) ** 2));
    return { ...plain, shape: { ...shape, archHeight: Math.round(archHeight * 10) / 10 } };
  }
  if (shape.shapeType === "elliptical")
    return { ...plain, shape: { ...shape, ellipseRx: shape.ellipseRx - gap, ellipseRy: shape.ellipseRy - gap } };
  if (shape.shapeType !== "polygon") return plain;
  const points = inset(shape.polygonPoints, gap);
  if (points.length < 3) return plain;
  const [xs, ys] = [0, 1].map((k) => points.map((p) => p[k]));
  const [x, y, X, Y] = [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)];
  // whole millimetres outside, as a frame has them
  const [w, h] = [Math.round(X - x), Math.round(Y - y)];
  const polygonPoints = points.map(([p, q]) => [((p - x) * w) / (X - x), ((q - y) * h) / (Y - y)].map((v) => Math.round(v * 10) / 10));
  return { shape: { ...shape, polygonPoints }, width: w, height: h, x, z: height - Y };
}

const NAMES = { arched: "Getoogd", round: "Rond", elliptical: "Ellips", trapezoid: "Trapezium", arched_trapezoid: "Getoogd trapezium", triangle: "Driehoek", polygon: "Vrije contour" };
export const shapeName = (shape) => NAMES[shape?.shapeType] ?? "";
