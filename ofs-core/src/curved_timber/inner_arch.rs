//! Binnenboog (#17): the first transom of an arched frame runs parallel to
//! the head, a fixed distance under it, instead of straight across.
//!
//! The head, the binnenboog and everything between them share one centre, so
//! a straight rectangle "y from the day line of the head" maps onto a ring
//! sector: its top and bottom become arcs about that centre, its sides stay
//! upright. The lights above the binnenboog are such sectors; the lights
//! under it see a lower arch (the same centre, a smaller radius), which the
//! existing arch geometry already fits.

use crate::curved_contour::{Contour, FrameCurve, Segment};

type Point = [f64; 2];
use crate::geometry::Rect2D;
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
    /// Hoefijzer: the binnenboog does not end on the jambs but comes down as
    /// two stiles of its own, the same distance inside the jambs, onto the
    /// sill. The light round it is one U.
    pub legs: bool,
    /// The outer arc of the head and the box of the frame, to draw the
    /// outline of the frame further in.
    outer_radius: f64,
    rise: f64,
    outer_width: f64,
    outer_height: f64,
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
        let FrameCurve::Arch { center, radius, rise, width: outer_width, bottom, slopes } = curve else { return None };
        if slopes.iter().any(|s| s.abs() > 1e-9) {
            return None;
        }
        let fw = kozijn.frame.frame_width;
        let legs = kozijn.grid.inner_arch_legs;
        let arch = Self {
            center: *center,
            day_radius: radius - fw,
            fw,
            offset,
            width,
            left: fw,
            right: outer_width - fw,
            legs,
            outer_radius: *radius,
            rise: *rise,
            outer_width: *outer_width,
            outer_height: *bottom,
        };
        if legs {
            let inside = arch.member().bounds();
            let clear = arch.outer_width - 2.0 * (fw + offset + width);
            if arch.member().segments.is_empty() || clear < 2.0 * MIN_OFFSET_MM || inside.height < 2.0 * MIN_OFFSET_MM {
                return None;
            }
            return Some(arch);
        }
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

    /// The outline of the frame `inset` inward, as its bent head from the left
    /// jamb to the right one; `None` where it has no head left, or the head
    /// does not come down to upright jambs above `floor`.
    fn inset_head(&self, inset: f64, floor: f64) -> Option<Segment> {
        let curve = FrameCurve::Arch {
            center: self.center,
            radius: self.outer_radius,
            rise: self.rise,
            width: self.outer_width,
            // deep enough that the sill never cuts the jambs short
            bottom: self.outer_height + 2.0 * inset.abs() + 10.0,
            slopes: [0.0, 0.0],
        };
        let head = curve.outline(inset).segments.into_iter().find(|s| matches!(s, Segment::Arc { .. }))?;
        let (a, b) = (head.from(), head.to());
        (a[0] < b[0] && a[1] < floor - 1.0 && b[1] < floor - 1.0).then_some(head)
    }

    /// The U between the outline of the frame `outer` inward and `inner`
    /// inward, both standing on `floor`: round the head and down both jambs.
    fn between(&self, outer: f64, inner: f64, floor: f64) -> Contour {
        let (Some(out), Some(inn)) = (self.inset_head(outer, floor), self.inset_head(inner, floor)) else { return Contour::default() };
        let back = match &inn {
            Segment::Arc { from, to, center, radius, start_angle, sweep_angle } => Segment::Arc {
                from: *to,
                to: *from,
                center: *center,
                radius: *radius,
                start_angle: start_angle + sweep_angle,
                sweep_angle: -sweep_angle,
            },
            line => line.clone(),
        };
        let (ol, or, il, ir) = (out.from(), out.to(), inn.from(), inn.to());
        let line = |from: Point, to: Point| Segment::Line { from, to };
        let segments = vec![
            out,
            line(or, [or[0], floor]),
            line([or[0], floor], [ir[0], floor]),
            line([ir[0], floor], ir),
            back,
            line(il, [il[0], floor]),
            line([il[0], floor], [ol[0], floor]),
            line([ol[0], floor], ol),
        ];
        Contour { segments: segments.into_iter().filter(|s| s.length() > 1e-9).collect() }
    }

    /// The outline of the binnenboog itself.
    pub(crate) fn member(&self) -> Contour {
        if self.legs {
            let top = self.fw + self.offset;
            self.between(top, top + self.width, self.outer_height - self.fw)
        } else {
            self.ring(&self.member_rect())
        }
    }

    /// The face width the lights inside see as their frame: with a hoefijzer
    /// the outline of the frame moved in to its inner face.
    pub(crate) fn under_fw(&self) -> f64 {
        if self.legs { self.crown() } else { self.fw }
    }

    /// The box of the light inside a hoefijzer.
    pub(crate) fn inner_window(&self) -> Rect2D {
        let e = self.crown();
        Rect2D { x: e, y: e, width: self.outer_width - 2.0 * e, height: self.outer_height - self.fw - e }
    }

    /// The pieces a hoefijzer is made of: the left stile, the bent head and
    /// the right stile, each with its two end faces and its length.
    pub(crate) fn horseshoe_pieces(&self) -> Vec<(Contour, Segment, Segment, f64, Option<super::TimberArc>)> {
        let top = self.fw + self.offset;
        let floor = self.outer_height - self.fw;
        let (Some(out), Some(inn)) = (self.inset_head(top, floor), self.inset_head(top + self.width, floor)) else { return Vec::new() };
        let (ol, or, il, ir) = (out.from(), out.to(), inn.from(), inn.to());
        let line = |from: Point, to: Point| Segment::Line { from, to };
        let stile = |o: Point, i: Point| {
            let outline = Contour { segments: vec![line(o, i), line(i, [i[0], floor]), line([i[0], floor], [o[0], floor]), line([o[0], floor], o)] };
            let length = floor - o[1].min(i[1]);
            // both faces from left to right, as the ends of a stile are read
            let (a, b) = if o[0] <= i[0] { (o, i) } else { (i, o) };
            (outline, line(a, b), line([a[0], floor], [b[0], floor]), length, None)
        };
        let Segment::Arc { from, to, center, radius, start_angle, sweep_angle } = &inn else { return Vec::new() };
        let back = Segment::Arc { from: *to, to: *from, center: *center, radius: *radius, start_angle: start_angle + sweep_angle, sweep_angle: -sweep_angle };
        let (outer_radius, sweep) = match &out {
            Segment::Arc { radius, sweep_angle, .. } => (*radius, sweep_angle.abs()),
            _ => return Vec::new(),
        };
        let mid = outer_radius - self.width / 2.0;
        let arc = super::TimberArc {
            outer_radius_mm: outer_radius,
            outer_length_mm: outer_radius * sweep,
            centerline_radius_mm: mid,
            centerline_length_mm: mid * sweep,
            sweep_deg: sweep.to_degrees(),
        };
        let head = Contour { segments: vec![out.clone(), line(or, ir), back, line(il, ol)] };
        vec![stile(ol, il), (head, line(ol, il), line(or, ir), outer_radius * sweep, Some(arc)), stile(or, ir)]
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
        // round a hoefijzer its levels say how far the U lies inward; `x`
        // and `width` cut the part of one column out of it
        Rect2D { x, y: self.fw, width, height: self.offset }
    }

    /// The head the lights under the binnenboog see: the same centre, lower
    /// by the offset and the binnenboog itself.
    pub(crate) fn lowered(&self, curve: &FrameCurve) -> Option<FrameCurve> {
        let FrameCurve::Arch { center, radius, rise, width, bottom, slopes } = curve else { return None };
        if self.legs {
            // the whole outline moves in; the sill stays where it is
            return Some(FrameCurve::Arch {
                center: *center,
                radius: *radius,
                rise: *rise,
                width: *width,
                bottom: *bottom + self.offset + self.width,
                slopes: *slopes,
            });
        }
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
        if self.legs {
            // round a hoefijzer the same holds for the whole outline of the
            // frame: the level under the top is how far it is moved inward,
            // and the U stands that much deeper in the sill
            let u = self.between(rect.y, rect.y + rect.height, self.outer_height - rect.y);
            // the part of one column: cut where a mullion bounds it, not
            // where the U itself ends
            let (x0, x1) = (rect.x, rect.x + rect.width);
            let (cut_left, cut_right) = (x0 > rect.y + 1e-6, x1 < self.outer_width - rect.y - 1e-6);
            if u.segments.is_empty() || !(cut_left || cut_right) {
                return u;
            }
            let far = 4.0 * (self.outer_width + self.outer_height);
            let left = if cut_left { x0 } else { -far };
            let right = if cut_right { x1 } else { far };
            return u.clipped(&Rect2D { x: left, y: -far, width: right - left, height: 2.0 * far });
        }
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
}

