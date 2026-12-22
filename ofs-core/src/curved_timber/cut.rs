//! Cutting a closed outline along an open line of straight and round parts,
//! and a smooth line through given points.
use super::{Contour, Point, Segment};
use std::f64::consts::TAU;

const NEAR: f64 = 1e-6;

pub(crate) fn line(from: Point, to: Point) -> Segment {
    Segment::Line { from, to }
}

fn gap(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Where on `s` the point `p` of its line or circle lies, 0 to 1.
fn place(s: &Segment, p: Point) -> Option<f64> {
    if gap(s.from(), p) < NEAR {
        return Some(0.0);
    }
    if gap(s.to(), p) < NEAR {
        return Some(1.0);
    }
    let t = match s {
        Segment::Line { from, to } => {
            let d = [to[0] - from[0], to[1] - from[1]];
            ((p[0] - from[0]) * d[0] + (p[1] - from[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1])
        }
        Segment::Arc { center, start_angle, sweep_angle, .. } => {
            let a = (p[1] - center[1]).atan2(p[0] - center[0]);
            ((a - start_angle) * sweep_angle.signum()).rem_euclid(TAU) / sweep_angle.abs()
        }
    };
    (0.0..=1.0).contains(&t).then_some(t)
}

/// The points two parts have in common, as their places on both.
fn meetings(a: &Segment, b: &Segment) -> Vec<(f64, f64, Point)> {
    let with_circle = |l: &Segment, c: Point, r: f64| -> Vec<Point> {
        let (p, q) = (l.from(), l.to());
        let length = gap(p, q);
        if length < 1e-12 {
            return Vec::new();
        }
        let d = [(q[0] - p[0]) / length, (q[1] - p[1]) / length];
        let along = (c[0] - p[0]) * d[0] + (c[1] - p[1]) * d[1];
        let foot = [p[0] + d[0] * along, p[1] + d[1] * along];
        let h = gap(foot, c);
        if h > r {
            return Vec::new();
        }
        let half = ((r - h) * (r + h)).sqrt();
        vec![[foot[0] - d[0] * half, foot[1] - d[1] * half], [foot[0] + d[0] * half, foot[1] + d[1] * half]]
    };
    let points = match (a, b) {
        (Segment::Line { from: p, to: q }, Segment::Line { from: r, to: s }) => {
            let (d, e) = ([q[0] - p[0], q[1] - p[1]], [s[0] - r[0], s[1] - r[1]]);
            let cross = d[0] * e[1] - d[1] * e[0];
            if cross.abs() < 1e-12 * gap(*p, *q) * gap(*r, *s) {
                Vec::new()
            } else {
                let w = [r[0] - p[0], r[1] - p[1]];
                let t = (w[0] * e[1] - w[1] * e[0]) / cross;
                vec![[p[0] + d[0] * t, p[1] + d[1] * t]]
            }
        }
        (Segment::Line { .. }, Segment::Arc { center, radius, .. }) => with_circle(a, *center, *radius),
        (Segment::Arc { center, radius, .. }, Segment::Line { .. }) => with_circle(b, *center, *radius),
        (Segment::Arc { center: c, radius: r, .. }, Segment::Arc { center: k, radius: s, .. }) => {
            let apart = gap(*c, *k);
            if apart < 1e-9 || apart > r + s || apart < (r - s).abs() {
                Vec::new()
            } else {
                let along = (r * r - s * s + apart * apart) / (2.0 * apart);
                let half = (r * r - along * along).max(0.0).sqrt();
                let d = [(k[0] - c[0]) / apart, (k[1] - c[1]) / apart];
                let foot = [c[0] + d[0] * along, c[1] + d[1] * along];
                vec![[foot[0] - d[1] * half, foot[1] + d[0] * half], [foot[0] + d[1] * half, foot[1] - d[0] * half]]
            }
        }
    };
    points.into_iter().filter_map(|p| Some((place(a, p)?, place(b, p)?, p))).collect()
}

/// The part of a chain between two places, each the number of a part and how
/// far along it.
fn between(chain: &[Segment], from: (usize, f64), to: (usize, f64)) -> Vec<Segment> {
    (from.0..=to.0)
        .filter_map(|i| {
            let a = if i == from.0 { from.1 } else { 0.0 };
            let b = if i == to.0 { to.1 } else { 1.0 };
            let part = chain[i].section(a, b);
            (b > a && part.length() > 1e-7).then_some(part)
        })
        .collect()
}

/// The part of a closed outline from one place on to the next, in its own
/// direction.
fn round(outline: &Contour, from: (usize, f64), to: (usize, f64)) -> Vec<Segment> {
    let n = outline.segments.len();
    let ahead = to.0 > from.0 || (to.0 == from.0 && to.1 >= from.1);
    if ahead {
        return between(&outline.segments, from, to);
    }
    let mut parts = between(&outline.segments, from, (n - 1, 1.0));
    parts.extend(between(&outline.segments, (0, 0.0), to));
    parts
}

pub(crate) fn reversed(parts: &[Segment]) -> Vec<Segment> {
    parts.iter().rev().map(|s| s.section(1.0, 0.0)).collect()
}

/// A line that runs down through a closed clockwise outline: where it enters
/// and leaves it.
pub(crate) struct Crossing {
    /// On the outline, as the number of a part and how far along it.
    enter: (usize, f64),
    leave: (usize, f64),
    /// The line inside the outline, downward.
    pub inside: Vec<Segment>,
}

/// `None` where the line does not cross the outline exactly once.
pub(crate) fn crossing(outline: &Contour, chain: &[Segment]) -> Option<Crossing> {
    let mut found: Vec<((usize, f64), (usize, f64), Point)> = Vec::new();
    for (i, s) in outline.segments.iter().enumerate() {
        for (j, c) in chain.iter().enumerate() {
            for (t, u, p) in meetings(s, c) {
                if found.iter().all(|f| gap(f.2, p) > NEAR * 10.0) {
                    found.push(((i, t), (j, u), p));
                }
            }
        }
    }
    found.sort_by(|a, b| (a.1 .0 as f64 + a.1 .1).total_cmp(&(b.1 .0 as f64 + b.1 .1)));
    let [a, b] = &found[..] else { return None };
    let inside = between(chain, a.1, b.1);
    (!inside.is_empty()).then_some(Crossing { enter: a.0, leave: b.0, inside })
}

fn closed(parts: Vec<Segment>) -> Option<Contour> {
    let contour = Contour { segments: parts };
    let twice: f64 = contour.segments.iter().map(|s| {
        // an arc bulges out of its chord by a segment of the circle
        let (a, b) = (s.from(), s.to());
        let cap = match s {
            Segment::Arc { radius, sweep_angle, .. } => radius * radius * (sweep_angle - sweep_angle.sin()),
            Segment::Line { .. } => 0.0,
        };
        a[0] * b[1] - b[0] * a[1] + cap
    }).sum();
    (contour.segments.len() >= 2 && twice > 2.0).then_some(contour)
}

/// What lies to the right of the line, or to the left of it.
pub(crate) fn half(outline: &Contour, chain: &[Segment], right: bool) -> Option<Contour> {
    let c = crossing(outline, chain)?;
    closed(if right {
        let mut parts = round(outline, c.enter, c.leave);
        parts.extend(reversed(&c.inside));
        parts
    } else {
        let mut parts = round(outline, c.leave, c.enter);
        parts.extend(c.inside);
        parts
    })
}

/// The strip between two lines: its outline, its top and its bottom, both
/// from left to right.
pub(crate) fn strip(outline: &Contour, left: &[Segment], right: &[Segment]) -> Option<(Contour, Vec<Segment>, Vec<Segment>)> {
    let (l, r) = (crossing(outline, left)?, crossing(outline, right)?);
    let (top, bottom) = (round(outline, l.enter, r.enter), round(outline, r.leave, l.leave));
    // the two lines must not have changed places on the way
    let whole = |parts: &[Segment]| parts.iter().map(Segment::length).sum::<f64>();
    if top.is_empty() || bottom.is_empty() || whole(&top) + whole(&bottom) > outline.perimeter() * 0.75 {
        return None;
    }
    let mut parts = reversed(&l.inside);
    parts.extend(top.iter().cloned());
    parts.extend(r.inside);
    parts.extend(bottom.iter().cloned());
    Some((closed(parts)?, top, reversed(&bottom)))
}

/// A part moved to the right of its own direction of travel (downward: to the
/// right in the elevation).
pub(crate) fn beside(s: &Segment, shift: f64) -> Option<Segment> {
    Some(match s {
        Segment::Line { from, to } => {
            let l = gap(*from, *to);
            let n = [(to[1] - from[1]) / l * shift, -(to[0] - from[0]) / l * shift];
            line([from[0] + n[0], from[1] + n[1]], [to[0] + n[0], to[1] + n[1]])
        }
        Segment::Arc { center, radius, start_angle, sweep_angle, .. } => {
            let r = radius + sweep_angle.signum() * shift;
            if r < 1.0 {
                return None;
            }
            let at = |a: f64| [center[0] + r * a.cos(), center[1] + r * a.sin()];
            Segment::Arc { from: at(*start_angle), to: at(start_angle + sweep_angle), center: *center, radius: r, start_angle: *start_angle, sweep_angle: *sweep_angle }
        }
    })
}

/// The direction at the start or the end of a part.
pub(crate) fn heading(s: &Segment, at_end: bool) -> Point {
    match s {
        Segment::Line { from, to } => {
            let l = gap(*from, *to);
            [(to[0] - from[0]) / l, (to[1] - from[1]) / l]
        }
        Segment::Arc { start_angle, sweep_angle, .. } => {
            let a = start_angle + if at_end { *sweep_angle } else { 0.0 };
            let turn = sweep_angle.signum();
            [-a.sin() * turn, a.cos() * turn]
        }
    }
}

/// The arc from `p` along `t` to `q`, or a straight line.
fn arc_along(p: Point, t: Point, q: Point) -> Segment {
    let c = [q[0] - p[0], q[1] - p[1]];
    let (cross, dot) = (t[0] * c[1] - t[1] * c[0], t[0] * c[0] + t[1] * c[1]);
    // flatter than a tenth of a millimetre over its length counts as straight
    if cross.abs() < 1e-9 * (c[0] * c[0] + c[1] * c[1]).max(1.0) {
        return line(p, q);
    }
    let r = (c[0] * c[0] + c[1] * c[1]) / (2.0 * cross);
    let center = [p[0] - t[1] * r, p[1] + t[0] * r];
    Segment::Arc {
        from: p,
        to: q,
        center,
        radius: r.abs(),
        start_angle: (p[1] - center[1]).atan2(p[0] - center[0]),
        sweep_angle: 2.0 * cross.atan2(dot),
    }
}

fn unit(v: Point) -> Point {
    let l = v[0].hypot(v[1]).max(1e-12);
    [v[0] / l, v[1] / l]
}

/// A smooth line of arcs through the points: at each point it runs on
/// without a bend. Two arcs lie between each pair.
pub(crate) fn smooth(points: &[Point]) -> Vec<Segment> {
    let n = points.len();
    if n < 2 {
        return Vec::new();
    }
    if n == 2 {
        return vec![line(points[0], points[1])];
    }
    let leg = |i: usize| [points[i + 1][0] - points[i][0], points[i + 1][1] - points[i][1]];
    let mut along = vec![[0.0, 1.0]; n];
    for i in 1..n - 1 {
        let (u, v) = (leg(i - 1), leg(i));
        let (a, b) = (u[0] * u[0] + u[1] * u[1], v[0] * v[0] + v[1] * v[1]);
        // the direction of the circle through the point and its neighbours
        along[i] = unit([u[0] * b + v[0] * a, u[1] * b + v[1] * a]);
    }
    let mirrored = |t: Point, chord: Point| {
        let c = unit(chord);
        let d = 2.0 * (t[0] * c[0] + t[1] * c[1]);
        unit([d * c[0] - t[0], d * c[1] - t[1]])
    };
    along[0] = mirrored(along[1], leg(0));
    along[n - 1] = mirrored(along[n - 2], leg(n - 2));
    let mut out: Vec<Segment> = Vec::new();
    let mut add = |s: Segment| {
        if s.length() < 1e-6 {
            return;
        }
        // one circle that runs on is one part
        if let (Some(Segment::Arc { center: c, radius: r, sweep_angle: w, to, .. }), Segment::Arc { center, radius, sweep_angle, to: end, .. }) = (out.last_mut(), &s) {
            if gap(*c, *center) < 1e-3 && (*r - radius).abs() < 1e-3 && w.signum() == sweep_angle.signum() {
                *w += sweep_angle;
                *to = *end;
                return;
            }
        }
        out.push(s);
    };
    for i in 0..n - 1 {
        let (p, q, s, t, v) = (points[i], points[i + 1], along[i], along[i + 1], leg(i));
        let sum = [s[0] + t[0], s[1] + t[1]];
        let a = 2.0 * (1.0 - (s[0] * t[0] + s[1] * t[1]));
        let b = 2.0 * (v[0] * sum[0] + v[1] * sum[1]);
        let c = v[0] * v[0] + v[1] * v[1];
        let d = if a < 1e-9 { c / b } else { 2.0 * c / (b + (b * b + 4.0 * a * c).sqrt()) };
        let (g, h) = ([p[0] + s[0] * d, p[1] + s[1] * d], [q[0] - t[0] * d, q[1] - t[1] * d]);
        let m = [(g[0] + h[0]) / 2.0, (g[1] + h[1]) / 2.0];
        add(arc_along(p, s, m));
        add(arc_along(m, unit([h[0] - g[0], h[1] - g[1]]), q));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square() -> Contour {
        Contour { segments: vec![line([0.0, 0.0], [100.0, 0.0]), line([100.0, 0.0], [100.0, 200.0]), line([100.0, 200.0], [0.0, 200.0]), line([0.0, 200.0], [0.0, 0.0])] }
    }

    #[test]
    fn a_smooth_line_passes_its_points_without_a_bend_and_a_circle_stays_a_circle() {
        let points = [[0.0, 0.0], [30.0, 100.0], [-20.0, 220.0], [10.0, 300.0]];
        let run = smooth(&points);
        for p in points {
            assert!(run.iter().any(|s| gap(s.from(), p) < 1e-6 || gap(s.to(), p) < 1e-6));
        }
        for pair in run.windows(2) {
            assert!(gap(pair[0].to(), pair[1].from()) < 1e-6);
            let (a, b) = (heading(&pair[0], true), heading(&pair[1], false));
            assert!((a[0] * b[1] - a[1] * b[0]).abs() < 1e-6, "{pair:?}");
        }
        let on = |a: f64| [500.0 * a.cos(), 500.0 * a.sin()];
        let circle = smooth(&[on(0.1), on(0.3), on(0.6), on(0.8)]);
        assert_eq!(circle.len(), 1, "{circle:?}");
        assert!(matches!(circle[0], Segment::Arc { radius, .. } if (radius - 500.0).abs() < 1e-6));
    }

    #[test]
    fn a_line_cuts_an_outline_in_two_that_fill_it() {
        let chain = [line([50.0, -100.0], [50.0, 0.0]), arc_along([50.0, 0.0], [0.0, 1.0], [70.0, 120.0]), line([70.0, 120.0], [70.0, 400.0])];
        let whole = square();
        let (l, r) = (half(&whole, &chain, false).unwrap(), half(&whole, &chain, true).unwrap());
        assert!((l.area() + r.area() - whole.area()).abs() < 1e-6);
        assert!(l.area() > r.area());
        // a line that does not run right through it cuts nothing
        assert!(crossing(&whole, &chain[..1]).is_none());
        let straight = [line([50.0, -100.0], [50.0, 400.0])];
        let side = |d| [beside(&straight[0], d).unwrap()];
        let (piece, top, bottom) = strip(&whole, &side(-10.0), &side(10.0)).unwrap();
        assert!((piece.area() - 4000.0).abs() < 1e-6);
        assert_eq!((top[0].from(), top[0].to()), ([40.0, 0.0], [60.0, 0.0]));
        assert_eq!((bottom[0].from(), bottom[0].to()), ([40.0, 200.0], [60.0, 200.0]));
    }
}
