//! Where the numbers of a section stand. A number goes in its part where the
//! circle fits and nothing covers it; the numbers of thin parts (a foil, a
//! seal, a pane) stand beside them with a line to the part. No two circles
//! touch.

use crate::connection_section::{SectionShape, SectionTag, ShapeKind};

/// The circle of a number, in mm of the drawing, and the room round it.
const RADIUS: f64 = 5.5;
const APART: f64 = 13.0;

type Point = [f64; 2];

fn distance(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// From a point to the segment `a`-`b`.
fn to_segment(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length2 = dx * dx + dy * dy;
    let t = if length2 == 0.0 { 0.0 } else { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / length2).clamp(0.0, 1.0) };
    distance(p, [a[0] + t * dx, a[1] + t * dy])
}

fn edges(shape: &SectionShape) -> impl Iterator<Item = (Point, Point)> + '_ {
    let n = shape.points.len();
    (0..if shape.line { n.saturating_sub(1) } else { n }).map(move |i| (shape.points[i], shape.points[(i + 1) % n]))
}

fn to_edge(p: Point, shape: &SectionShape) -> f64 {
    edges(shape).map(|(a, b)| to_segment(p, a, b)).fold(f64::INFINITY, f64::min)
}

fn inside(p: Point, shape: &SectionShape) -> bool {
    !shape.line && edges(shape).filter(|(a, b)| (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]).count() % 2 == 1
}

/// The room a point has in its shape, less where a later shape covers it.
fn room(p: Point, shape: &SectionShape, over: &[SectionShape]) -> f64 {
    if !inside(p, shape) {
        return -1.0;
    }
    over.iter().fold(to_edge(p, shape), |least, o| if inside(p, o) { -1.0 } else { least.min(to_edge(p, o)) })
}

pub(crate) fn place(shapes: &[SectionShape]) -> Vec<SectionTag> {
    let mut tags: Vec<SectionTag> = Vec::new();
    let mut thin: Vec<(usize, Point)> = Vec::new();
    for (index, shape) in shapes.iter().enumerate() {
        let (Some(n), false) = (shape.n, shape.points.is_empty()) else { continue };
        let over = &shapes[index + 1..];
        if shape.line {
            // the middle of its longest stretch
            let (a, b) = edges(shape).max_by(|x, y| distance(x.0, x.1).total_cmp(&distance(y.0, y.1))).unwrap_or((shape.points[0], shape.points[0]));
            thin.push((n, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]));
            continue;
        }
        let limit = |i: usize| shape.points.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p[i]), hi.max(p[i])));
        let ((x0, x1), (y0, y1)) = (limit(0), limit(1));
        let steps = |lo: f64, hi: f64| ((hi - lo) / 2.0).ceil().clamp(4.0, 60.0) as usize;
        let (nx, ny) = (steps(x0, x1), steps(y0, y1));
        let middle = [(x0 + x1) / 2.0, (y0 + y1) / 2.0];
        let (mut best, mut score) = (middle, f64::NEG_INFINITY);
        for i in 0..nx {
            for j in 0..ny {
                let p = [x0 + (i as f64 + 0.5) * (x1 - x0) / nx as f64, y0 + (j as f64 + 0.5) * (y1 - y0) / ny as f64];
                let r = room(p, shape, over);
                let taken = tags.iter().any(|t| distance(t.tag, p) < APART);
                // enough room is enough; then the place nearest the middle
                let s = r.min(RADIUS + 2.5) * 10.0 - distance(p, middle) * 0.05 - if taken { 200.0 } else { 0.0 };
                if r > 0.0 && s > score {
                    (best, score) = (p, s);
                }
            }
        }
        // a drawn product may be made of lines only at this spot; the circle covers those
        if score > RADIUS * 10.0 - 12.0 {
            tags.push(SectionTag { n, at: best, tag: best });
        } else {
            thin.push((n, best));
        }
    }
    for (n, at) in thin {
        let mut best: Option<(f64, Point)> = None;
        for ring in 0..18 {
            let radius = 13.0 + ring as f64 * 5.0;
            for step in 0..32 {
                let (sin, cos) = (step as f64 * std::f64::consts::PI / 16.0).sin_cos();
                let p = [at[0] + radius * cos, at[1] + radius * sin];
                if tags.iter().any(|t| distance(t.tag, p) < APART || (t.tag != t.at && to_segment(p, t.at, t.tag) < RADIUS + 1.0) || to_segment(t.tag, at, p) < RADIUS + 1.0) {
                    continue;
                }
                // on an edge it is hard to read; in the white it is easiest
                let near = shapes.iter().map(|s| to_edge(p, s)).fold(f64::INFINITY, f64::min);
                let covered = shapes.iter().any(|s| s.kind != ShapeKind::Cavity && inside(p, s));
                let cost = radius + if near < RADIUS + 0.5 { 25.0 } else { 0.0 } + if covered { 14.0 } else { 0.0 };
                if best.map_or(true, |(least, _)| cost < least) {
                    best = Some((cost, p));
                }
            }
        }
        let tag = best.map_or(at, |(_, p)| p);
        tags.push(SectionTag { n, at, tag });
    }
    let mm = |p: Point| p.map(|v| (v * 10.0).round() / 10.0 + 0.0);
    for t in &mut tags {
        (t.at, t.tag) = (mm(t.at), mm(t.tag));
    }
    tags.sort_by_key(|t| t.n);
    tags
}
