//! The timber sill as the trade makes it today: it falls 10 degrees to the
//! outside over the whole of its rebate, steps up 17 and is flat on the
//! inside. There is no timber in front of what stands on that flat: glass that
//! is put in from the inside, or a window that opens inward, closes on an
//! aluminium profile that is screwed onto it and drains over the shoulder.
//! Glass that is put in from the outside gets an aluminium bead that covers
//! the sill as well.
//!
//! Local coordinates of the section: x from the wall side up, y from the
//! outside face inward, as in `connection_section`.

use crate::edge::{DorpelMake, PartKind};
use crate::geometry::{CellRect, Rect2D};
use crate::kozijn::{Cell, Kozijn, Material, PanelType, ShapeType};
use crate::layout::Vakvulling;
use serde::{Deserialize, Serialize};

/// How far glass, its rebate and its day lie higher than in a sill with a rebate.
pub const GLASS_RAISE: f64 = 17.0;
/// The foot of an inward sash above the flat of the sill: over the foot of the profile.
pub const SASH_CLEAR: f64 = 5.0;
/// The shoulder of the sill lies this far behind the stop of the jambs.
const SET_BACK: f64 = 10.0;
const OUTSIDE_STOP: f64 = 47.0;
/// Free at each end of a profile, for the expansion of the aluminium.
const END_ROOM: f64 = 3.0;
/// A lower tussendorpel has no timber left between its fall and the rebate under it.
const LEAST_RAIL: f64 = 66.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SillPartKind {
    /// Carries the outside sealant of glass that is put in from the inside.
    Glazing,
    /// The outside stop of an inward window, with its gutter and its rubber.
    Stop,
    /// Bead and sill cover in one, for glass that is put in from the outside.
    OutsideBead,
    /// The loose cover over the fall of the sill.
    Cover,
}

