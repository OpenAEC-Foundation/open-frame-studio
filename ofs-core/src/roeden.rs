//! Roeden (glazing bars) per vak (#17): a pattern of bars laid over the glass
//! of one cell: a grid, a fan in an arched light, or lines of the user's own.
//!
//! A pattern is kept with the cell; the bars it makes are worked out against
//! the daylight opening of that cell, so they follow its size and stop at its
//! edge, also where the edge is an arch. Coordinates are those of the front
//! elevation: mm, y down.

use crate::curved_contour::Contour;
use crate::geometry::Rect2D;
use serde::{Deserialize, Serialize};

/// The bars of one cell.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Roeden {
    pub pattern: RoedePattern,
    /// How the bars are made.
    #[serde(default)]
    pub kind: RoedeKind,
    /// The visible width of a bar, in mm.
    #[serde(default = "default_width")]
    pub width_mm: f64,
    /// Grid: the number of upright bars and of lying bars.
    #[serde(default)]
    pub vertical: u8,
    #[serde(default)]
    pub horizontal: u8,
    /// Fan: the number of rays from the middle of the sill of the light, and
    /// of rings around it.
    #[serde(default)]
    pub rays: u8,
    #[serde(default)]
    pub rings: u8,
    /// Free: the user's own lines, each a run of points 0..1 across and down
    /// the daylight opening, so they follow its size.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<Vec<[f64; 2]>>,
}

