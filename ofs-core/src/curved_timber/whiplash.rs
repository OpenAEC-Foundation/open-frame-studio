//! Bent mullions (#17): the zweepslag (each mullion an S from the sill to the
//! head) and a mullion along a line the user drew. The centre line is a chain
//! of lines and arcs that run into each other without a bend, so every line
//! along it (the faces of the mullion, the day line, the rebate, the glass)
//! is the same chain with other radii.
//!
//! A bent mullion runs through from the sill to the head; the transoms are
//! cut between the mullions. A light is what is left of the day of the frame
//! between two mullions and two transoms. Each outline is given by one
//! number: how far it lies outward of the day line, into the timber.

use super::cut::{beside, crossing, half, heading, line, reversed, smooth, strip};
use crate::curved_contour::{Contour, FrameCurve, Segment};
use crate::geometry::Rect2D;
use crate::kozijn::Kozijn;
use std::f64::consts::{PI, TAU};

type Point = [f64; 2];

/// The least a light measures across, in mm.
const MIN_MM: f64 = 40.0;
pub const MIN_AMPLITUDE_MM: f64 = 10.0;

struct Mullion {
    /// The centre line, downward, run on past the head and the sill.
    centre: Vec<Segment>,
    width: f64,
    bent: bool,
}

pub(crate) struct BentMullions<'a> {
    /// The uitslag of the zweepslag; 0 where the mullions follow drawn lines.
    pub amplitude: f64,
    /// The face width of the first mullion.
    pub width: f64,
    curve: &'a FrameCurve,
    fw: f64,
    mullions: Vec<Mullion>,
    /// Each transom from its upper to its lower face.
    transoms: Vec<(f64, f64)>,
}

/// A piece of timber: its outline and the faces at its two ends.
pub(crate) struct BentPiece {
    pub outline: Contour,
    pub start: Vec<Segment>,
    pub end: Vec<Segment>,
    /// Along its centre line for a mullion, over its ends for a transom.
    pub length_mm: f64,
}

/// The arc about `center` from `from` to `to`, the short way round.
fn arc(center: Point, radius: f64, from: Point, to: Point) -> Segment {
    let angle = |p: Point| (p[1] - center[1]).atan2(p[0] - center[0]);
    let mut sweep = (angle(to) - angle(from)).rem_euclid(TAU);
    if sweep > PI {
        sweep -= TAU;
    }
    Segment::Arc { from, to, center, radius, start_angle: angle(from), sweep_angle: sweep }
}

/// Run the line on past both its ends: a little further round, then straight.
fn run_on(core: &[Segment]) -> Vec<Segment> {
    const FAR: f64 = 1e4;
    let further = |s: &mut Segment, at_end: bool| {
        if let Segment::Arc { from, to, center, radius, start_angle, sweep_angle } = s {
            let step = (300.0 / *radius).min(0.35) * sweep_angle.signum();
            let at = |a: f64| [center[0] + *radius * a.cos(), center[1] + *radius * a.sin()];
            *sweep_angle += step;
            if at_end {
                *to = at(*start_angle + *sweep_angle);
            } else {
                *start_angle -= step;
                *from = at(*start_angle);
            }
        }
    };
    let mut parts = core.to_vec();
    further(&mut parts[0], false);
    let last = parts.len() - 1;
    further(&mut parts[last], true);
    let (p, d) = (parts[0].from(), heading(&parts[0], false));
    let (q, e) = (parts[last].to(), heading(&parts[last], true));
    let mut out = vec![line([p[0] - d[0] * FAR, p[1] - d[1] * FAR], p)];
    out.extend(parts);
    out.push(line(q, [q[0] + e[0] * FAR, q[1] + e[1] * FAR]));
    out
}

/// Where the upright line at `x` enters and leaves the outline.
fn levels(outline: &Contour, x: f64) -> Option<(f64, f64)> {
    let c = crossing(outline, &[line([x, -1e5], [x, 1e5])])?;
    Some((c.inside[0].from()[1], c.inside[c.inside.len() - 1].to()[1]))
}

impl<'a> BentMullions<'a> {
    pub(crate) fn asked(kozijn: &Kozijn) -> bool {
        kozijn.grid.whiplash.is_some() || kozijn.grid.columns.iter().skip(1).any(|c| !c.path.is_empty())
    }

