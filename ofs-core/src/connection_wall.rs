//! The wall round a frame as a cavity wall is built, for the section of a
//! connection: the frame set back behind the outer leaf (the negge), the
//! carrier against the inner leaf, the sill tile or flashing under the sill,
//! the lintel and the flashing over the head, the floor under a door, and the
//! finish on the inside. The build-up and its least sizes follow the principle
//! details of the KVT (11.B1.01, 11.B2.01, 11.B2.03): the outer sill falls 10
//! degrees or more and stands 30 or more out, the water layer over the head
//! goes up 150, a threshold stands 20 at most above the floor.
//!
//! Local coordinates are those of the section: x from the wall side of the
//! member (0) to the daylight, y from the outside face of the frame.

use crate::connection_section::{number, text, Lang, SectionLegend, SectionShape, ShapeKind};
use crate::edge::{FolieType, PartKind, SealType, WaterMaterial};

/// The outer reveal of the principle details (50 to 75), where none was given.
pub(crate) const NEGGE: f64 = 70.0;
const PLASTER: f64 = 10.0;
/// How far the wall is drawn from the frame.
const REACH: f64 = 110.0;

/// The leaves of the wall, by the depth where each begins.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Wall {
    pub negge: f64,
    pub outer: f64,
    pub cavity: f64,
    pub insulation: f64,
    pub inner: f64,
}

impl Wall {
    /// The cavity face of the outer leaf.
    pub fn outer_end(&self) -> f64 { self.outer - self.negge }
    /// The cavity face of the inner leaf.
    pub fn inner_at(&self) -> f64 { self.outer_end() + self.cavity }
    fn inner_end(&self) -> f64 { self.inner_at() + self.inner }
}

/// Where a carrier of this width stands across the depth. The place the maker
/// set is kept, unless that is in the outer leaf: then it stands against the
/// inner leaf, as far out as it needs to be to bear the frame on 25.
pub(crate) fn carrier_start(wall: &Wall, offset: f64, width: f64, gap: f64, depth: f64) -> f64 {
    if offset >= wall.outer_end() - 0.01 {
        return offset;
    }
    (wall.inner_at() - gap - width).min(depth - 25.0)
}

/// What the drawing of the wall needs of the frame on this side.
pub(crate) struct Joint {
    pub side: usize,
    pub lang: Lang,
    pub wall: Wall,
    /// The member's depth, and how high it comes on the daylight side.
    pub depth: f64,
    pub step: f64,
    /// The wall side of the member at the outside: the bottom of its waterhol.
    pub rest: f64,
    pub door: bool,
    /// The carrier: from and to across the depth, and its thickness with what
    /// is stacked on it. No thickness: there is none.
    pub start: f64,
    pub end: f64,
    pub thickness: f64,
    pub gap: f64,
    /// Where the old frame that stays begins across the depth; 0: there is none.
    pub under_old: f64,
    /// A timber trim of the maker's own is on the inside.
    pub own_trim: bool,
}

/// The sheet the parts are put on, each with its line in the legend.
pub(crate) struct Sheet<'a> {
    pub shapes: &'a mut Vec<SectionShape>,
    pub legend: &'a mut Vec<SectionLegend>,
}

impl Sheet<'_> {
    pub fn part(&mut self, kind: ShapeKind, points: Vec<[f64; 2]>, label: Option<String>, delivery: Option<&'static str>) {
        let n = label.map(|l| number(l, delivery, self.legend));
        self.shapes.push(SectionShape { kind, n, line: false, dash: None, points });
    }

    pub fn line(&mut self, kind: ShapeKind, points: Vec<[f64; 2]>, dash: Option<(i64, i64)>, label: String, delivery: Option<&'static str>) {
        let n = Some(number(label, delivery, self.legend));
        self.shapes.push(SectionShape { kind, n, line: true, dash, points });
    }
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<[f64; 2]> {
    vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
}

fn size(v: f64) -> String {
    let v = (v * 10.0).round() / 10.0;
    if v.fract() == 0.0 { format!("{}", v as i64) } else { format!("{v}") }
}

impl Joint {
    fn t(&self, key: &str) -> String { text(self.lang, key).to_string() }
    fn sized(&self, key: &str, mm: f64) -> Option<String> { Some(format!("{} {} mm", text(self.lang, key), size(mm))) }
    fn on_floor(&self) -> bool { self.side == 3 && self.door }
    /// The carrier lies over the edge of the inner leaf, not beside its face.
    fn bears(&self) -> bool { self.thickness > 0.0 && self.end > self.wall.inner_at() + 1.0 }
    /// Where the inner leaf stops.
    fn inner_edge(&self) -> f64 {
        if self.bears() { -(self.thickness + self.gap) } else if self.side == 3 { 0.0 } else { -PLASTER }
    }
    /// The finished floor: 20 under the top of the threshold.
    fn floor(&self) -> f64 { self.step - 20.0 }

