//! Zweepslag (#17): the mullions of an arched frame as an S, from the sill
//! to the head. The S is two arcs of a circle that run into each other
//! halfway up: the lower one bends to the right, the upper one to the left,
//! each by the same amount (the uitslag) off the straight line.
//!
//! Because the S is made of arcs, every line that runs along it (the faces
//! of the mullion, the day line, the rebate, the glass) is two arcs about
//! the same two centres with another radius. An outline is given by one
//! number: how far it lies outward of the day line, into the timber.

use crate::curved_contour::{Contour, FrameCurve, Segment};
use crate::geometry::Rect2D;
use crate::glazing_fit::GlazingFit;
use crate::kozijn::{Kozijn, ShapeType};
use std::f64::consts::{PI, TAU};

type Point = [f64; 2];

/// The least a light measures across, and the least uitslag, in mm.
const MIN_MM: f64 = 40.0;
pub const MIN_AMPLITUDE_MM: f64 = 10.0;

#[derive(Debug, Clone)]
struct Bend {
    /// The centres of the lower and the upper arc, and their radius.
    lower: Point,
    upper: Point,
    radius: f64,
}

#[derive(Debug, Clone)]
pub(crate) struct Whiplash {
    pub amplitude: f64,
    /// The face width of the mullions.
    pub width: f64,
    bends: Vec<Bend>,
    /// The head: its centre and the radius of its day line.
    head: Point,
    head_radius: f64,
    /// The day lines of the jambs and the sill.
    left: f64,
    right: f64,
    sill: f64,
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

fn line(from: Point, to: Point) -> Segment {
    Segment::Line { from, to }
}

impl Whiplash {
    /// The zweepslag of `kozijn`, where it asks for one and it can be made:
    /// an arched timber frame with upright jambs, mullions and no transom,
    /// and room for the S beside each mullion.
    pub(crate) fn new(kozijn: &Kozijn, curve: &FrameCurve, mullions: &[Rect2D]) -> Option<Self> {
        let amplitude = kozijn.grid.whiplash.filter(|a| a.is_finite() && *a >= MIN_AMPLITUDE_MM)?;
        if kozijn.grid.inner_arch_offset.is_some()
            || kozijn.grid.sub_arches
            || kozijn.frame.shape.shape_type != ShapeType::Arched
            || kozijn.layout.is_some()
            || kozijn.frame.material.is_profile_system()
            || kozijn.grid.rows.len() != 1
            || mullions.is_empty()
        {
            return None;
        }
        let FrameCurve::Arch { center, radius, width: outer_width, bottom, slopes, .. } = curve else { return None };
        if slopes.iter().any(|s| s.abs() > 1e-9) {
            return None;
        }
        let fw = kozijn.frame.frame_width;
        let width = mullions[0].width;
        let (head_radius, sill) = (radius - fw, bottom - fw);
        let mut whip = Self { amplitude, width, bends: Vec::new(), head: *center, head_radius, left: fw, right: outer_width - fw, sill };
        let mut before = fw;
        for (i, m) in mullions.iter().enumerate() {
            if (m.width - width).abs() > 1e-6 {
                return None;
            }
            let x = m.x + m.width / 2.0;
            let top = whip.head_at(x, 0.0)?;
            // each arc spans half the height and stands the uitslag off its chord
            let chord = (sill - top) / 2.0;
            if chord < 4.0 * MIN_MM || amplitude > chord / 2.0 {
                return None;
            }
            let bend_radius = (chord * chord / 4.0 + amplitude * amplitude) / (2.0 * amplitude);
            if bend_radius < 2.0 * width {
                return None;
            }
            let mid = (top + sill) / 2.0;
            whip.bends.push(Bend {
                lower: [x - (bend_radius - amplitude), mid + chord / 2.0],
                upper: [x + (bend_radius - amplitude), mid - chord / 2.0],
                radius: bend_radius,
            });
            // a light is left on both sides where the S swings out
            let after = mullions.get(i + 1).map_or(outer_width - fw, |next| next.x);
            if m.x - amplitude - before < MIN_MM || after - (m.x + m.width + amplitude) < MIN_MM {
                return None;
            }
            before = m.x + m.width;
        }
        // every outline the lights and the pieces need must close
        for col in 0..=mullions.len() {
            if whip.light(col, 0.0).segments.is_empty() {
                return None;
            }
        }
        (0..mullions.len()).all(|k| whip.piece(k).is_some()).then_some(whip)
    }

    /// The level of the head at `x`, `out` outward of its day line.
    fn head_at(&self, x: f64, out: f64) -> Option<f64> {
        let (r, dx) = (self.head_radius + out, x - self.head[0]);
        (r >= dx.abs() - 1e-6).then(|| self.head[1] - (r * r - dx * dx).max(0.0).sqrt())
    }

