//! The frame of a free contour (a polygon, a trapezium, a triangle, a sampled
//! zweepslag or kielboog head) as real pieces: where the outline is cut, how
//! the pieces are joined there, and the finished outline of each piece.
use super::{cut_angle, dot, face_axis, line, norm, sub, Contour, CurvedTimberMember, JointFace, Point, TimberProfileSide, TimberRole, EPS};
use crate::curved_contour::{inset_points, FrameCurve};
use crate::free_form_cuts::{pieces, FreeFormPiece, Place};
use crate::kozijn::Frame;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FreeJointKind {
    /// Pen-en-gat: the more level piece runs on, the other is tenoned into it.
    PenSlis,
    /// Verstek with a loose tongue in a slot in both pieces.
    LooseTongue,
    /// Vingerlas: the two pieces are glued end to end with fingers.
    FingerScarf,
}

/// A choice of the user for one corner, counted along the pieces of the frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FreeCornerChoice {
    pub corner: usize,
    pub kind: FreeJointKind,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FreeCorner {
    pub corner: usize,
    /// Where the outline is cut, on the outer face.
    pub point: Point,
    /// The matching point of the day.
    pub day_point: Point,
    /// How far the outline turns here; negative for an inward corner.
    pub turn_deg: f64,
    pub kind: FreeJointKind,
    /// The joint the corner gets when nothing is chosen.
    pub usual: FreeJointKind,
    /// Two straight pieces that meet squarely enough for a tenon.
    pub tenon_possible: bool,
}

/// Fingers of 15 mm, pitch 3.8 mm, tip 0.42 mm: each blank is this much longer
/// at such an end (half a finger).
pub const FINGER_LENGTH_MM: f64 = 15.0;
/// A corner this square between a level and an upright piece gets a tenon.
const SQUARE_DEG: f64 = 3.0;

struct Pieces {
    outer: Vec<Point>,
    inner: Vec<Point>,
    pieces: Vec<FreeFormPiece>,
    corners: Vec<FreeCorner>,
}

fn direction(points: &[Point], from: usize, to: usize) -> Point {
    let d = sub(points[to], points[from]);
    let l = norm(d).max(1e-9);
    [d[0] / l, d[1] / l]
}

fn split(frame: &Frame) -> Option<Pieces> {
    let FrameCurve::Polygon { points: outer } = FrameCurve::new(frame)? else { return None };
    split_ring(outer, frame.frame_width, &frame.shape.free_corners)
}

fn split_ring(outer: Vec<Point>, width: f64, choices: &[FreeCornerChoice]) -> Option<Pieces> {
    let inner = inset_points(&outer, width)?;
    let pieces = pieces(&outer, width);
    let n = pieces.len();
    let mut corners = Vec::with_capacity(n);
    if n < 2 {
        return None;
    }
    for corner in 0..n {
        // corner k lies between piece k-1 and piece k
        let (before, after) = (&pieces[(corner + n - 1) % n].run, &pieces[corner].run);
        let into = direction(&outer, before[before.len() - 2], before[before.len() - 1]);
        let out = direction(&outer, after[0], after[1]);
        let turn_deg = (into[0] * out[1] - into[1] * out[0]).atan2(dot(into, out)).to_degrees();
        let straight = before.len() == 2 && after.len() == 2;
        let tenon_possible = straight && (45.0..=135.0).contains(&turn_deg);
        let level = |d: Point| d[1].abs() < 0.03;
        let usual = if tenon_possible && (turn_deg - 90.0).abs() < SQUARE_DEG && (level(into) || level(out)) {
            FreeJointKind::PenSlis
        } else if pieces[corner].sharp_start {
            FreeJointKind::LooseTongue
        } else {
            FreeJointKind::FingerScarf
        };
        let chosen = choices.iter().find(|c| c.corner == corner).map(|c| c.kind);
        corners.push(FreeCorner {
            corner,
            point: outer[after[0]],
            day_point: inner[after[0]],
            turn_deg,
            kind: chosen.filter(|k| *k != FreeJointKind::PenSlis || tenon_possible).unwrap_or(usual),
            usual,
            tenon_possible,
        });
    }
    Some(Pieces { outer, inner, pieces, corners })
}

/// The corners of the frame, for a frame of timber. A system profile is
/// welded or pressed on the mitre.
pub(crate) fn corners(frame: &Frame) -> Vec<FreeCorner> {
    if frame.material.is_profile_system() {
        return Vec::new();
    }
    split(frame).map(|s| s.corners).unwrap_or_default()
}

