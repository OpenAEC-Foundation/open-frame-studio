//! Vorktracering (#17): the first transom of an arched frame becomes a row of
//! small round arches, one over each column. Each mullion runs through to
//! the head; the arches spring from the jambs and the mullions at the level
//! of the transom. Under an arch lies a round-headed light, above it a
//! spandrel (zwik) between the arch, the head and the mullions.
//!
//! Every outline here is given by one number: how far it lies outward of the
//! day line, into the timber. The day line itself is 0, the rebate lies the
//! rebate height outward, the glass a little less.

use crate::curved_contour::{Contour, FitContours, FrameCurve, Segment};
use crate::geometry::Rect2D;
use crate::glazing_fit::GlazingFit;
use crate::kozijn::{Kozijn, ShapeType};
use std::f64::consts::TAU;

type Point = [f64; 2];

/// The least a light, an arch or the wood over an arch measures, in mm.
const MIN_MM: f64 = 40.0;

#[derive(Debug, Clone)]
pub(crate) struct SubArches {
    /// The level the arches spring from: the under face of the transom.
    pub spring: f64,
    /// The face width of the arches.
    pub width: f64,
    /// The day of each column: its left and right side.
    cols: Vec<(f64, f64)>,
    /// The face width of the frame, to find the day line of the head.
    fw: f64,
}

fn arc(center: Point, radius: f64, from: Point, to: Point) -> Segment {
    let angle = |p: Point| (p[1] - center[1]).atan2(p[0] - center[0]);
    // over the top: left to right turns one way, right to left the other
    let sweep = if from[0] < to[0] {
        (angle(to) - angle(from)).rem_euclid(TAU)
    } else {
        -(angle(from) - angle(to)).rem_euclid(TAU)
    };
    Segment::Arc { from, to, center, radius, start_angle: angle(from), sweep_angle: sweep }
}

fn line(from: Point, to: Point) -> Segment {
    Segment::Line { from, to }
}

impl SubArches {
    /// The arches of `kozijn`, where it asks for them and they can be made:
    /// an arched timber frame with upright jambs and a transom, each column
    /// wide enough for an arch, and wood left between each arch and the head.
    pub(crate) fn new(kozijn: &Kozijn, curve: &FrameCurve, v_dividers: &[Rect2D], h_dividers: &[Rect2D]) -> Option<Self> {
        if !kozijn.grid.sub_arches
            || kozijn.grid.inner_arch_offset.is_some()
            || kozijn.frame.shape.shape_type != ShapeType::Arched
            || kozijn.layout.is_some()
            || kozijn.frame.material.is_profile_system()
        {
            return None;
        }
        let FrameCurve::Arch { center, radius, width: outer_width, bottom, slopes, .. } = curve else { return None };
        if slopes.iter().any(|s| s.abs() > 1e-9) {
            return None;
        }
        let fw = kozijn.frame.frame_width;
        let transom = h_dividers.first()?;
        let (spring, width) = (transom.y + transom.height, transom.height);
        let mut cols = Vec::with_capacity(v_dividers.len() + 1);
        let mut x = fw;
        for v in v_dividers {
            cols.push((x, v.x));
            x = v.x + v.width;
        }
        cols.push((x, outer_width - fw));
        let arches = Self { spring, width, cols, fw };
        // the light under an arch ends on the next transom or on the sill
        let floor = h_dividers.get(1).map_or(bottom - fw, |next| next.y);
        if floor < spring + MIN_MM || !(width > 0.0) {
            return None;
        }
        let day_radius = radius - fw;
        let head = |x: f64| {
            let dx = x - center[0];
            (day_radius >= dx.abs() - 1e-6).then(|| center[1] - (day_radius * day_radius - dx * dx).max(0.0).sqrt())
        };
        for col in 0..arches.cols.len() {
            let (x0, x1) = arches.cols[col];
            let r = (x1 - x0) / 2.0;
            if r < MIN_MM {
                return None;
            }
            let shoulder = arches.shoulder(col, 0.0)?;
            let crown = spring - r - width;
            // wood between the arch and the head: at its crown and at both sides
            let clear = |x: f64, y: f64| head(x).is_some_and(|h| h <= y - MIN_MM);
            if !(clear(x0, shoulder) && clear(x1, shoulder) && clear((x0 + x1) / 2.0, crown)) {
                return None;
            }
        }
        Some(arches)
    }