fn default_width() -> f64 {
    22.0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoedePattern {
    /// Upright and lying bars, evenly spread.
    Grid,
    /// Waaier: rays and rings from the middle of the sill of the light.
    Fan,
    /// The user's own lines.
    Free,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoedeKind {
    /// Opgelegd: a bar stuck on the pane, inside and out.
    #[default]
    Applied,
    /// Tussen het glas: a bar in the cavity of the unit.
    InCavity,
    /// Glasdelend: a true bar that divides the glass into panes.
    Dividing,
}

impl RoedeKind {
    pub fn label_nl(self) -> &'static str {
        match self {
            Self::Applied => "Opgelegd",
            Self::InCavity => "Tussen het glas",
            Self::Dividing => "Glasdelend",
        }
    }
}

/// The most bars of one direction, rays or rings a pattern may ask for.
pub const MAX_BARS: u8 = 12;
/// The most lines and points of a free pattern.
pub const MAX_LINES: usize = 60;
pub const MAX_POINTS: usize = 400;

impl Roeden {
    /// A pattern that can be made: a sane bar width, counts within reason and
    /// lines of real numbers.
    pub fn check(&self) -> Result<(), String> {
        if !(self.width_mm.is_finite() && (4.0..=120.0).contains(&self.width_mm)) {
            return Err("Roeden: geef een roedebreedte tussen 4 en 120 mm".into());
        }
        if [self.vertical, self.horizontal, self.rays, self.rings].iter().any(|n| *n > MAX_BARS) {
            return Err(format!("Roeden: ten hoogste {MAX_BARS} roeden per richting"));
        }
        if self.lines.len() > MAX_LINES || self.lines.iter().any(|l| l.len() > MAX_POINTS) {
            return Err(format!("Roeden: ten hoogste {MAX_LINES} lijnen van {MAX_POINTS} punten"));
        }
        if self.lines.iter().flatten().flatten().any(|v| !v.is_finite()) {
            return Err("Roeden: een lijn heeft een punt dat geen getal is".into());
        }
        Ok(())
    }

    /// The bars this pattern makes in a daylight opening: `day` is its box and
    /// `edge` its outline where that is not the box itself (an arched light).
    /// Each bar stops at the edge; a bar that an edge cuts in two is two bars.
    pub fn bars(&self, day: &Rect2D, edge: Option<&Contour>) -> Vec<RoedeBar> {
        if !(day.width > 0.0 && day.height > 0.0) || self.check().is_err() {
            return Vec::new();
        }
        let outline = match edge {
            Some(contour) => polygon_of(contour),
            None => vec![
                [day.x, day.y],
                [day.x + day.width, day.y],
                [day.x + day.width, day.y + day.height],
                [day.x, day.y + day.height],
            ],
        };
        if outline.len() < 3 {
            return Vec::new();
        }
        self.runs(day)
            .into_iter()
            .flat_map(|(run, curved)| clipped(&run, &outline).into_iter().map(move |points| (points, curved)))
            .filter_map(|(points, curved)| {
                let length_mm: f64 = points.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum();
                (length_mm >= MIN_BAR).then_some(RoedeBar { points, length_mm, curved })
            })
            .collect()
    }

    /// The centre lines of the pattern in the box of a daylight opening, as
    /// they are drawn before the edge of the opening cuts them off, and
    /// whether each is bent.
    fn runs(&self, day: &Rect2D) -> Vec<(Vec<[f64; 2]>, bool)> {
        let (left, top, right, bottom) = (day.x, day.y, day.x + day.width, day.y + day.height);
        let mut runs: Vec<(Vec<[f64; 2]>, bool)> = Vec::new();
        match self.pattern {
            RoedePattern::Grid => {
                for i in 1..=self.vertical {
                    let x = left + day.width * f64::from(i) / f64::from(self.vertical + 1);
                    runs.push((vec![[x, top], [x, bottom]], false));
                }
                for i in 1..=self.horizontal {
                    let y = top + day.height * f64::from(i) / f64::from(self.horizontal + 1);
                    runs.push((vec![[left, y], [right, y]], false));
                }
            }
            RoedePattern::Fan => {
                // from the middle of the sill of the light, over the half turn above it
                let centre = [left + day.width / 2.0, bottom];
                let reach = day.width.hypot(day.height);
                for i in 1..=self.rays {
                    let angle = std::f64::consts::PI * f64::from(i) / f64::from(self.rays + 1);
                    let end = [centre[0] + reach * angle.cos(), centre[1] - reach * angle.sin()];
                    runs.push((vec![centre, end], false));
                }
                let radius = (day.width / 2.0).min(day.height);
                for j in 1..=self.rings {
                    let r = radius * f64::from(j) / f64::from(self.rings + 1);
                    let ring = (0..=RING_STEPS)
                        .map(|k| {
                            let angle = std::f64::consts::PI * k as f64 / RING_STEPS as f64;
                            [centre[0] + r * angle.cos(), centre[1] - r * angle.sin()]
                        })
                        .collect();
                    runs.push((ring, true));
                }
            }
            RoedePattern::Free => {
                for line in self.lines.iter().filter(|l| l.len() >= 2) {
                    let points: Vec<[f64; 2]> =
                        line.iter().map(|p| [left + p[0] * day.width, top + p[1] * day.height]).collect();
                    let curved = points.len() > 2;
                    runs.push((points, curved));
                }
            }
        }
        runs
    }

    /// The glass of the panes that true bars divide a daylight opening into,
    /// for any pattern and any opening: `day` is its box and `edge` its
    /// outline where that is not the box itself. Each pane is the outline of
    /// its glass: `rebate` beyond the edge of the opening, and beyond the
    /// side of a bar as far as the bar leaves it (half its width less the
    /// rebate inside the pane's own edge). `None` where the bars are not
    /// glasdelend or do not divide the opening into at least two panes.
    pub fn divided_panes(&self, day: &Rect2D, edge: Option<&Contour>, rebate: f64) -> Option<Vec<Contour>> {
        if self.kind != RoedeKind::Dividing || self.check().is_err() || !(day.width > 0.0 && day.height > 0.0) {
            return None;
        }
        let outline = match edge {
            Some(contour) => polygon_of(contour),
            None => vec![
                [day.x, day.y],
                [day.x + day.width, day.y],
                [day.x + day.width, day.y + day.height],
                [day.x, day.y + day.height],
            ],
        };
        if outline.len() < 3 {
            return None;
        }
        let mut segments: Vec<([f64; 2], [f64; 2], bool)> = Vec::new();
        for i in 0..outline.len() {
            segments.push((outline[i], outline[(i + 1) % outline.len()], true));
        }
        for (run, _) in self.runs(day) {
            for pair in run.windows(2) {
                segments.push((pair[0], pair[1], false));
            }
        }
        let inward = self.width_mm / 2.0 - rebate;
        // where the sides of a pane are bent they are bent about one of
        // these: the middle of a fan, or the centre of an arc of the edge
        let mut centres: Vec<[f64; 2]> = Vec::new();
        if self.pattern == RoedePattern::Fan {
            centres.push([day.x + day.width / 2.0, day.y + day.height]);
        }
        for segment in edge.iter().flat_map(|c| &c.segments) {
            if let crate::curved_contour::Segment::Arc { center, .. } = segment {
                if !centres.iter().any(|c| (c[0] - center[0]).hypot(c[1] - center[1]) < 1e-6) {
                    centres.push(*center);
                }
            }
        }
        let panes: Vec<Contour> = planar_faces(&segments)
            .into_iter()
            .filter(|face| face_inside(face, &outline))
            .filter_map(|face| offset_face(&face, rebate, inward))
            .filter(|pane| polygon_area(pane) >= MIN_PANE_MM2)
            .map(|pane| with_arcs(&pane, &centres))
            .collect();
        (panes.len() >= 2).then_some(panes)
    }
}

/// A pane smaller than this is no pane: a sliver between bars, in mm2.
const MIN_PANE_MM2: f64 = 400.0;
/// Points closer than this are one point, in mm.
const SNAP: f64 = 0.01;

/// How far a corner may lie from a circle and still be on it, in mm: the
/// sides of a bent bar are walked in short straight steps.
const ON_ARC: f64 = 0.6;

/// The outline of a pane with its bent sides as arcs: a run of at least four
/// corners that lie on one circle about one of `centres` becomes one arc
/// from the first to the last of them; the rest stays straight.
fn with_arcs(pane: &[[f64; 2]], centres: &[[f64; 2]]) -> Contour {
    use crate::curved_contour::Segment;
    let n = pane.len();
    let line = |a: [f64; 2], b: [f64; 2]| Segment::Line { from: a, to: b };
    // the longest run of corners on one circle, wherever it begins
    let mut best: Option<(usize, usize, [f64; 2], f64)> = None; // start, corners, centre, radius
    for centre in centres {
        let distance = |i: usize| (pane[i % n][0] - centre[0]).hypot(pane[i % n][1] - centre[1]);
        for start in 0..n {
            let radius = distance(start);
            // only from where the run begins
            if radius < 1.0 || (distance(start + n - 1) - radius).abs() <= ON_ARC {
                continue;
            }
            let mut count = 1;
            while count < n && (distance(start + count) - radius).abs() <= ON_ARC {
                count += 1;
            }
            if count >= 4 && best.is_none_or(|b| count > b.1) {
                let mean = (0..count).map(|k| distance(start + k)).sum::<f64>() / count as f64;
                best = Some((start, count, *centre, mean));
            }
        }
    }
    let Some((start, count, centre, radius)) = best else {
        return Contour { segments: (0..n).map(|k| line(pane[k], pane[(k + 1) % n])).collect() };
    };
    let angle = |p: [f64; 2]| (p[1] - centre[1]).atan2(p[0] - centre[0]);
    // the turn from corner to corner, each less than half a turn
    let sweep: f64 = (0..count - 1)
        .map(|k| {
            let d = angle(pane[(start + k + 1) % n]) - angle(pane[(start + k) % n]);
            (d + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI
        })
        .sum();
    let (from, to) = (pane[start % n], pane[(start + count - 1) % n]);
    let mut segments = vec![Segment::Arc { from, to, center: centre, radius, start_angle: angle(from), sweep_angle: sweep }];
    // the rest of the outline, from the end of the arc round to its start;
    // a second bent side in it is found the same way
    let rest: Vec<[f64; 2]> = (0..=n - count + 1).map(|k| pane[(start + count - 1 + k) % n]).collect();
    if rest.len() >= 5 {
        let mut open = with_arcs_open(&rest, centres);
        segments.append(&mut open);
    } else {
        segments.extend(rest.windows(2).map(|w| line(w[0], w[1])));
    }
    Contour { segments: segments.into_iter().filter(|s| s.length() > 1e-9).collect() }
}

/// As [`with_arcs`] for an open run of corners: its segments from the first
/// corner to the last.
fn with_arcs_open(run: &[[f64; 2]], centres: &[[f64; 2]]) -> Vec<crate::curved_contour::Segment> {
    use crate::curved_contour::Segment;
    let line = |a: [f64; 2], b: [f64; 2]| Segment::Line { from: a, to: b };
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < run.len() {
        let mut taken = None;
        for centre in centres {
            let distance = |k: usize| (run[k][0] - centre[0]).hypot(run[k][1] - centre[1]);
            let radius = distance(i);
            if radius < 1.0 {
                continue;
            }
            let mut end = i;
            while end + 1 < run.len() && (distance(end + 1) - radius).abs() <= ON_ARC {
                end += 1;
            }
            if end - i + 1 >= 4 && taken.is_none_or(|(e, _, _): (usize, [f64; 2], f64)| end > e) {
                let mean = (i..=end).map(distance).sum::<f64>() / (end - i + 1) as f64;
                taken = Some((end, *centre, mean));
            }
        }
        match taken {
            Some((end, centre, radius)) => {
                let angle = |p: [f64; 2]| (p[1] - centre[1]).atan2(p[0] - centre[0]);
                let sweep: f64 = (i..end)
                    .map(|k| {
                        let d = angle(run[k + 1]) - angle(run[k]);
                        (d + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI
                    })
                    .sum();
                out.push(Segment::Arc { from: run[i], to: run[end], center: centre, radius, start_angle: angle(run[i]), sweep_angle: sweep });
                i = end;
            }
            None => {
                out.push(line(run[i], run[i + 1]));
                i += 1;
            }
        }
    }
    out
}

fn polygon_area(points: &[[f64; 2]]) -> f64 {
    signed_area(points).abs()
}

fn signed_area(points: &[[f64; 2]]) -> f64 {
    let n = points.len();
    (0..n).map(|i| points[i][0] * points[(i + 1) % n][1] - points[(i + 1) % n][0] * points[i][1]).sum::<f64>() / 2.0
}

/// A face of the drawing: its corners in order, each with whether the edge
/// that leaves it lies on the edge of the opening (else on a bar).
type Face = Vec<([f64; 2], bool)>;

/// The closed faces that `segments` (from, to, on the edge of the opening)
/// divide the plane into. Lines that end in the open, enclosing nothing, are
/// left out; the unbounded face around everything is not a face.
fn planar_faces(segments: &[([f64; 2], [f64; 2], bool)]) -> Vec<Face> {
    // every segment cut where another crosses or touches it
    let mut cuts: Vec<Vec<f64>> = vec![vec![0.0, 1.0]; segments.len()];
    for i in 0..segments.len() {
        for j in (i + 1)..segments.len() {
            let (a, b, _) = segments[i];
            let (c, d, _) = segments[j];
            let (r, q) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
            let cross = r[0] * q[1] - r[1] * q[0];
            let (len_r, len_q) = (r[0].hypot(r[1]), q[0].hypot(q[1]));
            if len_r < SNAP || len_q < SNAP || cross.abs() < 1e-9 * len_r * len_q {
                continue;
            }
            let w = [c[0] - a[0], c[1] - a[1]];
            let t = (w[0] * q[1] - w[1] * q[0]) / cross;
            let u = (w[0] * r[1] - w[1] * r[0]) / cross;
            let (slack_t, slack_u) = (SNAP / len_r, SNAP / len_q);
            if t >= -slack_t && t <= 1.0 + slack_t && u >= -slack_u && u <= 1.0 + slack_u {
                cuts[i].push(t.clamp(0.0, 1.0));
                cuts[j].push(u.clamp(0.0, 1.0));
            }
        }
    }
    // the pieces between the cuts, between points snapped together
    let mut nodes: Vec<[f64; 2]> = Vec::new();
    let mut index = std::collections::HashMap::<(i64, i64), usize>::new();
    let mut node = |p: [f64; 2]| {
        let key = ((p[0] / SNAP).round() as i64, (p[1] / SNAP).round() as i64);
        *index.entry(key).or_insert_with(|| {
            nodes.push(p);
            nodes.len() - 1
        })
    };
    let mut edges = std::collections::BTreeMap::<(usize, usize), bool>::new();
    for (i, (a, b, on_edge)) in segments.iter().enumerate() {
        let mut at = cuts[i].clone();
        at.sort_by(f64::total_cmp);
        for pair in at.windows(2) {
            if pair[1] - pair[0] <= 0.0 {
                continue;
            }
            let point = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            let (u, v) = (node(point(pair[0])), node(point(pair[1])));
            if u != v {
                *edges.entry((u.min(v), u.max(v))).or_insert(false) |= *on_edge;
            }
        }
    }
    // take away what ends in the open
    loop {
        let mut degree = vec![0usize; nodes.len()];
        for (u, v) in edges.keys() {
            degree[*u] += 1;
            degree[*v] += 1;
        }
        let before = edges.len();
        edges.retain(|(u, v), _| degree[*u] > 1 && degree[*v] > 1);
        if edges.len() == before {
            break;
        }
    }
    // around every point its neighbours by direction; a face is walked by
    // always taking the next edge round the point it arrives at
    let mut around: Vec<Vec<usize>> = vec![Vec::new(); nodes.len()];
    for (u, v) in edges.keys() {
        around[*u].push(*v);
        around[*v].push(*u);
    }
    for (u, list) in around.iter_mut().enumerate() {
        let from = nodes[u];
        list.sort_by(|a, b| {
            let angle = |n: &usize| (nodes[*n][1] - from[1]).atan2(nodes[*n][0] - from[0]);
            angle(a).total_cmp(&angle(b))
        });
    }
    let mut walked = std::collections::HashSet::<(usize, usize)>::new();
    let mut faces: Vec<(Face, f64)> = Vec::new();
    for (&(a, b), _) in &edges {
        for (start, second) in [(a, b), (b, a)] {
            if walked.contains(&(start, second)) {
                continue;
            }
            let mut face: Face = Vec::new();
            let (mut u, mut v) = (start, second);
            loop {
                walked.insert((u, v));
                face.push((nodes[u], edges[&(u.min(v), u.max(v))]));
                let list = &around[v];
                let Some(at) = list.iter().position(|n| *n == u) else { break };
                let next = list[(at + list.len() - 1) % list.len()];
                (u, v) = (v, next);
                if (u, v) == (start, second) || face.len() > 4 * edges.len() + 4 {
                    break;
                }
            }
            let points: Vec<[f64; 2]> = face.iter().map(|(p, _)| *p).collect();
            let area = signed_area(&points);
            if face.len() >= 3 && area.abs() > 0.0 {
                faces.push((face, area));
            }
        }
    }
    // walked this way the closed faces all turn one way and the unbounded
    // face the other: it is the one whose turn is in the minority
    let positive = faces.iter().filter(|(_, area)| *area > 0.0).count();
    let keep_positive = positive * 2 > faces.len();
    faces.into_iter().filter(|(_, area)| (*area > 0.0) == keep_positive).map(|(face, _)| face).collect()
}

/// A point just inside `face`, beside the middle of its first edge.
fn point_in_face(face: &Face) -> [f64; 2] {
    let points: Vec<[f64; 2]> = face.iter().map(|(p, _)| *p).collect();
    let (a, b) = (points[0], points[1 % points.len()]);
    let length = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
    let normal = [-(b[1] - a[1]) / length, (b[0] - a[0]) / length];
    let middle = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let beside = |sign: f64| [middle[0] + sign * 0.05 * normal[0], middle[1] + sign * 0.05 * normal[1]];
    if inside(beside(1.0), &points) { beside(1.0) } else { beside(-1.0) }
}

fn face_inside(face: &Face, outline: &[[f64; 2]]) -> bool {
    inside(point_in_face(face), outline)
}

/// The glass of a pane from its face: every edge on the edge of the opening
/// moves `outward` (into the rebate), every edge on a bar moves `inward` (to
/// the side of the bar, less its rebate; a negative `inward` moves it out).
/// `None` where nothing is left.
fn offset_face(face: &Face, outward: f64, inward: f64) -> Option<Vec<[f64; 2]>> {
    // straight on, two edges of one kind are one edge
    let mut corners: Face = Vec::new();
    let n = face.len();
    for i in 0..n {
        let (prev, here, next) = (face[(i + n - 1) % n], face[i], face[(i + 1) % n]);
        let (d0, d1) = ([here.0[0] - prev.0[0], here.0[1] - prev.0[1]], [next.0[0] - here.0[0], next.0[1] - here.0[1]]);
        let (l0, l1) = (d0[0].hypot(d0[1]), d1[0].hypot(d1[1]));
        let straight = l0 > 0.0 && l1 > 0.0 && (d0[0] * d1[1] - d0[1] * d1[0]).abs() < 1e-7 * l0 * l1 && d0[0] * d1[0] + d0[1] * d1[1] > 0.0;
        if !(straight && prev.1 == here.1) {
            corners.push(here);
        }
    }
    if corners.len() < 3 {
        return None;
    }
    let points: Vec<[f64; 2]> = corners.iter().map(|(p, _)| *p).collect();
    // the side of each edge the pane lies on
    let side = if signed_area(&points) > 0.0 { 1.0 } else { -1.0 };
    let n = corners.len();
    // each edge as a point on its moved line and its direction
    let lines: Vec<([f64; 2], [f64; 2])> = (0..n)
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % n]);
            let length = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
            let direction = [(b[0] - a[0]) / length, (b[1] - a[1]) / length];
            // into the pane: to the left of the walk where the area is positive
            let into = [-direction[1] * side, direction[0] * side];
            let by = if corners[i].1 { -outward } else { inward };
            ([a[0] + into[0] * by, a[1] + into[1] * by], direction)
        })
        .collect();
    let pane: Vec<[f64; 2]> = (0..n)
        .map(|i| {
            let ((p, r), (q, s)) = (lines[(i + n - 1) % n], lines[i]);
            let cross = r[0] * s[1] - r[1] * s[0];
            if cross.abs() < 1e-7 {
                return q;
            }
            let t = ((q[0] - p[0]) * s[1] - (q[1] - p[1]) * s[0]) / cross;
            [p[0] + r[0] * t, p[1] + r[1] * t]
        })
        .collect();
    // moved inward past itself, a pane turns inside out: then it is gone
    (signed_area(&pane) * side > 0.0).then_some(pane)
}