    /// A line along mullion `k`, `shift` to the right of its centre line, from
    /// the level `floor` up to the head `out` outward of its day line: where
    /// it starts, where its two arcs meet, where it ends, and both radii.
    fn run(&self, k: usize, shift: f64, floor: f64, out: f64) -> Option<(Point, Point, Point, f64, f64)> {
        let bend = &self.bends[k];
        let (low, high) = (bend.radius + shift, bend.radius - shift);
        if low < 1.0 || high < 1.0 {
            return None;
        }
        // the lower arc is the right side of its circle
        let dy = floor - bend.lower[1];
        if dy.abs() >= low {
            return None;
        }
        let foot = [bend.lower[0] + (low * low - dy * dy).sqrt(), floor];
        // both arcs pass the line through the two centres
        let between = [bend.upper[0] - bend.lower[0], bend.upper[1] - bend.lower[1]];
        let span = between[0].hypot(between[1]);
        let joint = [bend.lower[0] + between[0] / span * low, bend.lower[1] + between[1] / span * low];
        // the upper arc meets the head where their circles cross, on its left side
        let head_radius = self.head_radius + out;
        let (dx, dy) = (self.head[0] - bend.upper[0], self.head[1] - bend.upper[1]);
        let apart = dx.hypot(dy);
        if apart < 1e-9 || apart > high + head_radius || apart < (high - head_radius).abs() {
            return None;
        }
        let along = (high * high - head_radius * head_radius + apart * apart) / (2.0 * apart);
        let across = (high * high - along * along).max(0.0).sqrt();
        let base = [bend.upper[0] + dx / apart * along, bend.upper[1] + dy / apart * along];
        let crossings = [
            [base[0] - dy / apart * across, base[1] + dx / apart * across],
            [base[0] + dy / apart * across, base[1] - dx / apart * across],
        ];
        let top = crossings.into_iter().filter(|p| p[0] <= bend.upper[0]).min_by(|a, b| a[1].total_cmp(&b[1]))?;
        (top[1] < joint[1] && joint[1] < foot[1]).then_some((foot, joint, top, low, high))
    }

    /// The same line as segments, upward or downward.
    fn face(&self, k: usize, shift: f64, floor: f64, out: f64, upward: bool) -> Option<Vec<Segment>> {
        let (foot, joint, top, low, high) = self.run(k, shift, floor, out)?;
        let bend = &self.bends[k];
        Some(if upward {
            vec![arc(bend.lower, low, foot, joint), arc(bend.upper, high, joint, top)]
        } else {
            vec![arc(bend.upper, high, top, joint), arc(bend.lower, low, joint, foot)]
        })
    }

    /// The light of column `col`, `out` outward of its day line: under the
    /// head, on the sill, between a jamb or the face of a mullion on each side.
    pub(crate) fn light(&self, col: usize, out: f64) -> Contour {
        let floor = self.sill + out;
        let reach = self.width / 2.0 - out;
        let side = |jamb: f64| self.head_at(jamb, out).map(|top| ([jamb, top], [jamb, floor]));
        // the right side, downward
        let right = if col == self.bends.len() {
            side(self.right + out).map(|(top, foot)| vec![line(top, foot)])
        } else {
            self.face(col, -reach, floor, out, false)
        };
        // the left side, upward
        let left = if col == 0 {
            side(self.left - out).map(|(top, foot)| vec![line(foot, top)])
        } else {
            self.face(col - 1, reach, floor, out, true)
        };
        let (Some(right), Some(left)) = (right, left) else { return Contour::default() };
        let (top_left, top_right) = (left[left.len() - 1].to(), right[0].from());
        let (foot_right, foot_left) = (right[right.len() - 1].to(), left[0].from());
        if top_right[0] - top_left[0] < 1.0 || foot_right[0] - foot_left[0] < 1.0 {
            return Contour::default();
        }
        let mut segments = vec![arc(self.head, self.head_radius + out, top_left, top_right)];
        segments.extend(right);
        segments.push(line(foot_right, foot_left));
        segments.extend(left);
        Contour { segments: segments.into_iter().filter(|s| s.length() > 1e-9).collect() }
    }

    /// Mullion `k` as a piece of timber: its outline, the faces it meets the
    /// head and the sill with (each from left to right), and its length along
    /// its centre line.
    pub(crate) fn piece(&self, k: usize) -> Option<(Contour, Segment, Segment, f64)> {
        let half = self.width / 2.0;
        let left = self.face(k, -half, self.sill, 0.0, true)?;
        let right = self.face(k, half, self.sill, 0.0, false)?;
        let top = arc(self.head, self.head_radius, left[left.len() - 1].to(), right[0].from());
        let bottom = line(left[0].from(), right[right.len() - 1].to());
        let mut segments = left;
        segments.push(top.clone());
        segments.extend(right);
        segments.push(line(bottom.to(), bottom.from()));
        let (foot, joint, head, ..) = self.run(k, 0.0, self.sill, 0.0)?;
        let bend = &self.bends[k];
        let length = arc(bend.lower, bend.radius, foot, joint).length() + arc(bend.upper, bend.radius, joint, head).length();
        Some((Contour { segments }, top, bottom, length))
    }

    /// The radius of the centre line of mullion `k`, and how far each of its
    /// two arcs turns, in degrees.
    pub(crate) fn bend_of(&self, k: usize) -> (f64, f64) {
        let bend = &self.bends[k];
        let chord = (bend.upper[1] - bend.lower[1]).abs();
        (bend.radius, 2.0 * (chord / 2.0 / bend.radius).min(1.0).asin().to_degrees())
    }

    pub(crate) fn mullions(&self) -> usize {
        self.bends.len()
    }

    pub(crate) fn light_fit(&self, col: usize, fit: &mut GlazingFit) -> bool {
        super::sub_arches::fit_outline(fit, |out| self.light(col, out))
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
        let mut crossed = frame();
        crossed.add_divider_in_elevation(true, 1200.0);
        assert!(crossed.set_whiplash(Some(80.0)).unwrap_err().contains("tussendorpel"));
        let mut square = Kozijn::new("Recht", "K42", 1500.0, 2000.0);
        square.add_divider_in_elevation(false, 750.0);
        assert!(square.set_whiplash(Some(80.0)).unwrap_err().contains("getoogd"));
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
}