    /// The bent mullions of `kozijn`, or why they cannot be made.
    pub(crate) fn new(kozijn: &Kozijn, curve: &'a FrameCurve, mullions: &[Rect2D], transoms: &[Rect2D]) -> Result<Self, &'static str> {
        if kozijn.frame.material.is_profile_system() {
            return Err("alleen in een houten kozijn");
        }
        if kozijn.layout.is_some() {
            return Err("niet in de vrije indeling");
        }
        if kozijn.grid.inner_arch_offset.is_some() || kozijn.grid.sub_arches {
            return Err("niet samen met een binnenboog, hoefijzer of vorktracering");
        }
        let Some(first) = mullions.first() else { return Err("zet eerst een tussenstijl in het kozijn; die krijgt de bocht") };
        let fw = kozijn.frame.frame_width;
        let day = curve.outline(fw);
        let mut out = Self {
            amplitude: 0.0,
            width: first.width,
            curve,
            fw,
            mullions: Vec::with_capacity(mullions.len()),
            transoms: transoms.iter().map(|t| (t.y, t.y + t.height)).collect(),
        };
        for (i, m) in mullions.iter().enumerate() {
            let x = m.x + m.width / 2.0;
            let (top, sill) = levels(&day, x).ok_or("de tussenstijl staat buiten de dag van het kozijn")?;
            let drawn = kozijn.grid.columns.get(i + 1).map_or(&[][..], |c| &c.path[..]);
            let core = if !drawn.is_empty() {
                let mut points: Vec<Point> = drawn.iter().filter(|p| p.iter().all(|v| v.is_finite())).map(|p| [x + p[0], top + p[1].clamp(0.0, 1.0) * (sill - top)]).collect();
                points.sort_by(|a, b| a[1].total_cmp(&b[1]));
                points.dedup_by(|a, b| (a[1] - b[1]).abs() < 1.0);
                // the line begins on the head and ends on the sill
                if let Some(p) = points.first().copied().filter(|p| p[1] > top + 1.0) {
                    points.insert(0, [p[0], top]);
                }
                if let Some(p) = points.last().copied().filter(|p| p[1] < sill - 1.0) {
                    points.push([p[0], sill]);
                }
                smooth(&points)
            } else if let Some(amplitude) = kozijn.grid.whiplash {
                if !(amplitude.is_finite() && amplitude >= MIN_AMPLITUDE_MM) {
                    return Err("de uitslag is te klein");
                }
                out.amplitude = amplitude;
                // each arc spans half the height and stands the uitslag off its chord
                let chord = (sill - top) / 2.0;
                if chord < 4.0 * MIN_MM || amplitude > chord / 2.0 {
                    return Err("de uitslag is te groot voor deze hoogte");
                }
                let radius = (chord * chord / 4.0 + amplitude * amplitude) / (2.0 * amplitude);
                let mid = (top + sill) / 2.0;
                vec![
                    arc([x + (radius - amplitude), mid - chord / 2.0], radius, [x, top], [x, mid]),
                    arc([x - (radius - amplitude), mid + chord / 2.0], radius, [x, mid], [x, sill]),
                ]
            } else {
                vec![line([x, top], [x, sill])]
            };
            if core.is_empty() {
                return Err("de lijn van de tussenstijl heeft ten minste twee punten nodig");
            }
            if core.iter().any(|s| matches!(s, Segment::Arc { radius, .. } if *radius < 2.0 * m.width)) {
                return Err("de bocht is te krap; de straal is ten minste twee keer de breedte van de stijl");
            }
            let bent = core.iter().any(|s| matches!(s, Segment::Arc { .. }));
            out.mullions.push(Mullion { centre: run_on(&core), width: m.width, bent });
        }
        const TIGHT: &str = "naast elke tussenstijl moet over de hele hoogte een vak overblijven waar hij uitzwaait";
        for k in 0..out.mullions.len() {
            out.mullion(k).ok_or(TIGHT)?;
        }
        // a light is wide enough where it still has room MIN_MM narrower, and
        // its rebate closes too
        let rebate = (out.width / 2.0 - 1.0).min(20.0);
        for col in 0..out.columns() {
            for row in 0..=out.transoms.len() {
                if [0.0, rebate, -MIN_MM / 2.0].iter().any(|&o| out.light(col, row, o).segments.is_empty()) {
                    return Err(TIGHT);
                }
            }
            for row in 0..out.transoms.len() {
                out.transom(row, col).ok_or(TIGHT)?;
            }
        }
        Ok(out)
    }

    pub(crate) fn columns(&self) -> usize {
        self.mullions.len() + 1
    }

    fn face(&self, k: usize, shift: f64) -> Option<Vec<Segment>> {
        self.mullions[k].centre.iter().map(|s| beside(s, shift)).collect()
    }

    /// The part of `outline` in column `col`, `out` outward of the day.
    fn column(&self, outline: Contour, col: usize, out: f64) -> Option<Contour> {
        let mut contour = outline;
        if col > 0 {
            let reach = self.mullions[col - 1].width / 2.0 - out;
            contour = half(&contour, &self.face(col - 1, reach)?, true)?;
        }
        if col < self.mullions.len() {
            let reach = self.mullions[col].width / 2.0 - out;
            contour = half(&contour, &self.face(col, -reach)?, false)?;
        }
        Some(contour)
    }

    fn slab(&self, top: f64, bottom: f64, out: f64) -> Contour {
        self.curve.window(self.fw - out, &Rect2D { x: -1e5, y: top, width: 2e5, height: bottom - top })
    }

    /// The light of a column and a row, `out` outward of its day line.
    pub(crate) fn light(&self, col: usize, row: usize, out: f64) -> Contour {
        let top = if row == 0 { -1e5 } else { self.transoms[row - 1].1 - out };
        let bottom = self.transoms.get(row).map_or(1e5, |t| t.0 + out);
        if bottom <= top {
            return Contour::default();
        }
        self.column(self.slab(top, bottom, out), col, out).unwrap_or_default()
    }

    /// Mullion `k`, whole from the head to the sill.
    pub(crate) fn mullion(&self, k: usize) -> Option<BentPiece> {
        let reach = self.mullions[k].width / 2.0;
        let day = self.curve.outline(self.fw);
        let (outline, start, end) = strip(&day, &self.face(k, -reach)?, &self.face(k, reach)?)?;
        let length_mm = crossing(&day, &self.mullions[k].centre)?.inside.iter().map(Segment::length).sum();
        Some(BentPiece { outline, start, end, length_mm })
    }

    /// The part of transom `row` in column `col`.
    pub(crate) fn transom(&self, row: usize, col: usize) -> Option<BentPiece> {
        let (top, bottom) = self.transoms[row];
        let outline = self.column(self.slab(top, bottom, 0.0), col, 0.0)?;
        // clockwise: the top face, the right end, the under face, the left end
        let level = |s: &Segment, y: f64| matches!(s, Segment::Line { from, to } if (from[1] - y).abs() < 1e-6 && (to[1] - y).abs() < 1e-6);
        let mut parts = outline.segments.clone();
        let first = (0..parts.len()).find(|&i| level(&parts[i], top) && !level(&parts[(i + parts.len() - 1) % parts.len()], top))?;
        parts.rotate_left(first);
        let upper = parts.iter().take_while(|s| level(s, top)).count();
        let under = parts.iter().position(|s| level(s, bottom))?;
        let after = under + parts[under..].iter().take_while(|s| level(s, bottom)).count();
        let (end, start) = (parts[upper..under].to_vec(), reversed(&parts[after..]));
        if start.is_empty() || end.is_empty() {
            return None;
        }
        let length_mm = outline.bounds().width;
        Some(BentPiece { outline, start, end, length_mm })
    }

    /// The tightest radius of the centre line of mullion `k` and how far its
    /// longest bend one way turns, in degrees; `None` for a straight one.
    pub(crate) fn bend_of(&self, k: usize) -> Option<(f64, f64)> {
        let inside = crossing(&self.curve.outline(self.fw), &self.mullions[k].centre)?.inside;
        let (mut radius, mut turn, mut most) = (f64::MAX, 0.0_f64, 0.0_f64);
        for s in &inside {
            if let Segment::Arc { radius: r, sweep_angle, .. } = s {
                radius = radius.min(*r);
                turn = if turn * sweep_angle > 0.0 { turn + sweep_angle } else { *sweep_angle };
                most = most.max(turn.abs());
            }
        }
        self.mullions[k].bent.then_some((radius, most.to_degrees()))
    }

    /// The centre line of each mullion inside the day, downward.
    pub(crate) fn lines(&self) -> Vec<Contour> {
        let day = self.curve.outline(self.fw);
        self.mullions.iter().map(|m| Contour { segments: crossing(&day, &m.centre).map(|c| c.inside).unwrap_or_default() }).collect()
    }

    /// Whether the side a leaf in `col` would hang on is straight and
    /// upright: hinges need one line.
    pub(crate) fn upright_side(&self, col: usize, right: bool) -> bool {
        let straight = |k: usize| !self.mullions[k].bent && self.mullions[k].centre.iter().all(|s| (s.from()[0] - s.to()[0]).abs() < 0.5);
        match (right, col) {
            (true, c) if c < self.mullions.len() => straight(c),
            (false, c) if c > 0 => straight(c - 1),
            _ => true,
        }
    }

    pub(crate) fn mullions(&self) -> usize {
        self.mullions.len()
    }
}

#[cfg(test)]
mod tests {
    use crate::curved_contour::Segment;
    use crate::curved_timber::{TenonReceiver, TimberRole};
    use crate::geometry::compute_2d_geometry;
    use crate::kozijn::{Kozijn, ShapeType};
    use crate::production::compute_production_data;