impl Roeden {
    /// The daylight sizes (width, height) of the panes that true bars divide
    /// the glass of `day` into, row by row: only for a grid of glasdelende
    /// bars, which is the one pattern whose panes are rectangles. A pane
    /// beside the edge is half a bar wider than one between two bars.
    pub fn panes(&self, day: &Rect2D) -> Option<Vec<(f64, f64)>> {
        if self.kind != RoedeKind::Dividing || self.pattern != RoedePattern::Grid || self.check().is_err() {
            return None;
        }
        if self.vertical == 0 && self.horizontal == 0 {
            return None;
        }
        let spans = |length: f64, bars: u8| -> Vec<f64> {
            let step = length / f64::from(bars + 1);
            (0..=bars)
                .map(|i| step - if bars == 0 { 0.0 } else if i == 0 || i == bars { self.width_mm / 2.0 } else { self.width_mm })
                .collect()
        };
        let (widths, heights) = (spans(day.width, self.vertical), spans(day.height, self.horizontal));
        if widths.iter().chain(&heights).any(|s| *s <= 0.0) {
            return None;
        }
        Some(heights.iter().flat_map(|h| widths.iter().map(move |w| (*w, *h))).collect())
    }
}

impl crate::kozijn::Kozijn {
    /// The glazing bars of the vak `cell` is drawn for: those of its vak in
    /// the free layout, else those of its cell in the grid. In a free layout
    /// whose vakken are not the cells one to one, the cells say nothing.
    pub fn roeden_of<'a>(&'a self, cell: &'a crate::geometry::CellRect) -> Option<&'a Roeden> {
        if let Some(roeden) = cell.vulling.as_ref().and_then(|v| v.roeden()) {
            return Some(roeden);
        }
        if self.layout.as_ref().is_some_and(|tree| tree.leaf_count() != self.cells.len()) {
            return None;
        }
        self.cells.get(cell.cell_index).and_then(|c| c.roeden.as_ref())
    }
}