#[derive(Clone, Copy)]
enum End {
    /// Both pieces stop on one face, from the outer corner to the day corner.
    Face,
    /// This piece stops against the inner face of the one that runs on.
    Shoulder(Point),
    /// This piece runs on to the outer corner; the other stands on its face.
    Through(Point),
}

fn meet(p: Point, d: Point, q: Point, e: Point) -> Option<Point> {
    let cross = d[0] * e[1] - d[1] * e[0];
    if cross.abs() < 1e-9 {
        return None;
    }
    let w = sub(q, p);
    let t = (w[0] * e[1] - w[1] * e[0]) / cross;
    Some([p[0] + d[0] * t, p[1] + d[1] * t])
}

pub(crate) fn members(frame: &Frame) -> Vec<CurvedTimberMember> {
    split(frame).map(|ring| stock(ring, frame.frame_width, !frame.material.is_profile_system())).unwrap_or_default()
}

/// The pieces of any closed ring of timber of one width, such as a leaf.
pub(crate) fn ring_members(outline: &[Point], width: f64, timber: bool) -> Vec<CurvedTimberMember> {
    split_ring(crate::curved_contour::clockwise(outline), width, &[]).map(|ring| stock(ring, width, timber)).unwrap_or_default()
}

fn stock(ring: Pieces, frame_width: f64, timber: bool) -> Vec<CurvedTimberMember> {
    let Pieces { outer, inner, pieces, corners } = ring;
    let n = pieces.len();
    // how the end of piece `own` at this corner is shaped, next to piece `other`
    let end = |corner: usize, own: usize, other: usize| -> End {
        if !timber || corners[corner].kind != FreeJointKind::PenSlis {
            return End::Face;
        }
        let dir = |i: usize| direction(&outer, pieces[i].run[0], pieces[i].run[1]);
        let (a, b) = (dir(own), dir(other));
        // the more level one runs on; equal slopes: the one before the corner
        let through = if (a[1].abs() - b[1].abs()).abs() > 1e-6 { a[1].abs() < b[1].abs() } else { (own + 1) % n == corner };
        let (stops, runs) = if through { (b, a) } else { (a, b) };
        let at = pieces[corner].run[0];
        match meet(outer[at], stops, inner[at], runs) {
            Some(s) if through => End::Through(s),
            Some(s) => End::Shoulder(s),
            None => End::Face,
        }
    };
    let mut out: Vec<CurvedTimberMember> = Vec::with_capacity(n);
    for (i, piece) in pieces.iter().enumerate() {
        let next = (i + 1) % n;
        let ends = [end(i, i, (i + n - 1) % n), end(next, i, next)];
        let mut face: Vec<Point> = piece.run.iter().map(|&p| outer[p]).collect();
        let back: Vec<Point> = piece.run.iter().map(|&p| inner[p]).collect();
        let last = face.len() - 1;
        let tangents = [sub(face[1], face[0]), sub(face[last], face[last - 1])];
        for (at, shape) in [(0, ends[0]), (last, ends[1])] {
            if let End::Shoulder(s) = shape {
                face[at] = s;
            }
        }
        let mut loop_points = face.clone();
        if let End::Through(s) = ends[1] {
            loop_points.push(s);
        }
        loop_points.extend(back.iter().rev());
        if let End::Through(s) = ends[0] {
            loop_points.push(s);
        }
        let cut = |at: usize, shape: End| -> (JointFace, f64) {
            let tangent = tangents[usize::from(at != 0)];
            match shape {
                End::Through(s) => ([s, back[at]], cut_angle(tangent, sub(s, face[at]))),
                _ => ([face[at], back[at]], cut_angle(tangent, sub(back[at], face[at]))),
            }
        };
        let mut cuts = [cut(0, ends[0]), cut(last, ends[1])];
        let segments: Vec<_> = loop_points.iter().zip(loop_points.iter().cycle().skip(1))
            .filter(|(a, b)| norm(sub(**a, **b)) > EPS)
            .map(|(a, b)| line(*a, *b))
            .collect();
        let chord = direction(&[face[0], face[last]], 0, 1);
        let reach = |axis: Point| {
            let along = loop_points.iter().map(|p| dot(sub(*p, face[0]), axis));
            along.clone().fold(f64::MIN, f64::max) - along.fold(f64::MAX, f64::min)
        };
        let shaped = piece.run.len() > 2;
        let blank = [reach(chord), reach([-chord[1], chord[0]])];
        let mid = &piece.run[piece.run.len() / 2];
        let (role, profile_side) = match piece.place {
            Place::Sill => (TimberRole::Bottom, TimberProfileSide::Bottom),
            Place::Left => (TimberRole::Left, TimberProfileSide::Left),
            Place::Right => (TimberRole::Right, TimberProfileSide::Right),
            // the lower half of a closed bend hangs under the light
            Place::Head if shaped && outer[*mid][1] > inner[*mid][1] + frame_width * 0.5 => (TimberRole::Bottom, TimberProfileSide::Bottom),
            Place::Head => (TimberRole::Top, TimberProfileSide::Top),
        };
        let mut at = [Some(i), Some(next)];
        let mut edge = [face[0], face[last]];
        // read from left to right and from top to bottom, as all other stock
        if matches!(role, TimberRole::Left | TimberRole::Bottom) {
            cuts.reverse();
            at.reverse();
            edge.reverse();
        }
        out.push(CurvedTimberMember {
            role,
            profile_side,
            index: out.iter().filter(|m| m.role == role).count(),
            start_cut: cuts[0].0,
            end_cut: cuts[1].0,
            start_corner: at[0],
            end_corner: at[1],
            outer_edge: line(edge[0], edge[1]),
            outline: Contour { segments },
            masonry_notches: Vec::new(),
            net_length_mm: if shaped { face.windows(2).map(|w| norm(sub(w[1], w[0]))).sum() } else { blank[0] },
            start_angle_deg: cuts[0].1,
            end_angle_deg: cuts[1].1,
            start_tenon: false,
            end_tenon: false,
            arc: None,
            blank_mm: shaped.then_some(blank),
        });
    }
    debug_assert!(out.iter().all(|m| norm(face_axis(m.start_cut)) > 0.0));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curved_timber::ArchJointKind;
    use crate::geometry::compute_2d_geometry;
    use crate::kozijn::{Kozijn, ShapeType};

    /// A house front 1200 wide and 1800 high, its eaves 600 under the ridge.
    pub(crate) fn gable() -> Kozijn {
        let mut k = Kozijn::new("Puntgevel", "K1", 1200.0, 1800.0);
        k.frame.shape.shape_type = ShapeType::Polygon;
        k.frame.shape.polygon_points = Some(vec![[0.0, 1800.0], [1200.0, 1800.0], [1200.0, 600.0], [600.0, 0.0], [0.0, 600.0]]);
        k
    }
    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-6, "{a} vs {b}");
    }

    #[test]
    fn the_pieces_fill_the_frame_exactly_whatever_the_joint() {
        for kind in [None, Some(FreeJointKind::LooseTongue), Some(FreeJointKind::FingerScarf), Some(FreeJointKind::PenSlis)] {
            let mut k = gable();
            if let Some(kind) = kind {
                k.frame.shape.free_corners = (0..5).map(|corner| FreeCornerChoice { corner, kind }).collect();
            }
            let g = compute_2d_geometry(&k);
            let ring = g.curved_frame.as_ref().unwrap();
            assert_eq!(g.curved_timber.len(), 5);
            near(g.curved_timber.iter().map(|p| p.outline.area()).sum(), ring.outer.area() - ring.day.area());
        }
    }

    #[test]
    fn each_corner_gets_the_joint_that_suits_it() {
        let g = compute_2d_geometry(&gable());
        let of = |x: f64, y: f64| g.free_corners.iter().find(|c| (c.point[0] - x).abs() < 1e-6 && (c.point[1] - y).abs() < 1e-6).unwrap();
        // the jambs stand square on the sill; eaves and ridge are oblique
        assert!([of(0.0, 1800.0), of(1200.0, 1800.0)].iter().all(|c| c.kind == FreeJointKind::PenSlis));
        assert!([of(0.0, 600.0), of(1200.0, 600.0), of(600.0, 0.0)].iter().all(|c| c.kind == FreeJointKind::LooseTongue));
        assert_eq!(g.arch_joints.len(), 5);
        for joint in &g.arch_joints {
            assert!(joint.issue.is_none(), "{joint:?}");
            let t = joint.tenon.as_ref().unwrap();
            assert!(!t.z_from_inside_mm.is_empty());
        }
        // the jambs stop on the sill, the sill runs the full width
        let sill = g.curved_timber.iter().find(|p| p.role == TimberRole::Bottom).unwrap();
        near(sill.net_length_mm, 1200.0);
        near(sill.start_angle_deg, 90.0);
        let jamb = g.curved_timber.iter().find(|p| p.role == TimberRole::Left).unwrap();
        near(jamb.net_length_mm, 1200.0 - k_width());
        near(jamb.end_angle_deg, 90.0);
        near(jamb.start_angle_deg, 67.5);
        let pens = g.arch_joints.iter().filter(|j| j.kind == ArchJointKind::FreeTenon).count();
        assert_eq!(pens, 2);
    }
    fn k_width() -> f64 {
        gable().frame.frame_width
    }

    #[test]
    fn a_mullion_and_the_panes_end_on_the_rafters() {
        let mut k = gable();
        let middle = (1200.0 - 3.0 * k_width()) / 2.0;
        k.set_grid_sizes_fitted(&[], &[]);
        k.add_column(middle);
        k.add_row(700.0);
        let g = compute_2d_geometry(&k);
        let fw = k_width();
        // the day point of the ridge lies fw·√2 under the outer point
        let mullion = g.curved_divider_timber.iter().filter(|p| p.vertical).map(|p| p.outline.bounds().y).fold(f64::MAX, f64::min);
        near(mullion, fw * 2.0_f64.sqrt());
        let upper = g.curved_divider_timber.iter().find(|p| p.vertical && p.piece_index == 0).unwrap();
        assert!(upper.start.tenon.is_some(), "{:?}", upper.start.tenon_issue);
        // the panes under the rafters are no rectangles
        let glass = g.cell_rects[0].fit.as_ref().unwrap().contours.as_ref().unwrap();
        assert!(glass.glass.area() < 0.9 * glass.glass.bounds().width * glass.glass.bounds().height);
        let lower = g.cell_rects[2].fit.as_ref().unwrap().contours.as_ref().unwrap();
        near(lower.glass.area(), lower.glass.bounds().width * lower.glass.bounds().height);
    }

    #[test]
    fn a_bent_head_is_scarfed_where_it_runs_on_and_shaped_out_of_a_board() {
        let mut k = Kozijn::new("Boog", "K2", 1000.0, 1500.0);
        let mut outline = vec![[0.0, 1500.0], [1000.0, 1500.0], [1000.0, 500.0]];
        for i in 1..48 {
            let a = std::f64::consts::PI * i as f64 / 48.0;
            outline.push([500.0 + 500.0 * a.cos(), 500.0 - 500.0 * a.sin()]);
        }
        outline.push([0.0, 500.0]);
        k.frame.shape.shape_type = ShapeType::Polygon;
        k.frame.shape.polygon_points = Some(outline);
        let g = compute_2d_geometry(&k);
        assert_eq!(g.curved_timber.iter().filter(|p| p.blank_mm.is_some()).count(), 2);
        assert_eq!(g.free_corners.iter().filter(|c| c.kind == FreeJointKind::FingerScarf).count(), 3);
        assert_eq!(g.free_corners.iter().filter(|c| c.kind == FreeJointKind::PenSlis).count(), 2);
        let ring = g.curved_frame.as_ref().unwrap();
        near(g.curved_timber.iter().map(|p| p.outline.area()).sum(), ring.outer.area() - ring.day.area());
    }

    #[test]
    fn a_trapezium_is_cut_along_its_own_sides() {
        let mut k = Kozijn::new("Schuin", "K3", 1400.0, 1200.0);
        k.frame.shape.shape_type = ShapeType::Trapezoid;
        k.frame.shape.left_angle = Some(75.0);
        let g = compute_2d_geometry(&k);
        assert_eq!(g.curved_timber.len(), 4);
        let left = g.curved_timber.iter().find(|p| p.role == TimberRole::Left).unwrap();
        // the leaning jamb is longer than the frame is high
        assert!(left.net_length_mm > 1200.0 && left.net_length_mm < 1300.0, "{}", left.net_length_mm);
        assert_eq!(g.free_corners.iter().filter(|c| c.kind == FreeJointKind::PenSlis).count(), 2);
    }

    #[test]
    fn a_system_profile_is_mitred_without_timber_joints() {
        let mut k = gable();
        k.frame.material = crate::kozijn::Material::Pvc;
        let g = compute_2d_geometry(&k);
        assert!(g.free_corners.is_empty() && g.arch_joints.is_empty());
        let sill = g.curved_timber.iter().find(|p| p.role == TimberRole::Bottom).unwrap();
        near(sill.start_angle_deg, 45.0);
    }
}