    /// A getoogd frame of 1500 x 2000 with a rise of 300 and two mullions.
    fn frame() -> Kozijn {
        let mut k = Kozijn::new("Zweepslag", "K40", 1500.0, 2000.0);
        k.frame.shape.shape_type = ShapeType::Arched;
        k.frame.shape.arch_height = Some(300.0);
        k.add_divider_in_elevation(false, 511.0);
        k.add_divider_in_elevation(false, 989.0);
        // the glass down in a timber rebate, so that the lights fill the day
        k.frame.aansluiting.dorpel = crate::edge::DorpelMake::Hout;
        k
    }

    #[test]
    fn the_mullions_swing_out_both_ways_and_the_lights_follow_them() {
        let mut k = frame();
        let straight = compute_2d_geometry(&k);
        assert_eq!(straight.v_dividers.len(), 2);
        k.set_whiplash(Some(80.0)).unwrap();
        let g = compute_2d_geometry(&k);
        let info = g.inner_arch.as_ref().expect("the zweepslag");
        assert!(info.whiplash && (info.offset_mm - 80.0).abs() < 1e-9);
        let fw = k.frame.frame_width;
        // each mullion: one piece from the sill to the head, an S of four arcs
        let posts: Vec<_> = g.curved_divider_timber.iter().collect();
        assert_eq!(posts.len(), 2);
        for (i, post) in posts.iter().enumerate() {
            assert!(post.vertical && post.source_index == i && post.piece_index == 0);
            let v = &straight.v_dividers[i];
            let b = post.outline.bounds();
            // 80 to the right below, 80 to the left above
            assert!((b.x - (v.x - 80.0)).abs() < 1.0 && (b.x + b.width - (v.x + v.width + 80.0)).abs() < 1.0, "{b:?} round {v:?}");
            assert!((b.y + b.height - (2000.0 - fw)).abs() < 1e-6);
            let arcs = post.outline.segments.iter().filter(|s| matches!(s, Segment::Arc { .. })).count();
            assert_eq!(arcs, 5, "four of the S and the head it ends on");
            // longer than the straight mullion it takes the place of
            let straight_piece = straight.curved_divider_timber.iter().find(|p| p.vertical && p.source_index == i).unwrap();
            assert!(post.net_length_mm > straight_piece.net_length_mm && post.net_length_mm < straight_piece.net_length_mm * 1.1);
            // as wide as the mullion everywhere: its area is its length times its width
            assert!((post.outline.area() / (post.net_length_mm * v.width) - 1.0).abs() < 0.02, "{} against {}", post.outline.area(), post.net_length_mm * v.width);
            let up = post.start.tenon.as_ref().unwrap_or_else(|| panic!("{:?}", post.start.tenon_issue));
            assert!(matches!(up.receiver, TenonReceiver::Frame { role: TimberRole::Arc, .. }), "{:?}", up.receiver);
            let down = post.end.tenon.as_ref().unwrap_or_else(|| panic!("{:?}", post.end.tenon_issue));
            assert!(matches!(down.receiver, TenonReceiver::Frame { role: TimberRole::Bottom, .. }), "{:?}", down.receiver);
        }
        // three lights, glazed; with the mullions they fill the day
        assert_eq!(g.cell_rects.len(), 3);
        assert!(g.cell_rects.iter().all(|c| c.fit.is_some() && c.missing_glass_panes == 0));
        let lights: f64 = g.cell_rects.iter().map(|c| c.fit.as_ref().unwrap().contours.as_ref().unwrap().day.area()).sum();
        let timber: f64 = posts.iter().map(|p| p.outline.area()).sum();
        let day = g.curved_frame.as_ref().unwrap().day.area();
        assert!((lights + timber - day).abs() < 1.0, "{lights} + {timber} against {day}");
        for c in &g.cell_rects {
            let f = c.fit.as_ref().unwrap().contours.as_ref().unwrap();
            assert!(f.day.area() < f.glass.area() && f.glass.area() < f.rebate.area());
        }
        // the middle light is as wide as before: both its sides swing the same way
        let (was, now) = (straight.cell_rects[1].fit.as_ref().unwrap().contours.as_ref().unwrap().day.area(), g.cell_rects[1].fit.as_ref().unwrap().contours.as_ref().unwrap().day.area());
        assert!((was - now).abs() / was < 0.02, "{was} against {now}");
        // on the lists
        let prod = compute_production_data(&k);
        let cuts: Vec<_> = prod.cut_list.iter().filter(|c| c.piece_id.starts_with("K40-TS")).collect();
        assert_eq!(cuts.iter().map(|c| c.piece_id.as_str()).collect::<Vec<_>>(), ["K40-TS1", "K40-TS2"]);
        assert!(cuts.iter().all(|c| c.arc.is_some()));
        assert_eq!(prod.glass_list.len(), 3);
        assert!(prod.divider_joints.iter().all(|j| j.tenon.is_some()));
    }

