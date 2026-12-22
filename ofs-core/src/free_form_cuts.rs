//! The frame members of a free contour (a zweepslag head, a kielboog, a
//! polygon): the outline is walked once and cut into pieces where it turns
//! a corner. A straight side is a straight member with a mitre at each end;
//! a side that bends is a shaped piece, sawn out of a board.

/// A corner: the outline turns this much at one point, and far more than at
/// the points next to it (a tight bend turns as much at every point).
const CORNER_DEG: f64 = 12.0;
/// A turn this large is a corner whatever lies next to it.
const SHARP_DEG: f64 = 30.0;
/// A bend is not cut where that would leave a piece shorter than this.
const SHORTEST_MM: f64 = 150.0;
/// A straight side this long that runs on into a bend is a member of its own.
const STRAIGHT_MM: f64 = 250.0;
/// A bent side is cut into pieces that each turn no more than this.
const MAX_TURN_DEG: f64 = 90.0;
/// A change of bending direction counts once it has turned this much back.
const INFLECTION_DEG: f64 = 3.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    Sill,
    Left,
    Right,
    Head,
}

// the frame builder measures the finished piece; these sizes serve the tests
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Debug, Clone)]
pub(crate) struct FreeFormPiece {
    pub place: Place,
    /// Along the outer face: the length of a straight member, the developed
    /// length of a shaped one.
    pub net_length_mm: f64,
    /// The saw angle at each end against the length of the piece: 90 is a
    /// square cut.
    pub start_angle_deg: f64,
    pub end_angle_deg: f64,
    /// The board a shaped piece is sawn out of: length along its chord and
    /// width across it. `None` for a straight member.
    pub blank_mm: Option<[f64; 2]>,
    /// The points of its outer face, as indexes into the cleaned outline.
    pub run: Vec<usize>,
    /// The outline turns a corner where the piece starts.
    pub sharp_start: bool,
}

fn sub(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

fn length(v: [f64; 2]) -> f64 {
    v[0].hypot(v[1])
}

/// The signed turn from direction `a` to direction `b`, in degrees.
fn turn(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]).to_degrees()
}

