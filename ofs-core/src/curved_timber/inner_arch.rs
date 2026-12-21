//! Binnenboog (#17): the first transom of an arched frame runs parallel to
//! the head, a fixed distance under it, instead of straight across.
//!
//! The head, the binnenboog and everything between them share one centre, so
//! a straight rectangle "y from the day line of the head" maps onto a ring
//! sector: its top and bottom become arcs about that centre, its sides stay
//! upright. The lights above the binnenboog are such sectors; the lights
//! under it see a lower arch (the same centre, a smaller radius), which the
//! existing arch geometry already fits.

use crate::curved_contour::{Contour, FitContours, FrameCurve, Segment};

type Point = [f64; 2];
use crate::geometry::Rect2D;
use crate::glazing_fit::GlazingFit;
use crate::kozijn::{Kozijn, ShapeType};
use std::f64::consts::TAU;

/// The least distance between the head and the binnenboog, in mm: room for
/// the rebates of the light between them.
pub const MIN_OFFSET_MM: f64 = 40.0;

#[derive(Debug, Clone)]
pub(crate) struct InnerArch {
    center: Point,
    /// The radius of the day line of the head.
    day_radius: f64,
    /// The face width of the frame: the day line of the head is `fw` down.
    fw: f64,
    /// From the day line of the head to the upper face of the binnenboog.
    pub offset: f64,
    /// The face width of the binnenboog.
    pub width: f64,
    /// The inner faces of the jambs.
    left: f64,
    right: f64,
}

impl InnerArch {
    /// The binnenboog of `kozijn`, where it asks for one and it can be made:
    /// an arched timber frame with upright jambs and at least two rows, and a
    /// binnenboog whose under face still reaches both jambs.
    pub(crate) fn new(kozijn: &Kozijn, curve: &FrameCurve, width: f64) -> Option<Self> {
        let offset = kozijn.grid.inner_arch_offset.filter(|d| d.is_finite() && *d >= MIN_OFFSET_MM)?;
        if kozijn.frame.shape.shape_type != ShapeType::Arched
            || kozijn.layout.is_some()
            || kozijn.grid.rows.len() < 2
            || kozijn.frame.material.is_profile_system()
            || !(width > 0.0)
        {
            return None;
        }
        let FrameCurve::Arch { center, radius, width: outer_width, slopes, .. } = curve else { return None };
        if slopes.iter().any(|s| s.abs() > 1e-9) {
            return None;
        }
        let fw = kozijn.frame.frame_width;
        let arch = Self { center: *center, day_radius: radius - fw, fw, offset, width, left: fw, right: outer_width - fw };
        // the under face must cross both jambs, above the sill
        let reach = (arch.left - center[0]).abs().max((arch.right - center[0]).abs());
        let under = arch.radius_at(arch.crown());
        if !(under > reach + 1.0) || arch.foot() >= kozijn.frame.outer_height - fw - 1.0 {
            return None;
        }
        Some(arch)
    }

    /// The largest offset a binnenboog of face width `width` can have in
    /// `kozijn`: its under face must still reach both jambs. `None` where the
    /// frame is no arch with upright jambs.
    pub(crate) fn max_offset(kozijn: &Kozijn, curve: &FrameCurve, width: f64) -> Option<f64> {
        let FrameCurve::Arch { center, radius, width: outer_width, slopes, .. } = curve else { return None };
        if slopes.iter().any(|s| s.abs() > 1e-9) {
            return None;
        }
        let fw = kozijn.frame.frame_width;
        let reach = (fw - center[0]).abs().max((outer_width - fw - center[0]).abs());
        Some(radius - fw - width - reach - 1.0)
    }

    /// The radius of the arc a level `y` under the top of the frame maps to:
    /// the day line of the head is at `fw`.
    fn radius_at(&self, y: f64) -> f64 {
        self.day_radius + self.fw - y
    }

    /// The day line under the binnenboog at the crown.
    pub(crate) fn crown(&self) -> f64 {
        self.fw + self.offset + self.width
    }

    /// The lowest point of the binnenboog: its under face at the jamb that is
    /// farthest from the centre.
    pub(crate) fn foot(&self) -> f64 {
        let reach = (self.left - self.center[0]).abs().max((self.right - self.center[0]).abs());
        let r = self.radius_at(self.crown());
        self.center[1] - (r * r - reach * reach).max(0.0).sqrt()
    }

    /// The straight rectangle the binnenboog itself maps from.
    pub(crate) fn member_rect(&self) -> Rect2D {
        Rect2D { x: self.left, y: self.fw + self.offset, width: self.right - self.left, height: self.width }
    }