    /// The masonry and the finish, behind the frame.
    pub fn draw_wall(&self, parts: &[crate::edge::EdgePart], sill_by: Option<&'static str>, sheet: &mut Sheet) {
        let w = &self.wall;
        let others = Some(text(self.lang, "delivery.derden"));
        let (o0, o1, i0, i1) = (-w.negge, w.outer_end(), w.inner_at(), w.inner_end());
        let deep = if self.side == 3 { 190.0 } else if self.side == 2 { 170.0 } else { REACH };

        // the outer leaf, and what closes it off toward the frame
        match (self.side, self.on_floor()) {
            (3, true) => {
                let plank = o1.clamp(40.0, 60.0);
                sheet.part(ShapeKind::Floor, rect(-deep, 4.0, -8.0, plank), Some(self.t("leg.plinth")), others);
                sheet.part(ShapeKind::Floor, vec![[-55.0, o0 - 60.0], [0.0, o0 - 60.0], [3.0, -8.0], [-55.0, -8.0]], Some(self.t("leg.paving")), others);
            }
            (3, false) => {
                let sheet_metal = parts.iter().any(|p| p.kind == PartKind::Waterslag);
                let top = if sheet_metal { self.flashing(o0, o1, sill_by, sheet) } else { self.sill_tile(o0, o1, sill_by, sheet) };
                sheet.part(ShapeKind::OuterLeaf, rect(-deep, o0, top, o1), self.sized("leg.outer", w.outer), None);
            }
            (2, _) => {
                // the angle carries the leaf, clear of the frame; its upright is in the cavity
                sheet.part(ShapeKind::OuterLeaf, rect(-deep, o0, -20.0, o1), self.sized("leg.outer", w.outer), None);
                let back = o1 + 2.0;
                let room = self.start - back;
                let (t, from) = (if room >= 14.0 { 10.0 } else { 6.0 }, (o0 + 30.0).min(o1 - 20.0));
                sheet.part(ShapeKind::Sheet, vec![[-20.0, from], [-10.0, from], [-10.0, back + t], [-deep + 50.0, back + t], [-deep + 50.0, back], [-20.0, back]], Some(self.t("leg.lintel")), others);
            }
            _ => sheet.part(ShapeKind::OuterLeaf, rect(-deep, o0, -self.gap, o1), self.sized("leg.outer", w.outer), None),
        }

        // the insulation runs up to the carrier
        let insulation = w.insulation.min(w.cavity);
        if insulation > 0.0 {
            let edge = if self.thickness > 0.0 { -self.thickness } else { -1.0 };
            // and past the front of it up to the frame
            let front = i0 - insulation;
            let points = if self.thickness > 0.0 && front < self.start && self.start < i0 {
                vec![[-deep, front], [-1.0, front], [-1.0, self.start], [edge, self.start], [edge, i0], [-deep, i0]]
            } else {
                rect(-deep, front, edge, i0)
            };
            sheet.part(ShapeKind::Insulation, points, self.sized("leg.insulation", w.insulation), None);
        }

        // the inner leaf with its plaster, or the floor under a door
        if self.on_floor() {
            let (top, end) = (self.floor(), i1 + 40.0);
            let under = (top - 60.0).min(-5.0);
            sheet.part(ShapeKind::InnerLeaf, rect(-deep, i0, under, end), Some(self.t("leg.slab")), None);
            let screed = vec![[0.0, self.depth + 8.0], [top, self.depth + 8.0], [top, end], [under, end], [under, i0], [0.0, i0]];
            let screed = if i0 > self.depth + 10.0 { screed } else { rect(under, i0.max(self.depth + 8.0), top, end) };
            sheet.part(ShapeKind::Mortar, screed, Some(self.t("leg.screed")), others);
            return;
        }
        let edge = self.inner_edge();
        // a carrier that bears on the leaf lies in a notch of it
        let (face, back) = (if self.side == 3 { 0.0 } else { -PLASTER }, self.end + self.gap);
        let notch = self.bears() && back < i1 - 20.0;
        let leaf = if notch { vec![[-deep, i0], [edge, i0], [edge, back], [face, back], [face, i1], [-deep, i1]] } else { rect(-deep, i0, edge, i1) };
        sheet.part(ShapeKind::InnerLeaf, leaf, self.sized("leg.inner", w.inner), None);
        let plaster = if self.side == 3 {
            rect(-deep, i1, 0.0, i1 + PLASTER)
        } else {
            vec![[-deep, i1], [edge, i1], [edge, i0], [0.0, i0], [0.0, i1 + PLASTER], [-deep, i1 + PLASTER]]
        };
        let plaster = if notch && self.side != 3 {
            vec![[-deep, i1], [face, i1], [face, back], [0.0, back], [0.0, i1 + PLASTER], [-deep, i1 + PLASTER]]
        } else if self.bears() && self.side != 3 {
            vec![[-deep, i1], [0.0, i1], [0.0, i1 + PLASTER], [-deep, i1 + PLASTER]]
        } else {
            plaster
        };
        sheet.part(ShapeKind::Plaster, plaster, Some(self.t("leg.plaster")), None);
        if self.side == 3 {
            sheet.part(ShapeKind::Trim, rect(2.0, self.depth + 1.0, 22.0, i1 + PLASTER + 35.0), Some(self.t("leg.sillBoard")), others);
        } else if !self.own_trim && i0 > self.depth {
            let to = if notch { back + 15.0 } else if self.bears() { i1 + PLASTER } else { i0 + 15.0 };
            sheet.part(ShapeKind::Trim, rect(0.5, self.depth, 12.5, to), Some(self.t("leg.trim")), others);
        }
    }