    pub(crate) fn columns(&self) -> usize {
        self.cols.len()
    }

    fn centre(&self, col: usize) -> Point {
        let (x0, x1) = self.cols[col];
        [(x0 + x1) / 2.0, self.spring]
    }

    fn radius(&self, col: usize) -> f64 {
        let (x0, x1) = self.cols[col];
        (x1 - x0) / 2.0
    }

    /// The level where the outer face of the arch of `col`, `out` outward of
    /// the spandrel's day line, meets the sides of the column moved as far.
    fn shoulder(&self, col: usize, out: f64) -> Option<f64> {
        let (outer, half) = (self.radius(col) + self.width - out, self.radius(col) + out);
        (outer > half + 1e-6).then(|| self.spring - (outer * outer - half * half).sqrt())
    }

    /// The arch over `col` as a piece of timber: its outline, the faces it
    /// meets the jamb or mullion with on its left and right (each running
    /// down), and its dimensions as bent stock.
    pub(crate) fn piece(&self, col: usize) -> Option<(Contour, Segment, Segment, super::TimberArc)> {
        let (x0, x1) = self.cols[col];
        let (c, r) = (self.centre(col), self.radius(col));
        let top = self.shoulder(col, 0.0)?;
        let outer = r + self.width;
        let outline = Contour {
            segments: vec![
                arc(c, outer, [x0, top], [x1, top]),
                line([x1, top], [x1, self.spring]),
                arc(c, r, [x1, self.spring], [x0, self.spring]),
                line([x0, self.spring], [x0, top]),
            ],
        };
        let sweep = 2.0 * (r / outer).asin();
        let mid = r + self.width / 2.0;
        let stock = super::TimberArc {
            outer_radius_mm: outer,
            outer_length_mm: outer * sweep,
            centerline_radius_mm: mid,
            centerline_length_mm: mid * sweep,
            sweep_deg: sweep.to_degrees(),
        };
        Some((outline, line([x0, top], [x0, self.spring]), line([x1, top], [x1, self.spring]), stock))
    }

    /// The box all the arches lie in.
    pub(crate) fn bounds(&self) -> Rect2D {
        let top = (0..self.cols.len()).map(|c| self.spring - self.radius(c) - self.width).fold(f64::MAX, f64::min);
        let (left, right) = (self.cols[0].0, self.cols[self.cols.len() - 1].1);
        Rect2D { x: left, y: top, width: right - left, height: self.spring - top }
    }

    /// The round-headed light under the arch of `col`, down to `floor`, `out`
    /// outward of its day line.
    pub(crate) fn light(&self, col: usize, floor: f64, out: f64) -> Contour {
        let c = self.centre(col);
        let half = self.radius(col) + out;
        if half < 1.0 || floor + out <= self.spring {
            return Contour::default();
        }
        let (l, r, b) = (c[0] - half, c[0] + half, floor + out);
        Contour {
            segments: vec![
                arc(c, half, [l, self.spring], [r, self.spring]),
                line([r, self.spring], [r, b]),
                line([r, b], [l, b]),
                line([l, b], [l, self.spring]),
            ],
        }
    }

    /// The box of the light under the arch of `col`.
    pub(crate) fn light_rect(&self, col: usize, floor: f64) -> Rect2D {
        let (x0, x1) = self.cols[col];
        let top = self.spring - self.radius(col);
        Rect2D { x: x0, y: top, width: x1 - x0, height: floor - top }
    }