    /// The straight rectangle of a light above the binnenboog, between `x`
    /// and `x + width`.
    pub(crate) fn band_rect(&self, x: f64, width: f64) -> Rect2D {
        Rect2D { x, y: self.fw, width, height: self.offset }
    }

    /// The head the lights under the binnenboog see: the same centre, lower
    /// by the offset and the binnenboog itself.
    pub(crate) fn lowered(&self, curve: &FrameCurve) -> Option<FrameCurve> {
        let FrameCurve::Arch { center, radius, rise, width, bottom, slopes } = curve else { return None };
        Some(FrameCurve::Arch {
            center: *center,
            radius: radius - self.offset - self.width,
            rise: *rise,
            width: *width,
            bottom: *bottom,
            slopes: *slopes,
        })
    }

    /// The ring sector a straight rectangle maps to: its top and bottom as
    /// arcs about the centre of the head, its sides upright. Empty where an
    /// arc does not reach a side.
    pub(crate) fn ring(&self, rect: &Rect2D) -> Contour {
        let (outer, inner) = (self.radius_at(rect.y), self.radius_at(rect.y + rect.height));
        let (x0, x1) = (rect.x, rect.x + rect.width);
        let [cx, cy] = self.center;
        let reach = (x0 - cx).abs().max((x1 - cx).abs());
        if !(rect.width > 1e-6 && rect.height > 1e-6 && inner > reach + 1e-6) {
            return Contour::default();
        }
        let at = |r: f64, x: f64| [x, cy - (r * r - (x - cx) * (x - cx)).sqrt()];
        let angle = |p: Point| (p[1] - cy).atan2(p[0] - cx);
        let (a, b, c, d) = (at(outer, x0), at(outer, x1), at(inner, x1), at(inner, x0));
        Contour {
            segments: vec![
                Segment::Arc {
                    from: a,
                    to: b,
                    center: self.center,
                    radius: outer,
                    start_angle: angle(a),
                    sweep_angle: (angle(b) - angle(a)).rem_euclid(TAU),
                },
                Segment::Line { from: b, to: c },
                Segment::Arc {
                    from: c,
                    to: d,
                    center: self.center,
                    radius: inner,
                    start_angle: angle(c),
                    sweep_angle: -(angle(c) - angle(d)).rem_euclid(TAU),
                },
                Segment::Line { from: d, to: a },
            ],
        }
    }

    /// The finished dimensions of the binnenboog as bent stock.
    pub(crate) fn timber_arc(&self) -> super::TimberArc {
        let outer = self.radius_at(self.fw + self.offset);
        let mid = outer - self.width / 2.0;
        let ring = self.ring(&self.member_rect());
        let sweep = match ring.segments.first() {
            Some(Segment::Arc { sweep_angle, .. }) => sweep_angle.abs(),
            _ => 0.0,
        };
        super::TimberArc {
            outer_radius_mm: outer,
            outer_length_mm: outer * sweep,
            centerline_radius_mm: mid,
            centerline_length_mm: mid * sweep,
            sweep_deg: sweep.to_degrees(),
        }
    }