/// The pieces of the frame along `outline` (a closed polygon in frame
/// coordinates, y down), for a frame of face width `face_width`. Empty where
/// the outline is no polygon.
pub(crate) fn pieces(outline: &[[f64; 2]], face_width: f64) -> Vec<FreeFormPiece> {
    // drop repeated points, the closing one included
    let mut points: Vec<[f64; 2]> = Vec::with_capacity(outline.len());
    for p in outline {
        if p.iter().all(|v| v.is_finite()) && points.last().is_none_or(|q| length(sub(*p, *q)) > 1e-6) {
            points.push(*p);
        }
    }
    while points.len() > 1 && length(sub(points[0], points[points.len() - 1])) <= 1e-6 {
        points.pop();
    }
    let n = points.len();
    if n < 3 {
        return Vec::new();
    }
    let area: f64 = (0..n).map(|i| points[i][0] * points[(i + 1) % n][1] - points[(i + 1) % n][0] * points[i][1]).sum();
    if area.abs() < 1e-6 {
        return Vec::new();
    }
    // the inside lies to this side of the direction of travel
    let inward = if area > 0.0 { 1.0 } else { -1.0 };
    let dir = |i: usize| sub(points[(i + 1) % n], points[i % n]);
    // the turn at point i, between the side into it and the side out of it
    let turns: Vec<f64> = (0..n).map(|i| turn(dir(i + n - 1), dir(i))).collect();
    let corner: Vec<bool> = (0..n)
        .map(|i| {
            let t = turns[i].abs();
            let beside = turns[(i + n - 1) % n].abs().max(turns[(i + 1) % n].abs());
            t > SHARP_DEG || (t > CORNER_DEG && t > 3.0 * beside)
        })
        .collect();
    // where a long straight side runs on into a bend without a corner
    let joins_bend: Vec<bool> = (0..n)
        .map(|i| {
            let (before, after) = (length(dir(i + n - 1)), length(dir(i)));
            let (long, short) = (before.max(after), before.min(after));
            !corner[i] && turns[i].abs() > 0.5 && long >= STRAIGHT_MM && long >= 3.0 * short
        })
        .collect();
    // no corner at all: a closed bend, cut in quarters from its highest point
    let first_corner = (0..n)
        .find(|&i| corner[i])
        .unwrap_or_else(|| (0..n).min_by(|&a, &b| points[a][1].total_cmp(&points[b][1])).unwrap_or(0));
    // first the cuts the outline itself asks for: its corners, where a long
    // straight side runs on into a bend, and where a bend turns back
    let mut hard = vec![first_corner];
    let (mut total, mut back, mut since) = (0.0_f64, 0.0_f64, 0.0_f64);
    for step in 1..n {
        let i = (first_corner + step) % n;
        let t = turns[i];
        since += length(dir(i + n - 1));
        if corner[i] || joins_bend[i] {
            hard.push(i);
            (total, back, since) = (0.0, 0.0, 0.0);
            continue;
        }
        if total != 0.0 && t.signum() != total.signum() {
            back += t.abs();
        } else {
            back = 0.0;
        }
        // not where it would leave a piece too short to hold
        if back > INFLECTION_DEG && since >= SHORTEST_MM {
            hard.push(i);
            (total, back, since) = (t, 0.0, 0.0);
        } else {
            total += t;
        }
    }
    // then each bend in equal parts, none turning more than a quarter
    let mut cuts = Vec::new();
    for (k, &from) in hard.iter().enumerate() {
        cuts.push(from);
        let to = hard[(k + 1) % hard.len()];
        let count = if to > from { to - from } else { to + n - from };
        let inner: Vec<usize> = (1..count).map(|s| (from + s) % n).collect();
        let whole: f64 = inner.iter().map(|&i| turns[i].abs()).sum();
        let parts = (whole / MAX_TURN_DEG - 1e-6).ceil().max(1.0) as usize;
        let mut done = 0.0;
        let mut next = 1;
        for &i in &inner {
            done += turns[i].abs();
            if next < parts && done >= whole * next as f64 / parts as f64 - 1e-9 {
                cuts.push(i);
                next += 1;
            }
        }
    }
    let bounds = points.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]);
    let (mid_x, low) = ((bounds[0] + bounds[2]) / 2.0, bounds[3]);
    let mut out = Vec::new();
    for (k, &from) in cuts.iter().enumerate() {
        let to = cuts[(k + 1) % cuts.len()];
        let count = if to > from { to - from } else { to + n - from };
        let run: Vec<[f64; 2]> = (0..=count).map(|s| points[(from + s) % n]).collect();
        let net: f64 = run.windows(2).map(|w| length(sub(w[1], w[0]))).sum();
        if net < 1e-6 {
            continue;
        }
        let chord = sub(run[run.len() - 1], run[0]);
        let chord_len = length(chord).max(1e-9);
        let along = [chord[0] / chord_len, chord[1] / chord_len];
        // the saw angle at an end: half the corner there, or square where a
        // bent side is only cut into pieces
        let end_angle = |i: usize| if corner[i] { 90.0 - turns[i].abs() / 2.0 } else { 90.0 };
        let straight = count == 1;
        let blank = (!straight).then(|| {
            // the band of the piece: its outer face and the face `face_width` inward
            let (mut lo, mut hi, mut near, mut far) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
            for (s, p) in run.iter().enumerate() {
                let d = if s == 0 {
                    sub(run[1], run[0])
                } else if s + 1 == run.len() {
                    sub(run[s], run[s - 1])
                } else {
                    sub(run[s + 1], run[s - 1])
                };
                let l = length(d).max(1e-9);
                let normal = [-d[1] / l * inward, d[0] / l * inward];
                for q in [*p, [p[0] + normal[0] * face_width, p[1] + normal[1] * face_width]] {
                    let r = sub(q, run[0]);
                    let (u, v) = (r[0] * along[0] + r[1] * along[1], r[0] * along[1] - r[1] * along[0]);
                    (lo, hi, near, far) = (lo.min(u), hi.max(u), near.min(v), far.max(v));
                }
            }
            [hi - lo, far - near]
        });
        let mid = run[run.len() / 2];
        let centre = [(run[0][0] + run[run.len() - 1][0]) / 2.0, (run[0][1] + run[run.len() - 1][1]) / 2.0];
        let place = if straight && along[0].abs() > 0.94 && (centre[1] - low).abs() < 1.0 {
            Place::Sill
        } else if straight && along[1].abs() > 0.94 {
            if mid[0] < mid_x { Place::Left } else { Place::Right }
        } else {
            Place::Head
        };
        out.push(FreeFormPiece {
            place,
            net_length_mm: net,
            start_angle_deg: end_angle(from),
            end_angle_deg: end_angle(to),
            blank_mm: blank,
            run: (0..=count).map(|s| (from + s) % n).collect(),
            sharp_start: corner[from],
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rectangle_is_four_straight_members_with_mitres() {
        let p = pieces(&[[0.0, 0.0], [1000.0, 0.0], [1000.0, 1500.0], [0.0, 1500.0]], 67.0);
        assert_eq!(p.len(), 4);
        assert!(p.iter().all(|m| m.blank_mm.is_none() && (m.start_angle_deg - 45.0).abs() < 1e-9 && (m.end_angle_deg - 45.0).abs() < 1e-9));
        let places: Vec<_> = p.iter().map(|m| m.place).collect();
        assert_eq!(places.iter().filter(|p| **p == Place::Sill).count(), 1);
        assert_eq!(places.iter().filter(|p| **p == Place::Head).count(), 1);
        assert!(places.contains(&Place::Left) && places.contains(&Place::Right));
        let sill = p.iter().find(|m| m.place == Place::Sill).unwrap();
        assert!((sill.net_length_mm - 1000.0).abs() < 1e-9);
    }

    #[test]
    fn a_pentagon_gets_the_half_angle_of_each_corner() {
        // a house: two jambs, a sill and two rafters meeting at 90 degrees
        let p = pieces(&[[0.0, 1500.0], [1000.0, 1500.0], [1000.0, 500.0], [500.0, 0.0], [0.0, 500.0]], 67.0);
        assert_eq!(p.len(), 5);
        let heads: Vec<_> = p.iter().filter(|m| m.place == Place::Head).collect();
        assert_eq!(heads.len(), 2);
        for rafter in heads {
            assert!((rafter.net_length_mm - 500.0 * 2.0_f64.sqrt()).abs() < 1e-6);
            // 45 at the ridge (a corner of 90), 67.5 at the eaves (a corner of 45)
            let mut angles = [rafter.start_angle_deg, rafter.end_angle_deg];
            angles.sort_by(f64::total_cmp);
            assert!((angles[0] - 45.0).abs() < 1e-6 && (angles[1] - 67.5).abs() < 1e-6, "{angles:?}");
        }
    }

    #[test]
    fn a_bent_head_is_a_shaped_piece_out_of_a_board() {
        // jambs and sill, and a half circle of radius 500 over them in 48 steps
        let mut outline = vec![[0.0, 1500.0], [1000.0, 1500.0], [1000.0, 500.0]];
        for i in 1..48 {
            let a = std::f64::consts::PI * i as f64 / 48.0;
            outline.push([500.0 + 500.0 * a.cos(), 500.0 - 500.0 * a.sin()]);
        }
        outline.push([0.0, 500.0]);
        let p = pieces(&outline, 67.0);
        // the jambs run on into the arch without a corner: each is a straight
        // member of its own, and the arch is cut where it has turned a quarter
        let shaped: Vec<_> = p.iter().filter(|m| m.blank_mm.is_some()).collect();
        assert_eq!(shaped.len(), 2, "{p:?}");
        for jamb in p.iter().filter(|m| matches!(m.place, Place::Left | Place::Right)) {
            assert!(jamb.blank_mm.is_none() && (jamb.net_length_mm - 1000.0).abs() < 1e-6, "{jamb:?}");
        }
        assert_eq!(p.len(), 5);
        let developed: f64 = p.iter().filter(|m| m.place != Place::Sill).map(|m| m.net_length_mm).sum();
        assert!((developed - (2.0 * 1000.0 + std::f64::consts::PI * 500.0)).abs() < 2.0, "{developed}");
        for piece in shaped {
            let [l, w] = piece.blank_mm.unwrap();
            assert!(l > 100.0 && w >= 67.0 - 1e-6 && w < 1200.0, "{l} x {w}");
            assert!(l <= piece.net_length_mm + 2.0 * 67.0);
        }
        assert_eq!(p.iter().filter(|m| m.place == Place::Sill).count(), 1);
    }

    #[test]
    fn a_head_that_bends_both_ways_is_cut_where_it_turns_back() {
        // a wave over the jambs: up on the right, down on the left
        let mut outline = vec![[0.0, 1500.0], [1200.0, 1500.0]];
        for i in 0..=40 {
            let t = i as f64 / 40.0;
            outline.push([1200.0 * (1.0 - t), 300.0 - 150.0 * (std::f64::consts::TAU * t).sin()]);
        }
        let p = pieces(&outline, 67.0);
        let shaped: Vec<_> = p.iter().filter(|m| m.blank_mm.is_some()).collect();
        assert!(shaped.len() >= 2, "one piece per bend: {p:?}");
        // each piece bends one way only, so its board is far narrower than the whole wave
        assert!(shaped.iter().all(|m| m.blank_mm.unwrap()[1] < 300.0 + 67.0), "{shaped:?}");
        assert_eq!(p.iter().filter(|m| m.place == Place::Left).count(), 1);
        assert_eq!(p.iter().filter(|m| m.place == Place::Right).count(), 1);
    }

    #[test]
    fn the_cut_list_of_a_free_contour_follows_its_outline() {
        use crate::kozijn::{Kozijn, ShapeType};
        let mut k = Kozijn::new("Golf", "K20", 1200.0, 1500.0);
        let mut outline = vec![[0.0, 1500.0], [1200.0, 1500.0]];
        for i in 0..=40 {
            let t = i as f64 / 40.0;
            outline.push([1200.0 * (1.0 - t), 300.0 - 150.0 * (std::f64::consts::TAU * t).sin()]);
        }
        k.frame.shape.shape_type = ShapeType::Polygon;
        k.frame.shape.polygon_points = Some(outline);
        let prod = crate::production::compute_production_data(&k);
        let ids: Vec<_> = prod.cut_list.iter().map(|c| c.piece_id.as_str()).filter(|id| !id.contains("-G")).collect();
        assert!(ids.contains(&"K20-DO") && ids.contains(&"K20-SL") && ids.contains(&"K20-SR"), "{ids:?}");
        let shaped: Vec<_> = prod.cut_list.iter().filter(|c| c.piece_id.starts_with("K20-VS")).collect();
        assert!(shaped.len() >= 2, "{ids:?}");
        assert!(shaped.iter().all(|c| c.profile_name.contains("vormstuk uit plank") && c.gross_length_mm > 0.0));
        // a plain rectangle keeps the list it had
        let plain = Kozijn::new("Recht", "K21", 1200.0, 1500.0);
        let ids: Vec<_> = crate::production::compute_production_data(&plain).cut_list.iter().map(|c| c.piece_id.clone()).collect();
        assert!(ids.iter().all(|id| !id.contains("-VS")), "{ids:?}");
    }

    #[test]
    fn a_tight_bend_is_no_row_of_corners() {
        // a quarter circle of radius 100 in six steps turns 15 degrees at every point
        let mut outline = vec![[0.0, 1000.0], [800.0, 1000.0], [800.0, 100.0]];
        for i in 1..6 {
            let a = std::f64::consts::FRAC_PI_2 * i as f64 / 6.0;
            outline.push([700.0 + 100.0 * a.cos(), 100.0 - 100.0 * a.sin()]);
        }
        outline.extend([[700.0, 0.0], [0.0, 0.0]]);
        let p = pieces(&outline, 67.0);
        assert_eq!(p.iter().filter(|m| m.blank_mm.is_some()).count(), 1, "{p:?}");
        assert!(p.iter().all(|m| m.net_length_mm > 100.0), "no slivers: {p:?}");
    }

    #[test]
    fn what_is_no_polygon_gives_no_pieces() {
        assert!(pieces(&[], 67.0).is_empty());
        assert!(pieces(&[[0.0, 0.0], [1.0, 1.0]], 67.0).is_empty());
        assert!(pieces(&[[0.0, 0.0], [10.0, 0.0], [20.0, 0.0]], 67.0).is_empty());
    }
}