    /// The spandrel over the arch of `col`: under the head, between the
    /// sides of the column, down to the outer face of the arch; `out`
    /// outward of its day line.
    pub(crate) fn spandrel(&self, col: usize, curve: &FrameCurve, out: f64) -> Contour {
        let Some(level) = self.shoulder(col, out) else { return Contour::default() };
        let (x0, x1) = self.cols[col];
        let far = 1e6;
        let window = curve.window(self.fw - out, &Rect2D { x: x0 - out, y: -far, width: x1 - x0 + 2.0 * out, height: far + level });
        // its straight under side becomes the arch
        let under = |s: &Segment| matches!(s, Segment::Line { from, to } if (from[1] - level).abs() < 1e-6 && (to[1] - level).abs() < 1e-6);
        if window.segments.iter().filter(|s| under(s)).count() != 1 {
            return Contour::default();
        }
        let outer = self.radius(col) + self.width - out;
        let c = self.centre(col);
        Contour {
            segments: window.segments.iter().map(|s| if under(s) { arc(c, outer, s.from(), s.to()) } else { s.clone() }).collect(),
        }
    }

    /// The box of the spandrel over the arch of `col`.
    pub(crate) fn spandrel_rect(&self, col: usize, curve: &FrameCurve) -> Rect2D {
        self.spandrel(col, curve, 0.0).bounds()
    }

    /// Fits the glass of a light whose outline `shape` gives for each
    /// distance outward of the day line. A light that opens has no place
    /// here; `false` leaves the light without glass.
    fn fit(fit: &mut GlazingFit, shape: impl Fn(f64) -> Contour) -> bool {
        fit_outline(fit, shape)
    }
}

/// Fits the glass of a light whose outline `shape` gives for each distance
/// outward of the day line. A light that opens has no place in such a
/// light; `false` leaves it without glass.
pub(crate) fn fit_outline(fit: &mut GlazingFit, shape: impl Fn(f64) -> Contour) -> bool {
    {
        if fit.sash_outer.is_some() {
            return false;
        }
        let rebate_height = fit.day.y - fit.rebate.y;
        let edge_clearance = fit.glass.y - fit.rebate.y;
        let (day, rebate, glass) = (shape(0.0), shape(rebate_height), shape(rebate_height - edge_clearance));
        let bead_inner = shape(rebate_height - fit.bead_height);
        if [&day, &rebate, &glass, &bead_inner].iter().any(|c| c.segments.is_empty()) {
            return false;
        }
        fit.day = day.bounds();
        fit.glass = glass.bounds();
        fit.rebate = rebate.bounds();
        fit.contours = Some(FitContours {
            day,
            glass,
            rebate,
            bead_inner,
            sash_outer: None,
            sash_seat: None,
            sash_clearance: None,
            sash_seat_depth: None,
            sash_opens_outward: None,
            sash_leaf: None,
            sash_timber: Vec::new(),
            rebate_height,
            edge_clearance,
            sash_width: 0.0,
            sash_overlap: 0.0,
        });
        true
    }
}

impl SubArches {
    pub(crate) fn light_fit(&self, col: usize, floor: f64, fit: &mut GlazingFit) -> bool {
        Self::fit(fit, |out| self.light(col, floor, out))
    }

    pub(crate) fn spandrel_fit(&self, col: usize, curve: &FrameCurve, fit: &mut GlazingFit) -> bool {
        Self::fit(fit, |out| self.spandrel(col, curve, out))
    }
}

#[cfg(test)]
mod tests {
    use crate::curved_timber::{TenonReceiver, TimberRole};
    use crate::geometry::compute_2d_geometry;
    use crate::kozijn::{Kozijn, ShapeType};
    use crate::production::compute_production_data;