    #[test]
    fn a_zweepslag_that_cannot_be_made_is_refused() {
        let mut k = frame();
        assert!(k.set_whiplash(Some(5.0)).unwrap_err().contains("ten minste"));
        // so far out that the outer lights close
        assert!(k.set_whiplash(Some(420.0)).unwrap_err().contains("past niet"));
        assert!(k.grid.whiplash.is_none());
        // no mullion, a transom, a straight head: no zweepslag
        let mut bare = Kozijn::new("Kaal", "K41", 1500.0, 2000.0);
        bare.frame.shape.shape_type = ShapeType::Arched;
        bare.frame.shape.arch_height = Some(300.0);
        assert!(bare.set_whiplash(Some(80.0)).unwrap_err().contains("tussenstijl"));
        // a bend tighter than twice the width of the mullion
        assert!(k.set_mullion_path(0, &[[0.0, 0.0], [0.0, 0.45], [60.0, 0.5], [0.0, 0.55], [0.0, 1.0]]).unwrap_err().contains("krap"));
        assert!(k.set_mullion_path(7, &[[0.0, 0.0], [30.0, 0.5], [0.0, 1.0]]).unwrap_err().contains("bestaat niet"));
        // saved and read again; taken away, the mullions are straight again
        k.set_whiplash(Some(80.0)).unwrap();
        let json = serde_json::to_value(&k).unwrap();
        assert_eq!(json["grid"]["whiplash"], 80.0);
        let again: Kozijn = serde_json::from_value(json).unwrap();
        assert!(compute_2d_geometry(&again).inner_arch.is_some_and(|a| a.whiplash));
        assert!(serde_json::to_value(frame()).unwrap()["grid"].get("whiplash").is_none());
        k.set_whiplash(None).unwrap();
        assert!(compute_2d_geometry(&k).inner_arch.is_none());
    }