    /// The sill tile on its mortar: it falls 15 degrees, stands 45 out and
    /// comes up behind the nose of the sill. Gives the top of the leaf under it.
    fn sill_tile(&self, o0: f64, o1: f64, by: Option<&'static str>, sheet: &mut Sheet) -> f64 {
        let fall = 15f64.to_radians().tan();
        let up = self.rest - 5.0;
        // under an old frame its upstand moves in with that frame, as far as the insulation lets it
        let cold = self.wall.inner_at() - self.wall.insulation.min(self.wall.cavity);
        let s = if self.under_old > 0.0 { (self.under_old - 31.0).clamp(0.0, (cold - 47.0).max(0.0)) } else { 0.0 };
        let (x, y) = (up - 19.0, 22.0 + s);
        let nose = o0 - 45.0;
        let top = |v: f64| x - fall * (y - v);
        let under = |v: f64| top(v) - 27.0;
        let tile = vec![
            [top(nose + 4.0), nose + 4.0], [x, y], [up - 11.0, 28.0 + s], [up, 32.0 + s], [up, 38.0 + s], [x - 4.0, 46.0 + s], [under(42.0 + s), 42.0 + s],
            [under(o0 - 4.0), o0 - 4.0], [under(o0 - 4.0) + 6.0, o0 - 6.0], [under(o0 - 14.0) + 6.0, o0 - 14.0], [under(o0 - 16.0), o0 - 16.0],
            [under(nose + 5.0), nose + 5.0], [under(nose + 5.0) + 3.0, nose + 1.0], [top(nose) - 5.0, nose],
        ];
        sheet.part(ShapeKind::SillBrick, tile, Some(self.t("leg.sillBrick")), by);
        if self.under_old > 0.0 {
            sheet.part(ShapeKind::Seal, rect(up, 32.0 + s, self.rest, 38.0 + s), None, None);
        }
        let bed = under(o0) - 10.0;
        let end = o1.min(41.0);
        sheet.part(ShapeKind::Mortar, vec![[bed, o0], [under(o0), o0], [under(end), end], [bed, end]], None, None);
        bed
    }

    /// The metal flashing instead of a tile: 10 degrees, 40 out, with its drip
    /// and the upstand behind the nose, 15 clear of it.
    fn flashing(&self, o0: f64, o1: f64, by: Option<&'static str>, sheet: &mut Sheet) -> f64 {
        let fall = 10f64.to_radians().tan();
        let (x, y) = (-13.0, 26.0);
        let nose = o0 - 40.0;
        let top = |v: f64| x - fall * (y - v);
        let profile = vec![
            [self.rest - 1.0, y], [x, y], [top(nose), nose], [top(nose) - 25.0, nose], [top(nose) - 25.0, nose + 2.5], [top(nose) - 2.5, nose + 2.5],
            [x - 2.5, y + 2.5], [self.rest - 1.0, y + 2.5],
        ];
        sheet.part(ShapeKind::Sheet, profile, Some(self.t("leg.sillSheet")), by);
        let bed = top(o0) - 14.0;
        let end = o1.max(o0 + 20.0);
        let line = |v: f64| top(v.min(y)) - 3.0;
        sheet.part(ShapeKind::Mortar, vec![[bed, o0], [line(o0), o0], [line(end), end], [bed, end]], None, None);
        bed
    }