    /// A half-round frame of 1200 x 2000 with two columns and a transom well
    /// under the spring line of the head.
    fn frame() -> Kozijn {
        let mut k = Kozijn::new("Vork", "K30", 1200.0, 2000.0);
        k.frame.shape.shape_type = ShapeType::Arched;
        k.frame.shape.arch_height = Some(600.0);
        k.add_divider_in_elevation(true, 1000.0);
        k.add_column(500.0);
        k
    }

    #[test]
    fn each_column_gets_a_round_arch_a_light_under_it_and_a_spandrel_over_it() {
        let mut k = frame();
        let before = compute_2d_geometry(&k);
        let (transom, mullion) = (before.h_dividers[0].clone(), before.v_dividers[0].clone());
        k.set_sub_arches(true).unwrap();
        let g = compute_2d_geometry(&k);
        let info = g.inner_arch.as_ref().expect("the arches");
        assert!(info.sub_arches && !info.legs);
        let fw = k.frame.frame_width;
        let spring = transom.y + transom.height;
        // four lights: a spandrel and a round-headed light per column, all glazed
        assert_eq!(g.cell_rects.len(), 4);
        assert!(g.cell_rects.iter().all(|c| c.fit.is_some() && c.missing_glass_panes == 0));
        let cols = [(fw, mullion.x), (mullion.x + mullion.width, 1200.0 - fw)];
        for (col, (x0, x1)) in cols.into_iter().enumerate() {
            let r = (x1 - x0) / 2.0;
            let light = g.cell_rects[2 + col].fit.as_ref().unwrap().contours.as_ref().unwrap();
            let b = light.day.bounds();
            assert!((b.x - x0).abs() < 1e-6 && (b.width - 2.0 * r).abs() < 1e-6, "{b:?}");
            assert!((b.y - (spring - r)).abs() < 1e-6, "its crown a radius over the spring line: {b:?}");
            assert!((b.y + b.height - (2000.0 - fw)).abs() < 1e-6);
            // a half circle and three straight sides; the glass lies inside the rebate
            let arcs: Vec<f64> = light.day.segments.iter().filter_map(|s| match s {
                crate::curved_contour::Segment::Arc { radius, sweep_angle, .. } => Some(radius * sweep_angle.abs()),
                _ => None,
            }).collect();
            assert_eq!(arcs.len(), 1);
            assert!((arcs[0] - std::f64::consts::PI * r).abs() < 1e-6);
            assert!(light.glass.area() < light.rebate.area() && light.day.area() < light.glass.area());
            // the spandrel: from the head down to the arch, as wide as the column
            let spandrel = g.cell_rects[col].fit.as_ref().unwrap().contours.as_ref().unwrap();
            let sb = spandrel.day.bounds();
            assert!((sb.x - x0).abs() < 1e-6 && (sb.width - 2.0 * r).abs() < 1e-6, "{sb:?}");
            assert!(sb.y + sb.height < spring - 1.0 && sb.y >= fw - 1e-6);
            // light, arch and spandrel fill the column from the head to the sill
            let arch = g.curved_divider_timber.iter().find(|p| !p.vertical && p.source_index == 0 && p.piece_index == col).expect("the arch");
            let whole = crate::curved_contour::FrameCurve::new(&k.frame).unwrap().window(fw, &crate::geometry::Rect2D { x: x0, y: 0.0, width: x1 - x0, height: 2000.0 }).area();
            assert!((light.day.area() + arch.outline.area() + spandrel.day.area() - whole).abs() < 1.0, "{} + {} + {} against {whole}", light.day.area(), arch.outline.area(), spandrel.day.area());
            // bent stock, tenoned into the jamb and the mullion
            let stock = arch.arc.as_ref().expect("bent stock");
            assert!((stock.outer_radius_mm - (r + transom.height)).abs() < 1e-6);
            for end in [&arch.start, &arch.end] {
                assert!(end.tenon.is_some(), "{:?}", end.tenon_issue);
            }
        }
        let left = g.curved_divider_timber.iter().find(|p| !p.vertical && p.piece_index == 0).unwrap();
        assert!(matches!(left.start.tenon.as_ref().unwrap().receiver, TenonReceiver::Frame { role: TimberRole::Left, .. }));
        assert!(matches!(left.end.tenon.as_ref().unwrap().receiver, TenonReceiver::Divider { vertical: true, .. }));
        // the mullion runs through from the head to the sill, in one piece
        let posts: Vec<_> = g.curved_divider_timber.iter().filter(|p| p.vertical).collect();
        assert_eq!(posts.len(), 1);
        assert!((posts[0].outline.bounds().y + posts[0].outline.bounds().height - (2000.0 - fw)).abs() < 1e-6);
        assert!(posts[0].outline.bounds().y < 200.0);
        // on the lists
        let prod = compute_production_data(&k);
        let ids: Vec<_> = prod.cut_list.iter().filter(|c| c.piece_id.starts_with("K30-T")).map(|c| c.piece_id.as_str()).collect();
        assert_eq!(ids, ["K30-TS1", "K30-TD1.1", "K30-TD1.2"]);
        assert_eq!(prod.glass_list.len(), 4);
        assert!(prod.divider_joints.iter().all(|j| j.tenon.is_some()), "{:?}", prod.divider_joints.iter().map(|j| (&j.piece_id, &j.issue)).collect::<Vec<_>>());
    }