/// One bar as it lies on the glass: its centre line, its length and whether
/// it is bent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoedeBar {
    pub points: Vec<[f64; 2]>,
    pub length_mm: f64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub curved: bool,
}

/// A ring of a fan is drawn as this many straight steps over its half turn.
const RING_STEPS: usize = 48;
/// A bar shorter than this is no bar: a sliver left by the edge.
const MIN_BAR: f64 = 5.0;
/// How finely a run is walked to find where it crosses the edge, in mm.
const WALK: f64 = 2.0;

/// The outline of a contour as a polygon: its corners, and an arc in steps.
pub(crate) fn polygon_of(contour: &Contour) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for segment in &contour.segments {
        let steps = match segment {
            crate::curved_contour::Segment::Line { .. } => 1,
            crate::curved_contour::Segment::Arc { .. } => ((segment.length() / 8.0).ceil() as usize).clamp(8, 256),
        };
        for k in 0..steps {
            out.push(segment.point(k as f64 / steps as f64));
        }
    }
    out
}

/// Whether `p` lies inside `polygon` (even-odd).
fn inside(p: [f64; 2], polygon: &[[f64; 2]]) -> bool {
    let mut within = false;
    let mut j = polygon.len() - 1;
    for i in 0..polygon.len() {
        let (a, b) = (polygon[i], polygon[j]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            within = !within;
        }
        j = i;
    }
    within
}