    #[test]
    fn the_zweepslag_goes_to_the_exports() {
        let mut k = frame();
        let plain = k.clone();
        k.set_whiplash(Some(80.0)).unwrap();
        let parts = crate::export::outline::parts(&k).unwrap();
        assert_eq!(parts.iter().filter(|p| p.role == "Divider").count(), 2);
        assert_eq!(parts.iter().filter(|p| p.role == "Glazing").count(), 3);
        let dir = std::env::temp_dir().join(format!("ofs-zweepslag-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let with = crate::export::ifc::generate_ifc(&k, dir.join("a.ifc").to_str().unwrap());
        let without = crate::export::ifc::generate_ifc(&plain, dir.join("b.ifc").to_str().unwrap());
        assert_eq!(with.is_ok(), without.is_ok(), "{with:?} against {without:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The lights, the mullions and the transoms fill the day exactly.
    fn fills_the_day(k: &Kozijn) -> crate::geometry::KozijnGeometry2D {
        let g = compute_2d_geometry(k);
        assert_eq!(g.mullion_issue, None);
        let lights: f64 = g.cell_rects.iter().map(|c| c.opening_contour.as_ref().unwrap().area()).sum();
        let timber: f64 = g.curved_divider_timber.iter().map(|p| p.outline.area()).sum();
        let day = g.curved_frame.as_ref().unwrap().day.area();
        assert!((lights + timber - day).abs() < 1.0, "{lights} + {timber} against {day}");
        for p in &g.curved_divider_timber {
            for end in [&p.start, &p.end] {
                assert!(end.tenon.is_some(), "{} {} {}: {:?}", p.vertical, p.source_index, p.piece_index, end.tenon_issue);
            }
        }
        g
    }

    #[test]
    fn a_zweepslag_goes_with_transoms_that_are_cut_between_the_mullions() {
        let mut k = frame();
        k.add_divider_in_elevation(true, 1300.0);
        k.set_whiplash(Some(80.0)).unwrap();
        let g = fills_the_day(&k);
        assert_eq!(g.cell_rects.len(), 6);
        assert!(g.cell_rects.iter().all(|c| c.fit.is_some() && c.missing_glass_panes == 0));
        let rails: Vec<_> = g.curved_divider_timber.iter().filter(|p| !p.vertical).collect();
        assert_eq!(rails.len(), 3);
        // the middle one stands between two bent faces, the outer ones on a jamb
        assert!(matches!(rails[1].start.segments[0], Segment::Arc { .. }) && matches!(rails[1].end.segments[0], Segment::Arc { .. }));
        assert!(matches!(rails[0].start.segments[0], Segment::Line { .. }));
        assert!(matches!(rails[1].start.tenon.as_ref().unwrap().receiver, TenonReceiver::Divider { vertical: true, source_index: 0, .. }));
        assert!(matches!(rails[0].start.tenon.as_ref().unwrap().receiver, TenonReceiver::Frame { role: TimberRole::Left, .. }));
        // the mullions run through
        assert_eq!(g.curved_divider_timber.iter().filter(|p| p.vertical).count(), 2);
        let prod = compute_production_data(&k);
        assert_eq!(prod.glass_list.iter().map(|p| p.quantity).sum::<u32>(), 6);
    }

    #[test]
    fn a_drawn_mullion_follows_its_points_in_a_rectangular_kozijn_and_can_go_back() {
        let mut k = Kozijn::new("Getekend", "K43", 1500.0, 2000.0);
        k.add_divider_in_elevation(false, 750.0);
        k.add_divider_in_elevation(true, 1300.0);
        let points = [[0.0, 0.0], [90.0, 0.3], [-40.0, 0.7], [10.0, 1.0]];
        k.set_mullion_path(0, &points).unwrap();
        assert_eq!(k.frame.shape.shape_type, ShapeType::Polygon);
        let g = fills_the_day(&k);
        let straight = 750.0;
        // the line passes each point the user gave
        let (top, sill) = (k.frame.frame_width, 2000.0 - k.frame.frame_width);
        for [dx, share] in points {
            let p = [straight + dx, top + share * (sill - top)];
            let near = g.mullion_lines[0].segments.iter().flat_map(|s| (0..=200).map(move |i| s.point(i as f64 / 200.0)))
                .map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::MAX, f64::min);
            assert!(near < 5.0, "{p:?} at {near}");
        }
        let post = g.curved_divider_timber.iter().find(|p| p.vertical).unwrap();
        assert!(post.arc.is_some() && post.net_length_mm > sill - top);
        // the kozijn grows and the line with it
        k.resize(1800.0, 2400.0);
        assert_eq!(k.frame.shape.polygon_points.as_ref().unwrap()[2], [1800.0, 2400.0]);
        fills_the_day(&k);
        // saved and read again
        let again: Kozijn = serde_json::from_str(&serde_json::to_string(&k).unwrap()).unwrap();
        fills_the_day(&again);
        // straight again: an ordinary rectangular kozijn
        k.set_mullion_path(0, &[]).unwrap();
        assert_eq!(k.frame.shape.shape_type, ShapeType::Rectangular);
        assert!(compute_2d_geometry(&k).curved_frame.is_none());
        assert!(serde_json::to_value(&k).unwrap()["grid"]["columns"][1].get("path").is_none());
    }

    #[test]
    fn the_hinge_side_of_the_drawing_decides_beside_a_bent_mullion() {
        use crate::kozijn::{OpeningDirection, PanelType};
        let mut k = frame();
        k.add_divider_in_elevation(true, 1300.0);
        k.set_whiplash(Some(80.0)).unwrap();
        // the outer lights: the jamb is left of the first and right of the last
        let last = k.grid.columns.len() - 1;
        for (cell, jamb, bent) in [(0, "left", "right"), (last, "right", "left")] {
            k.change_cell_opening(cell, PanelType::Turn, Some(OpeningDirection::Inward)).unwrap();
            for (side, hangs) in [(jamb, true), (bent, false)] {
                k.studio = serde_json::json!({ "cells": { cell.to_string(): { "hinge": side } } });
                assert_eq!(compute_2d_geometry(&k).cell_rects[cell].fit.is_some(), hangs, "{cell} {side}");
            }
        }
    }

    #[test]
    fn a_window_opens_beside_a_bent_mullion_when_it_hangs_on_its_straight_side() {
        use crate::kozijn::{OpeningDirection, PanelType};
        let mut k = frame();
        k.add_divider_in_elevation(true, 1300.0);
        k.set_whiplash(Some(80.0)).unwrap();
        // the outer light hangs on the jamb
        k.change_cell_opening(0, PanelType::Turn, Some(OpeningDirection::Left)).unwrap();
        let g = compute_2d_geometry(&k);
        let leaf = g.cell_rects[0].fit.as_ref().expect("a leaf").contours.as_ref().unwrap();
        let (outer, seat) = (leaf.sash_outer.as_ref().unwrap(), leaf.sash_seat.as_ref().unwrap());
        assert!(leaf.glass.area() < leaf.rebate.area() && leaf.day.area() < outer.area() && outer.area() < seat.area());
        // the pieces fill the ring between the outside of the leaf and its day
        let wood: f64 = leaf.sash_timber.iter().map(|p| p.outline.area()).sum();
        assert!((wood - (outer.area() - leaf.day.area())).abs() < 1.0, "{wood} against {}", outer.area() - leaf.day.area());
        assert!(leaf.sash_timber.iter().all(|p| p.net_length_mm > 1.0));
        // not on the S: hinges need one line
        k.change_cell_opening(0, PanelType::Turn, Some(OpeningDirection::Right)).unwrap();
        let g = compute_2d_geometry(&k);
        assert!(g.cell_rects[0].fit.is_none() && g.cell_rects[0].missing_glass_panes > 0);
        // from its head or its sill it opens between two bent mullions too
        k.change_cell_opening(0, PanelType::FixedGlass, None).unwrap();
        k.change_cell_opening(4, PanelType::Tilt, None).unwrap();
        let g = compute_2d_geometry(&k);
        let leaf = g.cell_rects[4].fit.as_ref().unwrap().contours.as_ref().unwrap();
        let wood: f64 = leaf.sash_timber.iter().map(|p| p.outline.area()).sum();
        assert!((wood - (leaf.sash_outer.as_ref().unwrap().area() - leaf.day.area())).abs() < 1.0);
    }
}