    #[test]
    fn arches_that_do_not_fit_are_refused_and_the_kozijn_stays_as_it_was() {
        // the transom so high that the arches would run into the head
        let mut high = Kozijn::new("Vork", "K31", 1200.0, 2000.0);
        high.frame.shape.shape_type = ShapeType::Arched;
        high.frame.shape.arch_height = Some(600.0);
        high.add_divider_in_elevation(true, 650.0);
        high.add_column(500.0);
        assert!(high.set_sub_arches(true).unwrap_err().contains("passen niet"));
        assert!(!high.grid.sub_arches);
        // no transom, no arch
        let mut plain = Kozijn::new("Recht", "K32", 1200.0, 2000.0);
        assert!(plain.set_sub_arches(true).is_err());
        plain.frame.shape.shape_type = ShapeType::Arched;
        plain.frame.shape.arch_height = Some(600.0);
        assert!(plain.set_sub_arches(true).unwrap_err().contains("tussendorpel"));
        // it takes the place of a binnenboog, and a binnenboog takes its place
        let mut k = frame();
        k.set_sub_arches(true).unwrap();
        let json = serde_json::to_value(&k).unwrap();
        assert_eq!(json["grid"]["subArches"], true);
        let again: Kozijn = serde_json::from_value(json).unwrap();
        assert!(compute_2d_geometry(&again).inner_arch.is_some_and(|a| a.sub_arches));
        assert!(serde_json::to_value(frame()).unwrap()["grid"].get("subArches").is_none());
        k.set_sub_arches(false).unwrap();
        assert!(compute_2d_geometry(&k).inner_arch.is_none());
    }

    #[test]
    fn the_arches_go_to_the_exports() {
        let mut k = frame();
        let plain = k.clone();
        k.set_sub_arches(true).unwrap();
        let parts = crate::export::outline::parts(&k).unwrap();
        assert_eq!(parts.iter().filter(|p| p.role == "Divider").count(), 3, "the mullion and two arches");
        assert_eq!(parts.iter().filter(|p| p.role == "Glazing").count(), 4);
        let dir = std::env::temp_dir().join(format!("ofs-vork-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let with = crate::export::ifc::generate_ifc(&k, dir.join("a.ifc").to_str().unwrap());
        let without = crate::export::ifc::generate_ifc(&plain, dir.join("b.ifc").to_str().unwrap());
        assert_eq!(with.is_ok(), without.is_ok(), "{with:?} against {without:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