/// The parts of `run` that lie inside `polygon`, each ending on its edge.
fn clipped(run: &[[f64; 2]], polygon: &[[f64; 2]]) -> Vec<Vec<[f64; 2]>> {
    // where the edge lies between an inside and an outside point, to a hundredth of a mm
    let crossing = |mut within: [f64; 2], mut beyond: [f64; 2]| {
        for _ in 0..24 {
            let middle = [(within[0] + beyond[0]) / 2.0, (within[1] + beyond[1]) / 2.0];
            if inside(middle, polygon) {
                within = middle;
            } else {
                beyond = middle;
            }
        }
        within
    };
    let mut parts: Vec<Vec<[f64; 2]>> = Vec::new();
    let mut current: Vec<[f64; 2]> = Vec::new();
    let mut previous: Option<([f64; 2], bool)> = None;
    for pair in run.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let length = (b[0] - a[0]).hypot(b[1] - a[1]);
        let steps = ((length / WALK).ceil() as usize).max(1);
        // the first point of the run, then every step of each stretch; the
        // corner itself is kept so a bent line keeps its shape
        let first = usize::from(previous.is_some());
        for k in first..=steps {
            let t = k as f64 / steps as f64;
            let p = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            let now = inside(p, polygon);
            match previous {
                Some((q, was)) if was != now => {
                    let (within, beyond) = if was { (q, p) } else { (p, q) };
                    let edge = crossing(within, beyond);
                    if was {
                        current.push(edge);
                        parts.push(std::mem::take(&mut current));
                    } else {
                        current.push(edge);
                    }
                }
                _ => {}
            }
            // only the ends and the corners of a stretch are kept, not every step
            if now && (k == steps || (previous.is_none() && k == 0)) {
                current.push(p);
            }
            previous = Some((p, now));
        }
    }
    if current.len() >= 2 {
        parts.push(current);
    }
    parts.retain(|part| part.len() >= 2);
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day() -> Rect2D {
        Rect2D { x: 100.0, y: 200.0, width: 800.0, height: 1200.0 }
    }

    fn grid(vertical: u8, horizontal: u8) -> Roeden {
        Roeden { pattern: RoedePattern::Grid, kind: RoedeKind::Applied, width_mm: 22.0, vertical, horizontal, rays: 0, rings: 0, lines: Vec::new() }
    }

    fn near(a: [f64; 2], b: [f64; 2]) {
        assert!((a[0] - b[0]).abs() < 0.05 && (a[1] - b[1]).abs() < 0.05, "{a:?} is not {b:?}");
    }

    #[test]
    fn a_grid_spreads_its_bars_evenly_from_edge_to_edge() {
        let bars = grid(1, 2).bars(&day(), None);
        assert_eq!(bars.len(), 3);
        // the upright one in the middle, over the full height
        near(bars[0].points[0], [500.0, 200.0]);
        near(*bars[0].points.last().unwrap(), [500.0, 1400.0]);
        assert!((bars[0].length_mm - 1200.0).abs() < 0.1);
        // the lying ones at a third and two thirds, over the full width
        near(bars[1].points[0], [100.0, 600.0]);
        near(bars[2].points[0], [100.0, 1000.0]);
        assert!((bars[2].length_mm - 800.0).abs() < 0.1);
        assert!(bars.iter().all(|b| !b.curved && b.points.len() == 2));
    }

    #[test]
    fn no_bars_asked_or_no_opening_gives_none() {
        assert!(grid(0, 0).bars(&day(), None).is_empty());
        assert!(grid(2, 2).bars(&Rect2D { x: 0.0, y: 0.0, width: 0.0, height: 500.0 }, None).is_empty());
    }

    /// An arched light: a half round on a straight sill.
    fn half_round() -> (Rect2D, Contour) {
        use crate::curved_contour::Segment;
        let (cx, cy, r) = (500.0, 700.0, 400.0);
        let contour = Contour {
            segments: vec![
                Segment::Line { from: [cx - r, cy], to: [cx + r, cy] },
                Segment::Arc {
                    from: [cx + r, cy],
                    to: [cx - r, cy],
                    center: [cx, cy],
                    radius: r,
                    start_angle: 0.0,
                    sweep_angle: -std::f64::consts::PI,
                },
            ],
        };
        (Rect2D { x: cx - r, y: cy - r, width: 2.0 * r, height: r }, contour)
    }

    #[test]
    fn the_test_arch_is_an_arch_above_its_sill() {
        let (_, contour) = half_round();
        let top = polygon_of(&contour).iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
        assert!((top - 300.0).abs() < 1.0, "the arc bulges up to y = {top}");
    }

    #[test]
    fn a_fan_in_an_arched_light_has_rays_to_the_arch_and_rings_within_it() {
        let (box_, contour) = half_round();
        let fan = Roeden { pattern: RoedePattern::Fan, kind: RoedeKind::Applied, width_mm: 22.0, vertical: 0, horizontal: 0, rays: 3, rings: 1, lines: Vec::new() };
        let bars = fan.bars(&box_, Some(&contour));
        assert_eq!(bars.len(), 4, "{bars:?}");
        // every ray runs from the middle of the sill to the arch: as long as the radius
        for ray in &bars[..3] {
            assert!(!ray.curved);
            assert!((ray.length_mm - 400.0).abs() < 1.5, "{}", ray.length_mm);
        }
        // the middle ray stands upright
        near(*bars[1].points.last().unwrap(), [500.0, 300.0]);
        // the ring is half a circle of half the radius
        let ring = &bars[3];
        assert!(ring.curved);
        assert!((ring.length_mm - std::f64::consts::PI * 200.0).abs() < 2.0, "{}", ring.length_mm);
    }

    #[test]
    fn a_grid_in_an_arched_light_stops_at_the_arch() {
        let (box_, contour) = half_round();
        let bars = grid(1, 1).bars(&box_, Some(&contour));
        assert_eq!(bars.len(), 2);
        // the upright bar: from the crown to the sill
        assert!((bars[0].length_mm - 400.0).abs() < 1.0, "{}", bars[0].length_mm);
        // the lying bar at half height is a chord: 2 * sqrt(400^2 - 200^2)
        assert!((bars[1].length_mm - 692.82).abs() < 1.5, "{}", bars[1].length_mm);
    }

    #[test]
    fn own_lines_follow_the_opening_and_keep_their_bends() {
        let own = Roeden {
            pattern: RoedePattern::Free, kind: RoedeKind::Dividing, width_mm: 30.0, vertical: 0, horizontal: 0, rays: 0, rings: 0,
            lines: vec![vec![[0.0, 0.0], [1.0, 1.0]], vec![[0.25, 0.5], [0.5, 0.25], [0.75, 0.5]], vec![[0.5, 0.5]]],
        };
        let bars = own.bars(&day(), None);
        assert_eq!(bars.len(), 2, "a line of one point is no bar");
        assert!((bars[0].length_mm - 800.0_f64.hypot(1200.0)).abs() < 0.5);
        assert!(bars[1].curved);
        assert_eq!(bars[1].points.len(), 3);
        near(bars[1].points[1], [500.0, 500.0]);
        // a line that leaves the opening is cut at its edge
        let out = Roeden { lines: vec![vec![[0.5, 0.5], [2.0, 0.5]]], ..own };
        let cut = out.bars(&day(), None);
        assert_eq!(cut.len(), 1);
        assert!((cut[0].length_mm - 400.0).abs() < 0.1, "{}", cut[0].length_mm);
    }

    #[test]
    fn a_pattern_that_cannot_be_made_is_refused_and_makes_no_bars() {
        let mut bad = grid(2, 2);
        bad.width_mm = 0.0;
        assert!(bad.check().is_err());
        assert!(bad.bars(&day(), None).is_empty());
        assert!(grid(13, 0).check().is_err());
        let mut lines = grid(0, 0);
        lines.pattern = RoedePattern::Free;
        lines.lines = vec![vec![[0.0, f64::NAN], [1.0, 1.0]]];
        assert!(lines.check().is_err());
        assert!(grid(12, 12).check().is_ok());
    }

    #[test]
    fn a_pattern_is_kept_under_the_names_the_app_uses() {
        let roeden: Roeden = serde_json::from_str(r#"{"pattern":"fan","rays":5,"rings":2}"#).unwrap();
        assert_eq!((roeden.pattern, roeden.kind, roeden.width_mm, roeden.rays, roeden.rings), (RoedePattern::Fan, RoedeKind::Applied, 22.0, 5, 2));
        let json = serde_json::to_value(grid(2, 1)).unwrap();
        assert_eq!(json["pattern"], "grid");
        assert_eq!(json["widthMm"], 22.0);
        assert_eq!(json["kind"], "applied");
        assert!(json.get("lines").is_none());
    }
}