#[cfg(test)]
mod tests {
    use crate::geometry::compute_2d_geometry;
    use crate::kozijn::{Kozijn, ShapeType};
    use crate::production::compute_production_data;
    use crate::curved_timber::{TenonReceiver, TimberRole};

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
    fn windows_open_above_and_under_a_binnenboog_and_inside_a_hoefijzer() {
        use crate::kozijn::{OpeningDirection, PanelType};
        let ring = |k: &Kozijn, cell: usize| {
            let g = compute_2d_geometry(k);
            let c = &g.cell_rects[cell];
            let f = c.fit.as_ref().unwrap_or_else(|| panic!("{} cell {cell}: {:?}", k.name, c.rect)).contours.clone().unwrap();
            let wood: f64 = f.sash_timber.iter().map(|p| p.outline.area()).sum();
            let ring = f.sash_outer.as_ref().unwrap().area() - f.day.area();
            assert!((wood - ring).abs() < 1.0, "cell {cell}: {wood} against {ring}");
        };
        let mut k = Kozijn::new("Binnenboog", "K09", 1600.0, 2000.0);
        k.frame.shape.shape_type = ShapeType::Arched;
        k.frame.shape.arch_height = Some(150.0);
        k.add_row(700.0);
        k.add_column(700.0);
        k.set_inner_arch(Some(330.0)).unwrap();
        for cell in 0..4 {
            k.change_cell_opening(cell, if cell < 2 { PanelType::Tilt } else { PanelType::Turn }, (cell >= 2).then_some(OpeningDirection::Left)).unwrap();
            ring(&k, cell);
        }
        let mut k = Kozijn::new("Hoefijzer", "K44", 1500.0, 2200.0);
        k.frame.shape.shape_type = ShapeType::Arched;
        k.frame.shape.arch_height = Some(750.0);
        k.add_row(900.0);
        k.set_inner_arch_as(Some(150.0), true).unwrap();
        k.change_cell_opening(1, PanelType::Turn, Some(OpeningDirection::Left)).unwrap();
        ring(&k, 1);
        // the U round it closes on itself: it stays fixed
        k.change_cell_opening(0, PanelType::Turn, Some(OpeningDirection::Left)).unwrap();
        assert!(compute_2d_geometry(&k).cell_rects[0].fit.is_none());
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

    /// A half-round frame of 1200 x 1800 with one column and two rows: the
    /// head is a half circle of radius 600 about (600, 600).
    fn half_round() -> Kozijn {
        let mut k = Kozijn::new("Hoefijzer", "K12", 1200.0, 1800.0);
        k.frame.shape.shape_type = ShapeType::Arched;
        k.frame.shape.arch_height = Some(600.0);
        // a timber rebate all round, the same on every side
        k.frame.aansluiting.dorpel = crate::edge::DorpelMake::Hout;
        k.add_row(900.0);
        k
    }

    /// Hoefijzer: under a half-round head a binnenboog cannot reach the
    /// jambs; it comes down as two stiles of its own, onto the sill.
    #[test]
    fn a_hoefijzer_follows_the_head_and_comes_down_as_two_stiles() {
        let mut k = half_round();
        // a plain binnenboog has no room under a half circle
        assert!(k.set_inner_arch(Some(120.0)).is_err());
        k.set_inner_arch_as(Some(120.0), true).unwrap();
        let g = compute_2d_geometry(&k);
        let info = g.inner_arch.as_ref().expect("a hoefijzer");
        assert!(info.legs);
        let fw = k.frame.frame_width;
        let (w, sill) = (info.width_mm, 1800.0 - fw);
        // three pieces: the left stile, the bent head, the right stile
        let pieces: Vec<_> = g.curved_divider_timber.iter().collect();
        assert_eq!(pieces.len(), 3);
        assert!(pieces[0].vertical && pieces[2].vertical && !pieces[1].vertical);
        assert!(pieces[1].joints_by_drawing && !pieces[0].joints_by_drawing && !pieces[2].joints_by_drawing);
        let (left, head, right) = (pieces[0].outline.bounds(), pieces[1].outline.bounds(), pieces[2].outline.bounds());
        // the stiles stand 120 inside the jambs, on the sill, as wide as the binnenboog
        assert!((left.x - (fw + 120.0)).abs() < 1e-6 && (left.width - w).abs() < 1e-6, "{left:?}");
        assert!((right.x + right.width - (1200.0 - fw - 120.0)).abs() < 1e-6 && (right.width - w).abs() < 1e-6);
        assert!((left.y + left.height - sill).abs() < 1e-6 && (right.y + right.height - sill).abs() < 1e-6);
        // the head spans them and is bent about the centre of the frame's head
        assert!((head.x - left.x).abs() < 1e-6 && (head.x + head.width - (right.x + right.width)).abs() < 1e-6);
        assert!((head.y - (fw + 120.0)).abs() < 1e-6, "its crown 120 under the day line of the head: {head:?}");
        let arc = pieces[1].arc.as_ref().expect("bent stock");
        assert!((arc.outer_radius_mm - (600.0 - fw - 120.0)).abs() < 1e-6);
        assert!((arc.sweep_deg - 180.0).abs() < 1e-6, "half a turn under a half-round head");
        assert!(pieces[0].arc.is_none() && pieces[2].arc.is_none());
        // on the cut list: two straight stiles and a bent head
        let prod = compute_production_data(&k);
        let cuts: Vec<_> = prod.cut_list.iter().filter(|c| c.piece_id.starts_with("K12-T")).collect();
        assert_eq!(cuts.iter().map(|c| c.piece_id.as_str()).collect::<Vec<_>>(), ["K12-TS1.1", "K12-TD1", "K12-TS1.2"]);
        assert!((cuts[0].net_length_mm - left.height).abs() < 1e-6);
        assert!(cuts[1].arc.is_some() && (cuts[1].net_length_mm - arc.outer_length_mm).abs() < 1e-6);
        // each stile is tenoned up into the bent head and down into the sill
        for stile in [pieces[0], pieces[2]] {
            let up = stile.start.tenon.as_ref().unwrap_or_else(|| panic!("a tenon into the head: {:?}", stile.start.tenon_issue));
            assert!(matches!(up.receiver, TenonReceiver::Divider { vertical: false, source_index: 0, piece_index: 0 }), "{:?}", up.receiver);
            assert!(up.tip_axis_mm < up.shoulder_center[1] && up.tenon_length_mm >= 12.5);
            let b = stile.outline.bounds();
            assert!(up.cross_range_mm[0] >= b.x && up.cross_range_mm[1] <= b.x + b.width);
            let down = stile.end.tenon.as_ref().unwrap_or_else(|| panic!("a tenon into the sill: {:?}", stile.end.tenon_issue));
            assert!(matches!(down.receiver, TenonReceiver::Frame { role: TimberRole::Bottom, .. }), "{:?}", down.receiver);
        }
        assert!(pieces[1].start.tenon.is_none() && pieces[1].start.tenon_issue.is_none());
        let joints: Vec<_> = prod.divider_joints.iter().filter(|j| j.piece_id.starts_with("K12-TS1")).collect();
        assert_eq!(joints.len(), 4);
        assert!(joints.iter().all(|j| j.tenon.is_some() && j.receiver_piece_id.is_some()));
        assert_eq!(joints.iter().filter(|j| j.receiver_piece_id.as_deref() == Some("K12-TD1")).count(), 2);
    }

    /// Under a getoogd head the stiles meet the bent head on a sloping cut;
    /// the tenon still goes straight up into it.
    #[test]
    fn the_stiles_of_a_hoefijzer_under_a_getoogd_head_are_tenoned_too() {
        let mut k = Kozijn::new("Hoefijzer", "K13", 1200.0, 1800.0);
        k.frame.shape.shape_type = ShapeType::Arched;
        k.frame.shape.arch_height = Some(300.0);
        k.add_row(900.0);
        k.set_inner_arch_as(Some(120.0), true).unwrap();
        let g = compute_2d_geometry(&k);
        let stiles: Vec<_> = g.curved_divider_timber.iter().filter(|p| p.vertical).collect();
        assert_eq!(stiles.len(), 2);
        for stile in stiles {
            assert!(stile.start.angle_deg > 1.0, "a sloping cut: {}", stile.start.angle_deg);
            for end in [&stile.start, &stile.end] {
                assert!(end.tenon.is_some(), "{:?}", end.tenon_issue);
            }
        }
        assert!(crate::validation::validate(&k).iter().all(|e| !matches!(e, crate::validation::ValidationError::DividerJoint { .. })));
    }

    /// More transoms inside a hoefijzer run straight from stile to stile and
    /// are tenoned into the stiles; the lights inside are stacked.
    #[test]
    fn transoms_inside_a_hoefijzer_run_from_stile_to_stile() {
        let mut k = half_round();
        k.add_row(600.0);
        k.set_inner_arch_as(Some(120.0), true).unwrap();
        let g = compute_2d_geometry(&k);
        let fw = k.frame.frame_width;
        let w = g.inner_arch.as_ref().expect("still a hoefijzer").width_mm;
        let (left, right) = (fw + 120.0 + w, 1200.0 - fw - 120.0 - w);
        // the U, the arched light under the bent head and the light under the transom
        assert_eq!(g.cell_rects.len(), 3);
        assert!(g.cell_rects.iter().all(|c| c.fit.is_some() && c.missing_glass_panes == 0));
        let transom = &g.h_dividers[1];
        assert!((transom.x - left).abs() < 1e-6 && (transom.x + transom.width - right).abs() < 1e-6, "{transom:?}");
        let (upper, lower) = (g.cell_rects[1].opening_bounds.as_ref().unwrap(), g.cell_rects[2].opening_bounds.as_ref().unwrap());
        assert!((upper.y + upper.height - transom.y).abs() < 1e-6);
        assert!((lower.y - (transom.y + transom.height)).abs() < 1e-6 && (lower.x - left).abs() < 1e-6 && (lower.width - (right - left)).abs() < 1e-6, "{lower:?}");
        assert!((lower.y + lower.height - (1800.0 - fw)).abs() < 1e-6);
        // five pieces: two stiles, the bent head, and the transom between the stiles
        assert_eq!(g.curved_divider_timber.len(), 4);
        let piece = g.curved_divider_timber.iter().find(|p| !p.vertical && p.source_index == 1).expect("the transom");
        assert!((piece.net_length_mm - (right - left)).abs() < 1e-6);
        for end in [&piece.start, &piece.end] {
            let tenon = end.tenon.as_ref().unwrap_or_else(|| panic!("{:?}", end.tenon_issue));
            assert!(matches!(tenon.receiver, TenonReceiver::Divider { vertical: true, source_index: 0, .. }), "{:?}", tenon.receiver);
        }
        let prod = compute_production_data(&k);
        assert_eq!(prod.cut_list.iter().filter(|c| c.piece_id.starts_with("K12-T")).map(|c| c.piece_id.as_str()).collect::<Vec<_>>(), ["K12-TS1.1", "K12-TD1", "K12-TS1.2", "K12-TD2"]);
        assert_eq!(prod.glass_list.len(), 3);
    }

    /// Mullions stand inside a hoefijzer, with a stub through the U above
    /// it; the U is one light per column.
    #[test]
    fn a_mullion_inside_a_hoefijzer_divides_the_u_and_the_light_inside() {
        let mut k = half_round();
        k.add_column(500.0);
        let plain = k.clone();
        k.set_inner_arch_as(Some(120.0), true).unwrap();
        let g = compute_2d_geometry(&k);
        let fw = k.frame.frame_width;
        let w = g.inner_arch.as_ref().expect("a hoefijzer").width_mm;
        let v = g.v_dividers[0].clone();
        assert_eq!(g.cell_rects.len(), 4);
        assert!(g.cell_rects.iter().all(|c| c.fit.is_some() && c.missing_glass_panes == 0), "{:?}", g.cell_rects.iter().map(|c| (c.row, c.col, c.missing_glass_panes)).collect::<Vec<_>>());
        // the two halves of the U: each from its jamb to the stub of the mullion
        let day = |i: usize| g.cell_rects[i].fit.as_ref().unwrap().contours.as_ref().unwrap().day.clone();
        let (left, right) = (day(0), day(1));
        assert!((left.bounds().x - fw).abs() < 1e-6 && (left.bounds().x + left.bounds().width - v.x).abs() < 1e-6, "{:?}", left.bounds());
        assert!((right.bounds().x - (v.x + v.width)).abs() < 1e-6 && (right.bounds().x + right.bounds().width - (1200.0 - fw)).abs() < 1e-6);
        assert!((left.bounds().y + left.bounds().height - (1800.0 - fw)).abs() < 1e-6, "its leg stands on the sill");
        // together with the stub they fill the U of the single light
        let mut single = half_round();
        single.set_inner_arch_as(Some(120.0), true).unwrap();
        let whole = compute_2d_geometry(&single).cell_rects[0].fit.as_ref().unwrap().contours.as_ref().unwrap().day.area();
        let stub = g.curved_divider_timber.iter().find(|p| p.vertical && p.source_index == 0 && p.piece_index == 0).expect("the stub");
        assert!((left.area() + right.area() + stub.outline.area() - whole).abs() < 1.0, "{} + {} + {} against {whole}", left.area(), right.area(), stub.outline.area());
        // inside: two lights from the stiles to the mullion
        let inner = |i: usize| g.cell_rects[i].opening_bounds.clone().unwrap();
        assert!((inner(2).x - (fw + 120.0 + w)).abs() < 1e-6 && (inner(2).x + inner(2).width - v.x).abs() < 1e-6, "{:?}", inner(2));
        assert!((inner(3).x + inner(3).width - (1200.0 - fw - 120.0 - w)).abs() < 1e-6);
        // the pieces: stub and mullion (TS1), the stiles (TS2) and the bent head, all tenoned
        let prod = compute_production_data(&k);
        let mut ids: Vec<_> = prod.cut_list.iter().filter(|c| c.piece_id.starts_with("K12-T")).map(|c| c.piece_id.as_str()).collect();
        ids.sort();
        assert_eq!(ids, ["K12-TD1", "K12-TS1.1", "K12-TS1.2", "K12-TS2.1", "K12-TS2.2"]);
        for piece in g.curved_divider_timber.iter().filter(|p| p.vertical) {
            assert!(piece.start.tenon.is_some() && piece.end.tenon.is_some(), "{} {}: {:?} {:?}", piece.source_index, piece.piece_index, piece.start.tenon_issue, piece.end.tenon_issue);
        }
        assert_eq!(prod.glass_list.len(), 4);
        // and it goes to the exports as the plain frame does
        let parts = crate::export::outline::parts(&k).unwrap();
        assert_eq!(parts.iter().filter(|p| p.role == "Glazing").count(), 4);
        let dir = std::env::temp_dir().join(format!("ofs-hoefijzer-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let with = crate::export::ifc::generate_ifc(&k, dir.join("a.ifc").to_str().unwrap());
        let without = crate::export::ifc::generate_ifc(&plain, dir.join("b.ifc").to_str().unwrap());
        assert_eq!(with.is_ok(), without.is_ok(), "{with:?} against {without:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn round_a_hoefijzer_lies_one_u_shaped_light_and_inside_it_an_arched_one() {
        let mut k = half_round();
        k.set_inner_arch_as(Some(120.0), true).unwrap();
        let g = compute_2d_geometry(&k);
        let fw = k.frame.frame_width;
        let w = g.inner_arch.as_ref().unwrap().width_mm;
        assert_eq!(g.cell_rects.len(), 2);
        let (round, inside) = (&g.cell_rects[0], &g.cell_rects[1]);
        assert_eq!((round.missing_glass_panes, inside.missing_glass_panes), (0, 0));
        let u = round.fit.as_ref().unwrap().contours.as_ref().expect("a shaped light");
        // the U: round the head and down both jambs, eight sides, two of them bent
        assert_eq!(u.day.segments.len(), 8);
        let arcs: Vec<f64> = u
            .day
            .segments
            .iter()
            .filter_map(|s| match s {
                crate::curved_contour::Segment::Arc { radius, .. } => Some(*radius),
                _ => None,
            })
            .collect();
        assert_eq!(arcs.len(), 2);
        assert!((arcs[0] - (600.0 - fw)).abs() < 1e-6 && (arcs[1] - (600.0 - fw - 120.0)).abs() < 1e-6, "{arcs:?}");
        let b = u.day.bounds();
        assert!((b.x - fw).abs() < 1e-6 && (b.width - (1200.0 - 2.0 * fw)).abs() < 1e-6 && (b.y + b.height - (1800.0 - fw)).abs() < 1e-6);
        // the light inside: under the inner face of the hoefijzer, down to the sill
        let arched = inside.fit.as_ref().unwrap().contours.as_ref().expect("a shaped light");
        let ib = arched.day.bounds();
        let e = fw + 120.0 + w;
        assert!((ib.x - e).abs() < 1e-6 && (ib.y - e).abs() < 1e-6 && (ib.width - (1200.0 - 2.0 * e)).abs() < 1e-6, "{ib:?}");
        assert!((ib.y + ib.height - (1800.0 - fw)).abs() < 1e-6);
        // the two lights and the hoefijzer fill the day
        let day = g.curved_frame.as_ref().unwrap().day.area();
        let timber: f64 = g.curved_divider_timber.iter().map(|p| p.outline.area()).sum();
        let lights = u.day.area() + arched.day.area();
        assert!((lights + timber - day).abs() < day * 1e-6, "{lights} + {timber} of {day}");
        // the glass reaches into the rebate all round, also at the feet of the U
        assert!(u.glass.area() > u.day.area());
        assert!(u.glass.bounds().y + u.glass.bounds().height > 1800.0 - fw);
        // on the glass list: one U with its outline, one arched pane
        let prod = compute_production_data(&k);
        assert_eq!(prod.glass_list.len(), 2);
        assert!(prod.glass_list.iter().all(|p| p.cut_contour.is_some() && p.production_ready));
        assert_eq!(prod.glass_list[0].cut_contour.as_ref().unwrap().segments.len(), 8);
    }

    #[test]
    fn a_hoefijzer_asks_for_one_column_and_one_transom_and_room_inside() {
        let mut k = half_round();
        assert!(k.set_inner_arch_as(Some(480.0), true).is_err(), "nothing left inside");
        assert!(k.grid.inner_arch_offset.is_none() && !k.grid.inner_arch_legs);
        // a mullion that would stand in a stile of the hoefijzer
        k.add_column(190.0);
        assert_eq!(compute_2d_geometry(&k).v_dividers.len(), 1);
        assert!(k.set_inner_arch_as(Some(120.0), true).unwrap_err().contains("tussenstijl"));
        // a transom too close under the bent head leaves no light there
        let mut k = Kozijn::new("Hoefijzer", "K12", 1200.0, 1800.0);
        k.frame.shape.shape_type = ShapeType::Arched;
        k.frame.shape.arch_height = Some(150.0);
        k.add_row(900.0);
        k.add_row(400.0);
        (k.grid.rows[0].size, k.grid.rows[1].size, k.grid.rows[2].size) = (60.0, 40.0, 1432.0);
        let second = compute_2d_geometry(&k).h_dividers[1].y;
        assert!(second < 334.0, "the second transom at {second}");
        assert!(k.set_inner_arch_as(Some(120.0), true).is_err());
        // saved and read again; a binnenboog without stiles writes no key for them
        let mut k = half_round();
        k.set_inner_arch_as(Some(120.0), true).unwrap();
        let json = serde_json::to_value(&k).unwrap();
        assert_eq!(json["grid"]["innerArchLegs"], true);
        let again: Kozijn = serde_json::from_value(json).unwrap();
        assert!(compute_2d_geometry(&again).inner_arch.is_some_and(|a| a.legs));
        let mut plain = frame();
        plain.set_inner_arch(Some(150.0)).unwrap();
        assert!(serde_json::to_value(&plain).unwrap()["grid"].get("innerArchLegs").is_none());
        // it also stands under a flatter head
        let mut flat = Kozijn::new("Toog", "K13", 1200.0, 1500.0);
        flat.frame.shape.shape_type = ShapeType::Arched;
        flat.frame.shape.arch_height = Some(150.0);
        flat.add_row(700.0);
        flat.set_inner_arch_as(Some(120.0), true).unwrap();
        let g = compute_2d_geometry(&flat);
        assert_eq!(g.curved_divider_timber.len(), 3);
        assert_eq!(g.cell_rects.iter().filter(|c| c.fit.is_some()).count(), 2);
        // taken away, both are gone
        k.set_inner_arch(None).unwrap();
        assert!(!k.grid.inner_arch_legs && compute_2d_geometry(&k).inner_arch.is_none());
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

    /// A hoefijzer with a transom inside goes to the exports as its pieces.
    #[test]
    fn a_hoefijzer_with_a_transom_inside_is_exported() {
        let mut k = Kozijn::new("Hoefijzer", "K12", 1200.0, 1800.0);
        k.frame.shape.shape_type = ShapeType::Arched;
        k.frame.shape.arch_height = Some(600.0);
        k.add_row(900.0);
        k.add_row(600.0);
        let plain = k.clone();
        k.set_inner_arch_as(Some(120.0), true).unwrap();
        let parts = crate::export::outline::parts(&k).unwrap();
        assert_eq!(parts.iter().filter(|p| p.role == "Divider").count(), 4, "two stiles, the bent head and the transom");
        assert_eq!(parts.iter().filter(|p| p.role == "Glazing").count(), 3);
        let dir = std::env::temp_dir().join(format!("ofs-hoefijzer-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let with = crate::export::ifc::generate_ifc(&k, dir.join("hoefijzer.ifc").to_str().unwrap());
        let without = crate::export::ifc::generate_ifc(&plain, dir.join("recht.ifc").to_str().unwrap());
        assert_eq!(with.is_ok(), without.is_ok(), "{with:?} against {without:?}");
        let _ = std::fs::remove_dir_all(&dir);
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