    /// The seals, the water layer and the foils, each where it does its work.
    pub fn draw_joint(&self, e: &crate::edge::EdgeConfig, supply: &crate::edge::Supply, sheet: &mut Sheet) {
        use crate::connection_section::{delivery_key, fixing_key, folie_key, seal_key, water_key};
        let lang = self.lang;
        let who = |d| Some(text(lang, delivery_key(d)));
        let w = &self.wall;
        let (o1, i0) = (w.outer_end(), w.inner_at());
        let th = self.thickness;
        let edge = self.inner_edge();

        // the seals: outside against the outer leaf, inside between the carrier and the inner leaf
        let half = th * 0.55;
        let outside = match (self.side, self.on_floor()) {
            (2, _) => rect(-10.0, 5.0, -2.5, 17.0),
            (3, true) => rect(-8.0, 6.0, 0.0, 18.0),
            (3, false) => rect(self.rest - 5.0, 32.0, self.rest, 38.0),
            _ => {
                let to = o1.min(self.depth / 2.0).max(12.0);
                rect(-self.gap.max(2.0), to - 12.0, 0.0, to)
            }
        };
        let (middle, inside) = if self.bears() {
            (rect(-(th + self.gap), i0 + 20.0, -th, i0 + 32.0), rect(-(th + self.gap), w.inner_end() - 14.0, -th, w.inner_end() - 2.0))
        } else if th > 0.0 && i0 - self.end > 1.0 {
            (rect(-th, self.end, -half - 2.0, i0), rect(-half, self.end, -PLASTER.min(half - 4.0), i0))
        } else {
            let at = self.depth;
            (rect(-self.gap.max(4.0), at / 2.0 - 6.0, 0.0, at / 2.0 + 6.0), rect(-self.gap.max(4.0), at - 12.0, 0.0, at))
        };
        for (plane, seal, points) in [("buiten", e.seals.buiten, outside), ("midden", e.seals.midden, middle), ("binnen", e.seals.binnen, inside)] {
            if seal != SealType::Geen {
                sheet.part(ShapeKind::Seal, points, Some(format!("{} {}", text(lang, seal_key(seal)), text(lang, &format!("plane.{plane}")))), who(supply.afdichting));
            }
        }

        // the water layer: over the head it comes from the inner leaf, over the carrier and out; elsewhere
        // it hangs on the cavity side of the carrier
        let cold = i0 - if w.insulation > 0.0 { w.insulation.min(w.cavity) } else { 0.0 } - 1.5;
        let front = self.start - 1.5;
        // in the air of the cavity, in front of the insulation, but behind the outer leaf
        let air = front.min(cold).max(o1 + 4.0);
        let water = &e.water;
        if water.material != WaterMaterial::Geen {
            let strip = if water.width_mm > 0.0 { water.width_mm } else { 150.0 };
            let label = format!("{} {} mm, {}", text(lang, water_key(water.material)), size(strip), text(lang, fixing_key(water.fixing)));
            let by = who(if water.material == WaterMaterial::Lood { supply.lood } else { supply.folie });
            let points = if self.side == 2 {
                vec![[-(th + 125.0), i0 - 1.5], [-(th + 6.0), i0 - 1.5], [-(th + 1.5), front], [-1.5, front], [-1.5, -2.0], [8.0, -2.0]]
            } else {
                let from = if self.side == 3 && !self.on_floor() && air < 67.0 { self.rest - 0.5 } else { -0.5 };
                vec![[from, (air + 14.0).min(self.depth)], [from, air], [-strip.min(if self.side == 3 { 150.0 } else { REACH - 5.0 }), air]]
            };
            sheet.line(ShapeKind::Water, points, None, label, by);
        }

        // the foils: vapour-open on the cold side of the insulation, vapour-tight on the warm side of the joint
        for (folie, out) in [(e.folie_buiten, true), (e.folie_binnen, false)] {
            if folie == FolieType::Geen {
                continue;
            }
            let dash = match folie {
                FolieType::Dampopen => Some((4, 2)),
                FolieType::Vochtvariabel => Some((1, 2)),
                _ => None,
            };
            let points = if out {
                vec![[if self.side == 2 { -5.0 } else { -1.0 }, air - 3.0], [-REACH + 5.0, air - 3.0]]
            } else if self.on_floor() {
                let under = (self.floor() - 60.0).min(-5.0) + 1.0;
                vec![[self.step * 0.4, self.depth + 1.0], [1.0, self.depth + 1.0], [1.0, i0 - 2.0], [under, i0 - 2.0], [under, i0 + 60.0]]
            } else if self.side == 3 {
                vec![[14.0, self.depth + 0.5], [1.0, self.depth + 0.5], [1.0, (w.inner_end() - 8.0).max(self.depth + 20.0)]]
            } else {
                vec![[0.5, self.depth - 1.0], [0.5, i0 - 2.0], [edge + 1.0, i0 - 2.0], [edge + 1.0, i0 + 45.0]]
            };
            let place = if out { "plane.buiten" } else { "plane.binnen" };
            sheet.line(ShapeKind::Folie, points, dash, format!("{} {}, {}", text(lang, "leg.folie"), text(lang, folie_key(folie)), text(lang, place)), who(supply.folie));
        }
    }
}