impl SillPartKind {
    pub fn label_nl(self) -> &'static str {
        match self {
            Self::Glazing => "Beglazingsprofiel",
            Self::Stop => "Aanslagprofiel",
            Self::OutsideBead => "Glaslat met dorpelafdekking",
            Self::Cover => "Dorpelafdekker",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SillPart {
    pub kind: SillPartKind,
    pub cell_index: usize,
    /// Where it starts in the elevation, and its length.
    pub x: f64,
    pub length_mm: f64,
    pub outline: Vec<[f64; 2]>,
}

impl SillPart {
    /// Its size through the wall and its height.
    pub fn size(&self) -> [f64; 2] {
        [1, 0].map(|i| {
            let of = || self.outline.iter().map(|p| p[i]);
            of().fold(f64::NEG_INFINITY, f64::max) - of().fold(f64::INFINITY, f64::min)
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimberSill {
    /// How deep the sill is on the outside: the sponningbreedte a cover is ordered by.
    pub shoulder: f64,
    /// The stop of the jambs beside it.
    pub jamb_stop: f64,
    pub outline: Vec<[f64; 2]>,
    pub parts: Vec<SillPart>,
}

/// A tussendorpel with the same fall, step and flat as the sill, under the
/// lights that stand on it. Below it is a head like any other.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimberRail {
    /// Which of the horizontal dividers it is.
    pub index: usize,
    pub rect: Rect2D,
    /// Its section over its whole height, with the profiles on it.
    pub section: TimberSill,
}

impl TimberRail {
    /// The tussendorpels of this kozijn that are made this way, before anything
    /// is fitted on them.
    pub(crate) fn of(kozijn: &Kozijn, dividers: &[Rect2D], cells: &[CellRect], aligned: bool) -> Vec<Self> {
        let Some(jamb_stop) = usable(kozijn) else { return Vec::new() };
        dividers
            .iter()
            .enumerate()
            .filter(|(index, rect)| {
                let division = kozijn.layout.is_none().then(|| kozijn.grid.rows.get(index + 1)).flatten();
                // a section of the user's own or of another depth stays as it is drawn
                let usual = division.is_none_or(|d| {
                    d.divider_profile.as_ref().is_none_or(|p| !kozijn.frame.member_profiles.contains_key(&p.id))
                        && d.divider_depth.is_none_or(|v| (v - kozijn.frame.frame_depth).abs() < 1e-6)
                });
                let mut above = cells.iter().filter(|c| stands_on(&c.rect, rect)).peekable();
                usual && rect.height >= LEAST_RAIL && above.peek().is_some()
                    && above.all(|c| fill(c, kozijn.cells.get(c.cell_index).filter(|_| aligned)).is_some())
            })
            .map(|(index, rect)| Self { index, rect: rect.clone(), section: TimberSill { shoulder: 0.0, jamb_stop, outline: vec![], parts: vec![] } })
            .collect()
    }

    pub(crate) fn carries(&self, cell: &Rect2D) -> bool {
        stands_on(cell, &self.rect)
    }

    pub(crate) fn finish(mut self, kozijn: &Kozijn, feet: Vec<(usize, Rect2D, Foot)>) -> Self {
        let (height, depth) = (self.rect.height, kozijn.frame.frame_depth);
        self.section = self.section.fitted(height, depth, false, feet);
        // no waterhol of a sill under it: that side is the head of the light below
        self.section.outline.truncate(7);
        self.section.outline.push([0.0, depth]);
        self
    }
}

/// Where a cell really meets the timber under it. Beside a bent tussenstijl or in
/// a slanting frame that is another length than its box; the light round a
/// hoefijzer comes down on either side of it.
pub(crate) fn where_it_stands(cell: &CellRect) -> Vec<Rect2D> {
    let bottom = cell.rect.y + cell.rect.height;
    let mut spans: Vec<[f64; 2]> = cell.opening_contour.iter().flat_map(|c| &c.segments).filter_map(|s| match s {
        crate::curved_contour::Segment::Line { from, to } if [from, to].iter().all(|p| (p[1] - bottom).abs() < 1e-3) => {
            Some([from[0].min(to[0]), from[0].max(to[0])])
        }
        _ => None,
    }).filter(|s| s[1] - s[0] > 1e-3).collect();
    spans.sort_by(|a, b| a[0].total_cmp(&b[0]));
    spans.dedup_by(|next, last| {
        let joined = next[0] - last[1] < 1e-3;
        if joined {
            last[1] = last[1].max(next[1]);
        }
        joined
    });
    if spans.is_empty() {
        return vec![cell.rect.clone()];
    }
    spans.into_iter().map(|[x, end]| Rect2D { x, width: end - x, ..cell.rect.clone() }).collect()
}

fn stands_on(cell: &Rect2D, rail: &Rect2D) -> bool {
    (cell.y + cell.height - rail.y).abs() < 1e-3 && cell.x < rail.x + rail.width - 1e-3 && cell.x + cell.width > rail.x + 1e-3
}

/// What a profile is called in the lists and in the model.
pub fn piece_id(mark: &str, index: usize) -> String {
    format!("{mark}-DP{}", index + 1)
}

/// The profiles on the sill and on the tussendorpels.
pub fn all_parts(geometry: &crate::geometry::KozijnGeometry2D) -> impl Iterator<Item = &SillPart> {
    geometry.timber_sill.iter().chain(geometry.timber_rails.iter().map(|r| &r.section)).flat_map(|s| &s.parts)
}

/// The stop of the jambs, where the frame is of the usual timber and asks for
/// stepped members.
fn usable(kozijn: &Kozijn) -> Option<f64> {
    let f = &kozijn.frame;
    if f.aansluiting.dorpel != DorpelMake::Aluminium
        || !matches!(f.material, Material::Wood(_))
        || f.perimeter_stop.is_some()
        || !matches!(f.shape.shape_type, ShapeType::Rectangular | ShapeType::Arched | ShapeType::Trapezoid | ShapeType::ArchedTrapezoid)
        || kozijn.studio_door() || kozijn.provix_door_study() || kozijn.interior_threshold().is_some() || kozijn.berdu_open_base()
    {
        return None;
    }
    f.usual_sill_stop()
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Fill {
    Glass,
    Panel,
    Window { overlap: bool },
}

/// What the sill can carry: fixed glass, a panel or a window on hinges. A door has a
/// threshold, what slides has a track.
fn fill(cr: &CellRect, cell: Option<&Cell>) -> Option<Fill> {
    match &cr.vulling {
        Some(Vakvulling::Glas { .. }) => Some(Fill::Glass),
        Some(Vakvulling::Paneel { .. }) => Some(Fill::Panel),
        Some(Vakvulling::Raam { open_type, .. }) => (!matches!(open_type.as_str(), "schuif" | "hefschuif" | "taats" | "tuimel" | "verticaalschuif"))
            .then_some(Fill::Window { overlap: true }),
        Some(_) => None,
        None => match cell.map_or(PanelType::FixedGlass, |c| c.panel_type) {
            PanelType::FixedGlass => Some(Fill::Glass),
            PanelType::Panel => Some(Fill::Panel),
            PanelType::Turn | PanelType::TurnTilt | PanelType::TopHung => Some(Fill::Window { overlap: true }),
            PanelType::BottomHung => Some(Fill::Window { overlap: false }),
            _ => None,
        },
    }
}

fn mm(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Of what stands on the sill, once its fit is known.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Foot {
    Glass { thickness: f64, outside: bool },
    Window { outward: bool },
}

impl TimberSill {
    /// The sill of this kozijn before anything is fitted on it; `None` where it
    /// is made another way.
    pub(crate) fn of(kozijn: &Kozijn, cells: &[CellRect], aligned: bool) -> Option<Self> {
        let f = &kozijn.frame;
        // a section of the user's own, or one that is not the usual sill, stays as it is drawn
        let jamb_stop = usable(kozijn)?;
        if f.bottom_material.as_ref().is_some_and(|m| !matches!(m, Material::Wood(_)))
            || f.sill.as_ref().is_some_and(|s| s.sill_type != crate::sill::SillType::Wood)
            || f.edges.get(3).is_some_and(|e| e.dts_article.is_some())
        {
            return None;
        }
        let bottom = f.outer_height - f.frame_width;
        let mut low = cells.iter().filter(|c| at_bottom(&c.rect, bottom)).peekable();
        low.peek()?;
        if !low.all(|c| fill(c, kozijn.cells.get(c.cell_index).filter(|_| aligned)).is_some()) {
            return None;
        }
        Some(Self { shoulder: 0.0, jamb_stop, outline: vec![], parts: vec![] })
    }

    /// A panel stands on it with its own profile, as glass does.
    pub(crate) fn panel(cr: &CellRect, cell: Option<&Cell>) -> Option<Foot> {
        (fill(cr, cell) == Some(Fill::Panel)).then_some(Foot::Glass { thickness: 0.0, outside: false })
    }

    /// The height of the upright outside face, under the slope.
    pub(crate) fn face(&self) -> f64 {
        self.outline.iter().filter(|p| p[1] == 0.0).map(|p| p[0]).fold(0.0, f64::max)
    }

    /// How far the window opening of a cell moves up for what stands in it.
    pub(crate) fn raise(cr: &CellRect, cell: Option<&Cell>, foot: &Foot, overlap: f64) -> f64 {
        match (fill(cr, cell), foot) {
            (Some(Fill::Glass), Foot::Glass { outside: false, .. }) => GLASS_RAISE,
            (Some(Fill::Window { overlap: laps }), Foot::Window { outward: false }) => SASH_CLEAR + if laps { overlap } else { 0.0 },
            _ => 0.0,
        }
    }

    /// The section and its profiles, for the cells that stand on it.
    pub(crate) fn finish(self, kozijn: &Kozijn, feet: Vec<(usize, Rect2D, Foot)>) -> Self {
        let f = &kozijn.frame;
        let covered = f.edges.get(3).is_some_and(|e| e.parts.iter().any(|p| p.kind == PartKind::Dorpelafdekker));
        self.fitted(f.frame_width, f.frame_depth, covered, feet)
    }

    fn fitted(mut self, width: f64, depth: f64, covered: bool, feet: Vec<(usize, Rect2D, Foot)>) -> Self {
        let from_outside = feet.iter().any(|(_, _, foot)| matches!(foot, Foot::Glass { outside: true, .. } | Foot::Window { outward: true }));
        self.shoulder = if from_outside { depth - OUTSIDE_STOP } else { self.jamb_stop + SET_BACK };
        self.outline = outline(width, depth, self.shoulder);
        for (cell_index, rect, foot) in feet {
            let mut add = |kind, points: Vec<[f64; 2]>| self.parts.push(SillPart {
                kind,
                cell_index,
                x: rect.x + END_ROOM,
                length_mm: mm((rect.width - 2.0 * END_ROOM).max(0.0)),
                outline: points.into_iter().map(|p| p.map(mm)).collect(),
            });
            let (s, k) = (self.jamb_stop, self.shoulder);
            match foot {
                Foot::Glass { thickness, outside: true } => add(SillPartKind::OutsideBead, outside_bead(width, k, k - 4.0 - thickness)),
                Foot::Glass { .. } => add(SillPartKind::Glazing, glazing(width, s, k)),
                Foot::Window { outward: false } => add(SillPartKind::Stop, stop(width, s, k)),
                Foot::Window { outward: true } => continue,
            }
            if covered && !matches!(foot, Foot::Glass { outside: true, .. }) {
                add(SillPartKind::Cover, cover(width, k));
            }
        }
        self
    }
}

fn at_bottom(rect: &Rect2D, bottom: f64) -> bool {
    (rect.y + rect.height - bottom).abs() < 1e-3
}

fn fall() -> f64 {
    10f64.to_radians().tan()
}

/// The timber: the fall, the step, the flat, and the waterhol under the nose.
pub(crate) fn outline(width: f64, depth: f64, shoulder: f64) -> Vec<[f64; 2]> {
    let floor = width - 17.0;
    let nose = mm(floor - fall() * (shoulder - 3.0));
    vec![
        [0.0, 0.0], [nose - 3.0, 0.0], [nose, 3.0], [floor, shoulder], [width, shoulder],
        [width, depth - 3.0], [width - 3.0, depth], [0.0, depth], [0.0, 67.0], [12.0, 67.0], [12.0, 20.4], [0.0, 16.0],
    ]
}

/// An upright in line with the stop of the jambs, a foot on the flat and a leg
/// down over the shoulder.
fn glazing(w: f64, s: f64, k: f64) -> Vec<[f64; 2]> {
    vec![
        [w - 5.0, s - 2.0], [w + 15.0, s - 2.0], [w + 17.0, s], [w + 2.0, s], [w + 2.0, k + 7.0], [w, k + 7.0],
        [w, k], [w - 6.0, k], [w - 6.0, k - 1.8], [w, k - 1.8], [w, s], [w - 5.0, s],
    ]
}

/// The gutter in front of the sash: its high side carries the rubber against
/// the outside of the sash, its low side is the stop of the draught strip.
fn stop(w: f64, s: f64, k: f64) -> Vec<[f64; 2]> {
    let front = s - 14.0;
    vec![
        [w - 5.0, front - 1.8], [w + 29.0, front - 1.8], [w + 29.0, front], [w + 1.8, front], [w + 1.8, s - 1.8], [w + 16.0, s - 1.8],
        [w + 16.0, s], [w + 1.8, s], [w + 1.8, k + 7.0], [w, k + 7.0], [w, k], [w - 9.0, k], [w - 9.0, k - 1.8], [w, k - 1.8],
        [w, front], [w - 5.0, front],
    ]
}

/// A sheet over the fall, clear of it, with its drip in front of the nose: from
/// `top` down along `back`, and out.
fn sheet(w: f64, k: f64, top: f64, back: f64, nose: f64) -> Vec<[f64; 2]> {
    const T: f64 = 1.5;
    let low = |y: f64| w - 17.0 - fall() * (k - y) + 5.0;
    vec![
        [top, back], [top, back - T], [low(back - T) + T, back - T], [low(nose) + T, nose], [low(nose) - 14.0, nose], [low(nose) - 14.0, nose + T],
        [low(nose + T), nose + T], [low(back), back],
    ]
}

fn cover(w: f64, k: f64) -> Vec<[f64; 2]> {
    sheet(w, k, w - 1.5, k - 5.0, -8.0)
}

fn outside_bead(w: f64, k: f64, glass: f64) -> Vec<[f64; 2]> {
    sheet(w, k, w, glass - 3.0, -8.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::compute_2d_geometry;
    use crate::kozijn::OpeningDirection;
    use crate::production::compute_production_data;

    fn with(kind: PanelType, direction: Option<OpeningDirection>) -> Kozijn {
        let mut k = Kozijn::new("Dorpel", "D1", 1200.0, 1500.0);
        k.cells[0].panel_type = kind;
        k.cells[0].opening_direction = direction;
        k
    }

    fn kinds(k: &Kozijn) -> Vec<SillPartKind> {
        compute_2d_geometry(k).timber_sill.map_or_else(Vec::new, |s| s.parts.iter().map(|p| p.kind).collect())
    }

    #[test]
    fn the_sill_falls_ten_degrees_steps_up_seventeen_and_is_flat_inside() {
        let o = outline(67.0, 114.0, 73.0);
        let [low, high] = [o[2], o[3]];
        assert!(((high[0] - low[0]) / (high[1] - low[1]) - 10f64.to_radians().tan()).abs() < 1e-3, "{o:?}");
        assert_eq!((o[4][0] - o[3][0], o[4][1], o[5][0]), (17.0, 73.0, 67.0));
        assert!(low[0] - 12.0 > 20.0, "timber enough over the waterhol");
    }

    /// Glass on the flat of the sill is 17 shorter than in a rebate all round,
    /// and no less wide; its profile is 3 clear of the jambs.
    #[test]
    fn fixed_glass_stands_on_the_flat_against_an_aluminium_profile() {
        let mut k = with(PanelType::FixedGlass, None);
        let now = compute_production_data(&k);
        let sill = compute_2d_geometry(&k).timber_sill.unwrap();
        assert_eq!((sill.shoulder, sill.parts[0].kind), (73.0, SillPartKind::Glazing));
        assert_eq!((sill.parts[0].x, sill.parts[0].length_mm), (70.0, 1060.0));
        assert!(now.aansluiting_list.iter().any(|i| i.category == "Dorpelprofiel" && i.description.starts_with("Beglazingsprofiel") && i.length_mm == 1060.0));
        k.frame.aansluiting.dorpel = DorpelMake::Hout;
        let was = compute_production_data(&k);
        assert_eq!(was.glass_list[0].height_mm - now.glass_list[0].height_mm, 17.0);
        assert_eq!(was.glass_list[0].width_mm, now.glass_list[0].width_mm);
        assert!(compute_2d_geometry(&k).timber_sill.is_none());
        assert!(was.aansluiting_list.iter().all(|i| i.category != "Dorpelprofiel"));
    }

    #[test]
    fn an_inward_sash_stands_over_the_foot_of_its_stop_profile() {
        let k = with(PanelType::TurnTilt, Some(OpeningDirection::Inward));
        assert_eq!(kinds(&k), [SillPartKind::Stop]);
        let sash = compute_2d_geometry(&k).cell_rects[0].fit.as_ref().unwrap().sash_outer.clone().unwrap();
        assert!((1500.0 - 67.0 - SASH_CLEAR - (sash.y + sash.height)).abs() < 1e-9);
        assert!((sash.y - 53.0).abs() < 1e-9, "the head is as it was");
        // the high side of the gutter is in front of the sash, the low side in line with the stop of the jambs
        let stop = stop(67.0, 63.0, 73.0);
        assert!(stop.contains(&[96.0, 49.0]) && stop.contains(&[83.0, 63.0]));
    }

    #[test]
    fn what_comes_from_the_outside_keeps_its_size() {
        let mut k = with(PanelType::Turn, Some(OpeningDirection::Outward));
        assert!(kinds(&k).is_empty());
        let sash = |k: &Kozijn| compute_production_data(k).glass_list[0].height_mm;
        let now = sash(&k);
        k.frame.aansluiting.dorpel = DorpelMake::Hout;
        assert_eq!(now, sash(&k));
        let mut k = with(PanelType::FixedGlass, None);
        k.cells[0].glaslat = Some(crate::glaslat::Glaslat { position: crate::glaslat::GlaslatPosition::Buiten, ..Default::default() });
        assert_eq!(kinds(&k), [SillPartKind::OutsideBead]);
        let beads = |k: &Kozijn| (compute_production_data(k).glaslat_list[0].quantity, compute_production_data(k).glass_list[0].height_mm);
        let (three, height) = beads(&k);
        k.frame.aansluiting.dorpel = DorpelMake::Hout;
        assert_eq!((three, beads(&k)), (3, (4, height)));
    }

    #[test]
    fn a_door_a_slide_and_another_material_have_their_own_sill() {
        assert!(kinds(&with(PanelType::Door, None)).is_empty());
        assert!(kinds(&with(PanelType::Sliding, None)).is_empty());
        let mut k = with(PanelType::FixedGlass, None);
        k.frame.material = Material::Pvc;
        assert!(kinds(&k).is_empty());
    }

    /// Beside a bent tussenstijl a profile is as long as the timber under its
    /// light, and the light round a hoefijzer has one on either side of it.
    #[test]
    fn the_profiles_lie_beside_a_bent_mullion_and_not_under_it() {
        let arched = || {
            let mut k = Kozijn::new("Boog", "D1", 1800.0, 1900.0);
            k.frame.shape.shape_type = ShapeType::Arched;
            k.frame.shape.arch_height = Some(700.0);
            k
        };
        let spans = |k: &Kozijn| {
            let mut found: Vec<_> = compute_2d_geometry(k).timber_sill.unwrap().parts.iter().map(|p| [p.x, p.x + p.length_mm]).collect();
            found.sort_by(|a, b| a[0].total_cmp(&b[0]));
            found
        };
        let mut k = arched();
        k.add_column(800.0);
        k.set_whiplash(Some(120.0)).unwrap();
        let bent = spans(&k);
        assert_eq!(bent.len(), 2);
        assert!(bent[1][0] - bent[0][1] > 67.0 + 2.0 * END_ROOM - 0.1, "{bent:?}");
        // and the glass stands on it, as high as in a straight light
        let glass = |k: &Kozijn| -> Vec<f64> {
            compute_2d_geometry(k).cell_rects.iter().map(|c| c.fit.as_ref().unwrap().contours.as_ref().unwrap().glass.bounds()).map(|b| b.y + b.height).collect()
        };
        let low = glass(&arched())[0];
        assert!(glass(&k).iter().all(|b| (b - low).abs() < 1e-6), "{:?} {low}", glass(&k));
        let mut k = arched();
        k.add_row(900.0);
        k.set_inner_arch_as(Some(300.0), true).unwrap();
        let round = spans(&k);
        assert!(glass(&k).iter().all(|b| (b - low).abs() < 1e-6), "{:?} {low}", glass(&k));
        assert_eq!(round.len(), 3, "{round:?}");
        assert!(round.windows(2).all(|p| p[1][0] - p[0][1] > 67.0), "{round:?}");
    }

    /// A file from before the choice was there keeps the glass it was made for.
    #[test]
    fn an_older_file_keeps_its_timber_rebate() {
        let mut json = serde_json::to_value(with(PanelType::FixedGlass, None)).unwrap();
        assert_eq!(json["frame"]["aansluiting"]["dorpel"], "aluminium");
        json["frame"]["aansluiting"].as_object_mut().unwrap().remove("dorpel");
        let old: Kozijn = serde_json::from_value(json).unwrap();
        assert!(kinds(&old).is_empty());
        // and an update that does not speak of it leaves it as it is
        let mut k = with(PanelType::FixedGlass, None);
        k.frame.set_aansluiting(r#"{"threshold":"geen"}"#).unwrap();
        assert_eq!(k.frame.aansluiting.dorpel, DorpelMake::Aluminium);
    }

    /// A tussendorpel falls and steps up like the sill: the light on it is as
    /// much shorter, and the light under it keeps its head.
    #[test]
    fn a_tussendorpel_has_the_section_of_the_sill() {
        let mut k = with(PanelType::FixedGlass, None);
        k.add_row(500.0);
        k.add_column(500.0);
        k.cells[0].panel_type = PanelType::TurnTilt;
        k.cells[2].panel_type = PanelType::Door;
        k.cells[3].panel_type = PanelType::Door;
        let g = compute_2d_geometry(&k);
        assert!(g.timber_sill.is_none(), "a door has a threshold");
        assert_eq!(g.timber_rails.len(), 1);
        let rail = &g.timber_rails[0];
        assert_eq!(rail.section.parts.iter().map(|p| (p.cell_index, p.kind)).collect::<Vec<_>>(), [(0, SillPartKind::Stop), (1, SillPartKind::Glazing)]);
        let top = rail.section.outline.iter().map(|p| p[0]).fold(0.0, f64::max);
        assert_eq!((top, rail.section.outline.first(), rail.section.outline.last()), (rail.rect.height, Some(&[0.0, 0.0]), Some(&[0.0, 114.0])));
        let list = compute_production_data(&k).aansluiting_list;
        assert_eq!(list.iter().filter(|i| i.category == "Dorpelprofiel").map(|i| i.side.as_str()).collect::<Vec<_>>(), ["Tussendorpel 1"; 2]);
        // one of the user's own stays as it is, and so does a slender one
        k.grid.rows[1].divider_width = Some(56.0);
        assert!(compute_2d_geometry(&k).timber_rails.is_empty());
    }

    /// Only the lowest lights stand on the sill, and a loose cover goes under each.
    #[test]
    fn only_the_lowest_lights_stand_on_it() {
        let mut k = with(PanelType::FixedGlass, None);
        k.add_row(500.0);
        k.add_column(500.0);
        k.frame.edges.resize_with(4, Default::default);
        k.frame.edges[3].parts.push(crate::edge::EdgePart { kind: PartKind::Dorpelafdekker, width_mm: None, ponds: None, note: String::new() });
        let g = compute_2d_geometry(&k);
        let raised: Vec<bool> = g.cell_rects.iter().map(|c| {
            let day = &c.fit.as_ref().unwrap().day;
            (c.rect.y + c.rect.height - day.y - day.height - 17.0).abs() < 1e-9
        }).collect();
        assert_eq!(raised, [true; 4], "and those above it on the tussendorpel");
        assert_eq!(kinds(&k).iter().filter(|p| **p == SillPartKind::Cover).count(), 2);
        assert!(compute_production_data(&k).aansluiting_list.iter().filter(|i| i.description.starts_with("Dorpelafdekker")).all(|i| i.category == "Dorpelprofiel"));
    }
}