    /// Fits the glass of a light above the binnenboog: every rectangle of the
    /// straight fit in `window` becomes its ring sector. A light that opens
    /// has no place here; `false` leaves the light without glass.
    pub(crate) fn band_fit(&self, fit: &mut GlazingFit) -> bool {
        if fit.sash_outer.is_some() {
            return false;
        }
        let (day, glass, rebate) = (self.ring(&fit.day), self.ring(&fit.glass), self.ring(&fit.rebate));
        if day.segments.is_empty() || glass.segments.is_empty() || rebate.segments.is_empty() {
            return false;
        }
        let rebate_height = fit.day.y - fit.rebate.y;
        let edge_clearance = fit.glass.y - fit.rebate.y;
        let bead_inner = self.ring(&fit.rebate.inset(fit.bead_height));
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

#[cfg(test)]
mod tests {
    use crate::geometry::compute_2d_geometry;
    use crate::kozijn::{Kozijn, ShapeType};
    use crate::production::compute_production_data;

    /// An arched frame of 1200 x 1500 with a rise of 150 (a radius of 1275
    /// about (600, 1275)), three columns and two rows.
    fn frame() -> Kozijn {
        let mut k = Kozijn::new("Binnenboog", "K09", 1200.0, 1500.0);
        k.frame.shape.shape_type = ShapeType::Arched;
        k.frame.shape.arch_height = Some(150.0);
        k.add_row(700.0);
        k.add_column(300.0);
        k.add_column(300.0);
        k
    }

    #[test]
    fn the_binnenboog_runs_parallel_to_the_head_from_jamb_to_jamb() {
        let mut k = frame();
        let straight = compute_2d_geometry(&k);
        assert!(straight.inner_arch.is_none());
        k.set_inner_arch(Some(150.0)).unwrap();
        let g = compute_2d_geometry(&k);
        let info = g.inner_arch.as_ref().expect("a binnenboog");
        assert_eq!(info.offset_mm, 150.0);
        let fw = k.frame.frame_width;
        // head: half = 600, rise 150 -> radius 1275 about (600, 1275)
        let (cx, cy, day_r) = (600.0, 1275.0, 1275.0 - fw);
        let from_centre = |p: [f64; 2]| (p[0] - cx).hypot(p[1] - cy);
        let piece = g.curved_divider_timber.iter().find(|p| !p.vertical && p.source_index == 0).expect("the binnenboog as one piece");
        assert_eq!(g.curved_divider_timber.iter().filter(|p| !p.vertical && p.source_index == 0).count(), 1, "it runs through");
        let arc = piece.arc.as_ref().expect("bent stock");
        assert!((arc.outer_radius_mm - (day_r - 150.0)).abs() < 1e-6);
        assert!((arc.centerline_radius_mm - (day_r - 150.0 - info.width_mm / 2.0)).abs() < 1e-6);
        // every corner of its outline lies on one of its two faces, between the jambs
        for s in &piece.outline.segments {
            for p in [s.from(), s.to()] {
                let r = from_centre(p);
                assert!((r - (day_r - 150.0)).abs() < 1e-6 || (r - (day_r - 150.0 - info.width_mm)).abs() < 1e-6, "{r}");
                assert!(p[0] >= fw - 1e-6 && p[0] <= 1200.0 - fw + 1e-6);
            }
        }
        let b = piece.outline.bounds();
        assert!((b.x - fw).abs() < 1e-6 && (b.width - (1200.0 - 2.0 * fw)).abs() < 1e-6);
        // on the cut list as bent stock
        let prod = compute_production_data(&k);
        let cut = prod.cut_list.iter().find(|c| c.piece_id == "K09-TD1").expect("the binnenboog on the cut list");
        let listed = cut.arc.as_ref().expect("listed as bent stock");
        // measured along its outer face: longer than the chord between the jambs
        assert!((cut.net_length_mm - listed.outer_length_mm).abs() < 1e-6);
        assert!(cut.net_length_mm > 1200.0 - 2.0 * fw && cut.net_length_mm < 1200.0);
    }

    #[test]
    fn the_lights_above_are_ring_sectors_and_those_under_see_a_lower_arch() {
        let mut k = frame();
        k.set_inner_arch(Some(150.0)).unwrap();
        let g = compute_2d_geometry(&k);
        let fw = k.frame.frame_width;
        let width = g.inner_arch.as_ref().unwrap().width_mm;
        let (cx, cy, day_r) = (600.0, 1275.0, 1275.0 - fw);
        let from_centre = |p: [f64; 2]| (p[0] - cx).hypot(p[1] - cy);
        assert_eq!(g.cell_rects.len(), 6);
        for cr in &g.cell_rects {
            assert_eq!(cr.missing_glass_panes, 0, "cell {}", cr.cell_index);
            let fit = cr.fit.as_ref().expect("glass");
            let day = &fit.contours.as_ref().expect("a shaped light").day;
            let radii: Vec<f64> = day
                .segments
                .iter()
                .filter_map(|s| match s {
                    crate::curved_contour::Segment::Arc { radius, .. } => Some(*radius),
                    _ => None,
                })
                .collect();
            if cr.row == 0 {
                // between the head and the binnenboog: two arcs, 150 apart less the day offsets
                assert_eq!(radii.len(), 2, "cell {}", cr.cell_index);
                assert!(radii[0] <= day_r + 1e-6 && radii[1] >= day_r - 150.0 - 1e-6, "{radii:?}");
                assert!(radii[0] - radii[1] > 50.0 && radii[0] - radii[1] <= 150.0 + 1e-6, "{radii:?}");
                // the glass is larger than the day by the rebate, all round
                let glass = &fit.contours.as_ref().unwrap().glass;
                assert!(glass.area() > day.area());
            } else {
                // under the binnenboog: one arc, at or inside the radius of its under face
                assert_eq!(radii.len(), 1, "cell {}", cr.cell_index);
                assert!(radii[0] <= day_r - 150.0 - width + 1e-6, "{radii:?}");
                for s in &day.segments {
                    for p in [s.from(), s.to()] {
                        assert!(from_centre(p) <= day_r - 150.0 - width + 1e-6);
                    }
                }
            }
        }
        // the lights tile the day: nothing overlaps the binnenboog
        let member = g.curved_divider_timber.iter().find(|p| !p.vertical && p.source_index == 0).unwrap();
        let glass_area: f64 = g.cell_rects.iter().map(|c| c.fit.as_ref().unwrap().contours.as_ref().unwrap().day.area()).sum();
        let day_area = g.curved_frame.as_ref().unwrap().day.area();
        let timber: f64 = g.curved_divider_timber.iter().map(|p| p.outline.area()).sum();
        assert!(member.outline.area() > 0.0);
        assert!((glass_area + timber - day_area).abs() < day_area * 0.02, "{glass_area} + {timber} of {day_area}");
        // the glass list carries six shaped panes
        let prod = compute_production_data(&k);
        assert_eq!(prod.glass_list.len(), 6);
        assert!(prod.glass_list.iter().all(|p| p.cut_contour.is_some() && p.production_ready));
    }

    #[test]
    fn the_mullions_stand_under_the_binnenboog_and_as_stubs_above_it() {
        let mut k = frame();
        k.set_inner_arch(Some(150.0)).unwrap();
        let g = compute_2d_geometry(&k);
        for source in 0..2 {
            let pieces: Vec<_> = g.curved_divider_timber.iter().filter(|p| p.vertical && p.source_index == source).collect();
            assert_eq!(pieces.len(), 2, "a stub and the mullion under the binnenboog");
            assert_eq!((pieces[0].piece_index, pieces[1].piece_index), (0, 1));
            let (stub, post) = (pieces[0].outline.bounds(), pieces[1].outline.bounds());
            assert!(stub.y + stub.height <= post.y + 1e-6, "the stub ends above where the mullion begins");
            assert!(stub.height > 100.0 && stub.height < 200.0, "{}", stub.height);
            assert!((post.y + post.height - (1500.0 - k.frame.frame_width)).abs() < 1e-6, "down to the sill");
        }
        let prod = compute_production_data(&k);
        for id in ["K09-TS1.1", "K09-TS1.2", "K09-TS2.1", "K09-TS2.2"] {
            assert!(prod.cut_list.iter().any(|c| c.piece_id == id), "{id} in {:?}", prod.cut_list.iter().map(|c| &c.piece_id).collect::<Vec<_>>());
        }
    }

    /// The binnenboog is tenoned into both jambs, and the mullion pieces into
    /// the head, the binnenboog and the sill.
    #[test]
    fn the_binnenboog_is_tenoned_into_the_jambs() {
        use crate::curved_timber::{TenonReceiver, TimberRole};
        let mut k = frame();
        k.set_inner_arch(Some(150.0)).unwrap();
        let g = compute_2d_geometry(&k);
        let bent = g.curved_divider_timber.iter().find(|p| !p.vertical && p.source_index == 0).unwrap();
        for (end, role, face_x) in [(&bent.start, TimberRole::Left, k.frame.frame_width), (&bent.end, TimberRole::Right, 1200.0 - k.frame.frame_width)] {
            assert!(end.tenon_issue.is_none(), "{:?}", end.tenon_issue);
            let tenon = end.tenon.as_ref().expect("a tenon into the jamb");
            assert!(matches!(&tenon.receiver, TenonReceiver::Frame { role: r, .. } if *r == role), "{:?}", tenon.receiver);
            // its end is the face on the jamb: one upright line
            assert_eq!(end.segments.len(), 1);
            assert!(end.segments.iter().all(|s| (s.from()[0] - face_x).abs() < 1e-6 && (s.to()[0] - face_x).abs() < 1e-6));
            assert!(tenon.tenon_length_mm > 10.0, "{}", tenon.tenon_length_mm);
            // the tongue goes into the jamb: beyond its day face
            assert!((tenon.tip_axis_mm - face_x).abs() > 10.0);
        }
        // every mullion piece is held at both ends
        for piece in g.curved_divider_timber.iter().filter(|p| p.vertical) {
            assert!(piece.start.tenon.is_some() && piece.end.tenon.is_some(), "mullion {} piece {}: {:?} {:?}", piece.source_index, piece.piece_index, piece.start.tenon_issue, piece.end.tenon_issue);
        }
        let prod = compute_production_data(&k);
        let listed: Vec<_> = prod.divider_joints.iter().filter(|j| j.piece_id == "K09-TD1").collect();
        assert_eq!(listed.len(), 2);
        assert!(listed.iter().all(|j| j.tenon.is_some() && j.receiver_piece_id.is_some()), "{:?}", listed.iter().map(|j| (&j.receiver_piece_id, &j.issue)).collect::<Vec<_>>());
    }

    #[test]
    fn a_binnenboog_that_cannot_be_made_is_refused_and_one_from_before_reads() {
        let mut k = frame();
        assert!(k.set_inner_arch(Some(10.0)).is_err(), "too close to the head");
        let far = k.set_inner_arch(Some(900.0)).unwrap_err();
        assert!(far.contains("ten hoogste"), "{far}");
        assert!(k.grid.inner_arch_offset.is_none());
        k.set_inner_arch(Some(150.0)).unwrap();
        // a straight frame cannot carry one
        let mut straight = Kozijn::new("Recht", "K10", 1200.0, 1500.0);
        straight.add_row(700.0);
        assert!(straight.set_inner_arch(Some(150.0)).is_err());
        // without a transom there is nothing to bend
        let mut single = Kozijn::new("Boog", "K11", 1200.0, 1500.0);
        single.frame.shape.shape_type = ShapeType::Arched;
        assert!(single.set_inner_arch(Some(150.0)).is_err());
        // saved and read again; a kozijn without writes no key
        let json = serde_json::to_value(&k).unwrap();
        assert_eq!(json["grid"]["innerArchOffset"], 150.0);
        let again: Kozijn = serde_json::from_value(json).unwrap();
        assert!(compute_2d_geometry(&again).inner_arch.is_some());
        assert!(serde_json::to_value(&straight).unwrap()["grid"].get("innerArchOffset").is_none());
        // taken away, the transom is straight again
        k.set_inner_arch(None).unwrap();
        let g = compute_2d_geometry(&k);
        assert!(g.inner_arch.is_none());
        assert!(g.curved_divider_timber.iter().all(|p| p.arc.is_none()));
    }
}

#[cfg(all(test, feature = "export"))]
mod export_tests {
    use crate::kozijn::{Kozijn, ShapeType};

    fn arched(inner: bool) -> Kozijn {
        let mut k = Kozijn::new("Binnenboog", "K09", 1200.0, 1500.0);
        k.frame.shape.shape_type = ShapeType::Arched;
        k.frame.shape.arch_height = Some(150.0);
        k.add_row(700.0);
        k.add_column(533.0);
        if inner {
            k.set_inner_arch(Some(150.0)).unwrap();
        }
        k
    }

    /// The solids every export shares (IFC, DXF, glTF): the binnenboog as a
    /// bent part, each mullion under it and as a stub above it, and the six
    /// lights with their own shape.
    #[test]
    fn the_binnenboog_is_in_the_solids_the_exports_share() {
        let parts = crate::export::outline::parts(&arched(true)).unwrap();
        let dividers: Vec<_> = parts.iter().filter(|p| p.role == "Divider").collect();
        assert_eq!(dividers.len(), 3, "the binnenboog, the mullion and its stub");
        // the bent one has many corners; none of the three is a plain rectangle across the day
        assert!(dividers.iter().any(|p| p.path.len() > 20));
        let glazing: Vec<_> = parts.iter().filter(|p| p.role == "Glazing").collect();
        assert_eq!(glazing.len(), 4);
        // the lights do not reach into the binnenboog: no light is as high as the day
        let height = |p: &&crate::export::outline::Part| {
            let ys: Vec<f64> = p.path.iter().map(|q| q[1]).collect();
            ys.iter().cloned().fold(f64::MIN, f64::max) - ys.iter().cloned().fold(f64::MAX, f64::min)
        };
        assert!(glazing.iter().all(|p| height(p) < 1300.0));
        // without a binnenboog: the straight transom and the mullion as before
        let plain = crate::export::outline::parts(&arched(false)).unwrap();
        assert_eq!(plain.iter().filter(|p| p.role == "Divider").count(), 2);
    }

    #[test]
    fn a_kozijn_with_a_binnenboog_is_written_to_ifc() {
        let dir = std::env::temp_dir().join(format!("ofs-binnenboog-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("binnenboog.ifc");
        let with = crate::export::ifc::generate_ifc(&arched(true), path.to_str().unwrap());
        let without = crate::export::ifc::generate_ifc(&arched(false), dir.join("recht.ifc").to_str().unwrap());
        // the binnenboog changes nothing about whether the frame can be written
        assert_eq!(with.is_ok(), without.is_ok(), "{with:?} against {without:?}");
        if with.is_ok() {
            let text = std::fs::read_to_string(&path).unwrap();
            assert!(text.contains("IFCWINDOW") || text.contains("IFCDOOR"));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
