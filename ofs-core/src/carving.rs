//! Snijwerk (#17): a motif carved into a member of the frame or into one of
//! its ornamental parts, as relief or cut right through.
//!
//! A carving keeps its motif itself: lines in a unit tile, as they were read
//! from a drawing (SVG) or picked from the built-in ones. The tile is laid
//! along the member, once or repeated, and the lines it makes in the front
//! elevation (mm, y down) are what the drawing, the workshop and the lists
//! use.

use crate::geometry::Rect2D;
use crate::kozijn::Kozijn;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A motif carved into one member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Carving {
    #[serde(default = "Uuid::new_v4")]
    pub id: Uuid,
    /// Where it is carved.
    #[serde(flatten)]
    pub target: CarvingTarget,
    #[serde(default)]
    pub technique: CarvingTechnique,
    /// How deep the relief is cut, in mm. A cut-out goes through.
    #[serde(default = "default_depth")]
    pub depth_mm: f64,
    /// What the motif is called (`Bladrank`, the name of the file it came from).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// The motif: lines in a tile 0..1 along and 0..1 across the member.
    pub paths: Vec<Vec<[f64; 2]>>,
    /// The length of the tile over its height: 2 is twice as long as high.
    #[serde(default = "one")]
    pub aspect: f64,
    /// How often the tile is laid along the member; 0 fills the member.
    #[serde(default)]
    pub repeat: u32,
    /// The diameter of the cutter, in mm: how wide each line becomes.
    #[serde(default = "default_tool")]
    pub tool_mm: f64,
    /// How far the motif stays from the edges of the member, in mm.
    #[serde(default = "default_margin")]
    pub margin_mm: f64,
}

fn default_depth() -> f64 {
    4.0
}
fn default_tool() -> f64 {
    3.0
}
fn default_margin() -> f64 {
    8.0
}
fn one() -> f64 {
    1.0
}

/// The member a carving is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "on", rename_all = "snake_case")]
pub enum CarvingTarget {
    FrameTop,
    FrameBottom,
    FrameLeft,
    FrameRight,
    /// The bent members of the frame (boogstukken): the motif follows the
    /// bend, its top to the outside of the arch.
    FrameArc,
    /// An ornamental part, by its place among the parts of the kozijn.
    Trim { index: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CarvingTechnique {
    /// Reliëf: the motif is cut into the face.
    #[default]
    Relief,
    /// Ajour: the motif is cut right through (an uitgezaagd sierstuk).
    CutOut,
}

impl CarvingTechnique {
    pub fn label_nl(self) -> &'static str {
        match self {
            Self::Relief => "Reliëf",
            Self::CutOut => "Uitgezaagd",
        }
    }
}

/// The most lines and points a motif may have: a drawing read from a file can
/// be very fine, and every point is carried through every list and drawing.
pub const MAX_PATHS: usize = 400;
pub const MAX_POINTS: usize = 6000;
/// The most carvings on one kozijn.
pub const MAX_CARVINGS: usize = 40;

impl Carving {
    /// A carving that can be made: a motif of real numbers within its tile,
    /// a sane depth, margin and tile, and not more lines than the limits.
    pub fn check(&self) -> Result<(), String> {
        let points: usize = self.paths.iter().map(Vec::len).sum();
        if self.paths.iter().filter(|p| p.len() >= 2).count() == 0 {
            return Err("Snijwerk: het motief heeft geen lijnen".into());
        }
        if self.paths.len() > MAX_PATHS || points > MAX_POINTS {
            return Err(format!("Snijwerk: het motief is te fijn (ten hoogste {MAX_PATHS} lijnen en {MAX_POINTS} punten)"));
        }
        if self.paths.iter().flatten().flatten().any(|v| !v.is_finite() || !(-0.001..=1.001).contains(v)) {
            return Err("Snijwerk: een punt van het motief ligt buiten zijn tegel".into());
        }
        if !(self.depth_mm.is_finite() && self.depth_mm > 0.0 && self.depth_mm <= 60.0) {
            return Err("Snijwerk: geef een diepte tussen 0 en 60 mm".into());
        }
        if !(self.margin_mm.is_finite() && (0.0..=200.0).contains(&self.margin_mm)) {
            return Err("Snijwerk: geef een marge tussen 0 en 200 mm".into());
        }
        if !(self.tool_mm.is_finite() && (0.5..=60.0).contains(&self.tool_mm)) {
            return Err("Snijwerk: geef een freesdiameter tussen 0,5 en 60 mm".into());
        }
        if !(self.aspect.is_finite() && (0.05..=50.0).contains(&self.aspect)) {
            return Err("Snijwerk: de verhouding van het motief moet tussen 0,05 en 50 liggen".into());
        }
        if self.repeat > 200 {
            return Err("Snijwerk: ten hoogste 200 herhalingen".into());
        }
        Ok(())
    }

    /// The lines of the motif on a member that fills `rect`, and how often the
    /// tile was laid. The tile runs along the longer side of the member: left
    /// to right on a lying one, top to bottom on an upright one (turned a
    /// quarter, so what is up in the motif points to the left). Tiles that do
    /// not fit are pressed together; fewer than fit are centred.
    pub fn lay(&self, rect: &Rect2D) -> (Vec<Vec<[f64; 2]>>, u32) {
        if self.check().is_err() || !(rect.width > 0.0 && rect.height > 0.0) {
            return (Vec::new(), 0);
        }
        let lying = rect.width >= rect.height;
        let (along, across) = if lying { (rect.width, rect.height) } else { (rect.height, rect.width) };
        let (room, high) = (along - 2.0 * self.margin_mm, across - 2.0 * self.margin_mm);
        if !(room > 1.0 && high > 1.0) {
            return (Vec::new(), 0);
        }
        let natural = high * self.aspect;
        let count = match self.repeat {
            0 => ((room / natural).floor() as u32).max(1),
            n => n,
        };
        let tile = natural.min(room / f64::from(count));
        let start = self.margin_mm + (room - tile * f64::from(count)) / 2.0;
        let mut lines = Vec::new();
        for k in 0..count {
            for path in self.paths.iter().filter(|p| p.len() >= 2) {
                lines.push(
                    path.iter()
                        .map(|&[pu, pv]| {
                            let u = start + (f64::from(k) + pu.clamp(0.0, 1.0)) * tile;
                            let v = self.margin_mm + pv.clamp(0.0, 1.0) * high;
                            if lying {
                                [rect.x + u, rect.y + v]
                            } else {
                                [rect.x + rect.width - v, rect.y + u]
                            }
                        })
                        .collect(),
                );
            }
        }
        (lines, count)
    }
}

/// A straight stretch of a motif on a bend is walked in steps of this length,
/// in mm, so it bends with the member.
const BEND_STEP: f64 = 4.0;

impl Carving {
    /// The lines of the motif on a bent member, and how often the tile was
    /// laid. The member is a ring sector about `center`: its outer edge runs
    /// from `start_angle` over `sweep_angle` (radians, as its arc is drawn in
    /// the elevation) at `outer_radius`, and it is `width` wide. The tile runs
    /// along the centre line of the member, from its left end to its right
    /// end, with the top of the motif at the outside of the bend.
    pub fn lay_on_arc(&self, center: [f64; 2], outer_radius: f64, start_angle: f64, sweep_angle: f64, width: f64) -> (Vec<Vec<[f64; 2]>>, u32) {
        let mid_radius = outer_radius - width / 2.0;
        if self.check().is_err() || !(width > 0.0 && mid_radius > 0.0 && sweep_angle.abs() > 1e-6) {
            return (Vec::new(), 0);
        }
        let along = mid_radius * sweep_angle.abs();
        let (room, high) = (along - 2.0 * self.margin_mm, width - 2.0 * self.margin_mm);
        if !(room > 1.0 && high > 1.0) {
            return (Vec::new(), 0);
        }
        let natural = high * self.aspect;
        let count = match self.repeat {
            0 => ((room / natural).floor() as u32).max(1),
            n => n,
        };
        let tile = natural.min(room / f64::from(count));
        let first = self.margin_mm + (room - tile * f64::from(count)) / 2.0;
        // from the left end: the end of the arc with the smaller x
        let end_x = |angle: f64| center[0] + outer_radius * angle.cos();
        let from_start = end_x(start_angle) <= end_x(start_angle + sweep_angle);
        let place = |u: f64, v: f64| {
            let t = if from_start { u / along } else { 1.0 - u / along };
            let (angle, radius) = (start_angle + t * sweep_angle, outer_radius - v);
            [center[0] + radius * angle.cos(), center[1] + radius * angle.sin()]
        };
        let mut lines = Vec::new();
        for k in 0..count {
            for path in self.paths.iter().filter(|p| p.len() >= 2) {
                let flat: Vec<[f64; 2]> = path
                    .iter()
                    .map(|&[pu, pv]| [first + (f64::from(k) + pu.clamp(0.0, 1.0)) * tile, self.margin_mm + pv.clamp(0.0, 1.0) * high])
                    .collect();
                let mut bent = vec![place(flat[0][0], flat[0][1])];
                for pair in flat.windows(2) {
                    let (a, b) = (pair[0], pair[1]);
                    let steps = (((b[0] - a[0]).hypot(b[1] - a[1]) / BEND_STEP).ceil() as usize).clamp(1, 64);
                    for i in 1..=steps {
                        let t = i as f64 / steps as f64;
                        bent.push(place(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t));
                    }
                }
                lines.push(bent);
            }
        }
        (lines, count)
    }
}

/// A carving as it lies in the front elevation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CarvingLines {
    /// Its place among the carvings of the kozijn.
    pub index: usize,
    /// The member it is on, as the workshop reads it (`Bovendorpel`, `Kap`).
    pub member: String,
    /// The piece of that member on the production lists (`K01-DB`, `K01-S1`).
    pub piece_id: String,
    pub technique: CarvingTechnique,
    pub depth_mm: f64,
    /// The diameter of the cutter, in mm.
    #[serde(default = "default_tool")]
    pub tool_mm: f64,
    /// How often the tile was laid (on each of a pair of ornamental parts).
    pub repeats: u32,
    pub lines: Vec<Vec<[f64; 2]>>,
    /// The length of all the lines together, in mm: what the cutter travels.
    pub length_mm: f64,
}

impl Kozijn {
    /// Replaces the carvings by those in `json` (a list of [`Carving`]).
    /// Nothing changes when one of them cannot be made or names an ornamental
    /// part that is not there.
    pub fn set_carvings(&mut self, json: &str) -> Result<(), String> {
        let carvings: Vec<Carving> = serde_json::from_str(json).map_err(|e| format!("Ongeldig snijwerk: {e}"))?;
        if carvings.len() > MAX_CARVINGS {
            return Err(format!("Snijwerk: ten hoogste {MAX_CARVINGS} per kozijn"));
        }
        for (i, carving) in carvings.iter().enumerate() {
            carving.check().map_err(|e| format!("{e} (snijwerk {})", i + 1))?;
            if let CarvingTarget::Trim { index } = carving.target {
                if index >= self.trim_parts.len() {
                    return Err(format!("Snijwerk {}: dat sierdeel bestaat niet", i + 1));
                }
            }
        }
        self.carvings = carvings;
        Ok(())
    }

    /// The carvings as they lie in the front elevation: on the members of the
    /// frame given by `frame_rects` (top, bottom, left, right), on its bent
    /// members in `bent` and on the ornamental parts. A carving whose member
    /// is not there (a round frame has no straight members, a straight frame
    /// no bent ones, a part was taken away) is left out.
    pub fn carving_lines(&self, frame_rects: &[Rect2D], bent: &[crate::curved_timber::CurvedTimberMember]) -> Vec<CarvingLines> {
        let mut out = Vec::new();
        for (index, carving) in self.carvings.iter().enumerate() {
            if carving.target == CarvingTarget::FrameArc {
                // each bent member carries the motif along its own bend
                for part in bent.iter().filter(|m| m.role == crate::curved_timber::TimberRole::Arc) {
                    let (Some(arc), crate::curved_contour::Segment::Arc { center, radius, start_angle, sweep_angle, .. }) = (&part.arc, &part.outer_edge) else { continue };
                    let width = 2.0 * (arc.outer_radius_mm - arc.centerline_radius_mm);
                    let (lines, repeats) = carving.lay_on_arc(*center, *radius, *start_angle, *sweep_angle, width);
                    if lines.is_empty() {
                        continue;
                    }
                    let length_mm = lines
                        .iter()
                        .map(|line| line.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum::<f64>())
                        .sum();
                    out.push(CarvingLines {
                        index,
                        member: "Boogstuk".to_string(),
                        piece_id: format!("{}-BO{}", self.mark, part.index + 1),
                        technique: carving.technique,
                        depth_mm: carving.depth_mm,
                tool_mm: carving.tool_mm,
                        repeats,
                        lines,
                        length_mm,
                    });
                }
                continue;
            }
            let (member, piece_id, rects, mirror) = match carving.target {
                CarvingTarget::Trim { index: part_index } => {
                    let Some(part) = self.trim_parts.get(part_index).filter(|p| p.is_valid()) else { continue };
                    let number = self.made_trim_parts().find(|(_, p)| std::ptr::eq(*p, part)).map_or(0, |(n, _)| n);
                    let places = part.places(self.frame.outer_width);
                    let rect = Rect2D { x: places[0], y: part.y, width: part.width_mm, height: part.height_mm };
                    (part.label().to_string(), format!("{}-S{}", self.mark, number), vec![rect], places.len() > 1)
                }
                frame => {
                    let (slot, name, code) = match frame {
                        CarvingTarget::FrameTop => (0, "Bovendorpel", "DB"),
                        CarvingTarget::FrameBottom => (1, "Onderdorpel", "DO"),
                        CarvingTarget::FrameLeft => (2, "Stijl links", "SL"),
                        _ => (3, "Stijl rechts", "SR"),
                    };
                    let Some(rect) = frame_rects.get(slot) else { continue };
                    (name.to_string(), format!("{}-{}", self.mark, code), vec![rect.clone()], false)
                }
            };
            let (mut lines, repeats) = carving.lay(&rects[0]);
            if lines.is_empty() {
                continue;
            }
            if mirror {
                // the second of a pair carries the motif mirrored about the centre line of the frame
                let axis = self.frame.outer_width;
                let mirrored: Vec<Vec<[f64; 2]>> =
                    lines.iter().map(|line| line.iter().map(|&[x, y]| [axis - x, y]).collect()).collect();
                lines.extend(mirrored);
            }
            let length_mm = lines
                .iter()
                .map(|line| line.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum::<f64>())
                .sum();
            out.push(CarvingLines {
                index,
                member,
                piece_id,
                technique: carving.technique,
                depth_mm: carving.depth_mm,
                tool_mm: carving.tool_mm,
                repeats,
                lines,
                length_mm,
            });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A zigzag over the whole tile: left bottom, middle top, right bottom.
    fn zigzag(target: CarvingTarget) -> Carving {
        Carving {
            id: Uuid::new_v4(),
            target,
            technique: CarvingTechnique::Relief,
            depth_mm: 4.0,
            tool_mm: 3.0,
            name: "Zigzag".into(),
            paths: vec![vec![[0.0, 1.0], [0.5, 0.0], [1.0, 1.0]]],
            aspect: 2.0,
            repeat: 0,
            margin_mm: 10.0,
        }
    }

    fn near(a: [f64; 2], b: [f64; 2]) {
        assert!((a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6, "{a:?} is not {b:?}");
    }

    #[test]
    fn a_motif_fills_a_lying_member_with_whole_tiles_in_the_middle() {
        // a head 1000 long and 70 high: tiles 50 high and 100 long, nine of them in 980
        let rect = Rect2D { x: 0.0, y: 0.0, width: 1000.0, height: 70.0 };
        let (lines, count) = zigzag(CarvingTarget::FrameTop).lay(&rect);
        assert_eq!((count, lines.len()), (9, 9));
        // nine tiles of 100 centred in 1000: the first starts at 50
        near(lines[0][0], [50.0, 60.0]);
        near(lines[0][1], [100.0, 10.0]);
        near(lines[8][2], [950.0, 60.0]);
    }

    #[test]
    fn a_motif_runs_down_an_upright_member_turned_a_quarter() {
        // a stile 70 wide and 1400 high, one tile
        let rect = Rect2D { x: 930.0, y: 0.0, width: 70.0, height: 1400.0 };
        let mut carving = zigzag(CarvingTarget::FrameRight);
        carving.repeat = 1;
        let (lines, count) = carving.lay(&rect);
        assert_eq!((count, lines.len()), (1, 1));
        // the tile (100 long) is centred on the height; what is up in the motif points left
        near(lines[0][0], [940.0, 650.0]);
        near(lines[0][1], [990.0, 700.0]);
        near(lines[0][2], [940.0, 750.0]);
    }

    #[test]
    fn more_tiles_than_fit_are_pressed_together() {
        let rect = Rect2D { x: 0.0, y: 0.0, width: 520.0, height: 70.0 };
        let mut carving = zigzag(CarvingTarget::FrameTop);
        carving.repeat = 10;
        let (lines, count) = carving.lay(&rect);
        assert_eq!(count, 10);
        // 500 of room for ten tiles: 50 each
        near(lines[0][0], [10.0, 60.0]);
        near(lines[9][2], [510.0, 60.0]);
    }

    #[test]
    fn a_member_with_no_room_or_a_bad_carving_gets_nothing() {
        let thin = Rect2D { x: 0.0, y: 0.0, width: 1000.0, height: 18.0 };
        assert_eq!(zigzag(CarvingTarget::FrameTop).lay(&thin).1, 0, "the margins leave no room");
        let rect = Rect2D { x: 0.0, y: 0.0, width: 1000.0, height: 70.0 };
        for change in [
            (|c: &mut Carving| c.paths.clear()) as fn(&mut Carving),
            |c| c.paths = vec![vec![[0.0, 0.0]]],
            |c| c.paths = vec![vec![[0.0, 0.0], [1.5, 0.0]]],
            |c| c.paths = vec![vec![[0.0, f64::NAN], [1.0, 0.0]]],
            |c| c.depth_mm = 0.0,
            |c| c.aspect = 0.0,
            |c| c.margin_mm = -1.0,
            |c| c.repeat = 201,
        ] {
            let mut carving = zigzag(CarvingTarget::FrameTop);
            change(&mut carving);
            assert!(carving.check().is_err(), "{carving:?}");
            assert!(carving.lay(&rect).0.is_empty());
        }
    }

    #[test]
    fn carvings_are_set_kept_and_refused_as_a_whole() {
        let mut k = Kozijn::new("Sier", "K01", 1000.0, 1400.0);
        let json = r#"[{"on":"frame_top","name":"Zigzag","paths":[[[0,1],[0.5,0],[1,1]]],"aspect":2},
                       {"on":"frame_left","technique":"cut_out","depthMm":6,"paths":[[[0,0],[1,1]]]}]"#;
        k.set_carvings(json).unwrap();
        assert_eq!(k.carvings.len(), 2);
        assert_eq!((k.carvings[0].target, k.carvings[0].technique, k.carvings[0].depth_mm), (CarvingTarget::FrameTop, CarvingTechnique::Relief, 4.0));
        assert_eq!(k.carvings[1].technique, CarvingTechnique::CutOut);
        let value = serde_json::to_value(&k).unwrap();
        assert_eq!(value["carvings"][0]["on"], "frame_top");
        assert_eq!(value["carvings"][1]["technique"], "cut_out");
        let back: Kozijn = serde_json::from_value(value).unwrap();
        assert_eq!(back.carvings, k.carvings);
        // one bad carving, or one on a part that is not there, refuses them all
        for bad in [
            r#"[{"on":"frame_top","paths":[]}]"#,
            r#"[{"on":"trim","index":0,"paths":[[[0,0],[1,1]]]}]"#,
            r#"[{"on":"gable","paths":[[[0,0],[1,1]]]}]"#,
        ] {
            assert!(k.set_carvings(bad).is_err(), "{bad}");
            assert_eq!(k.carvings.len(), 2);
        }
        // a kozijn without any writes no key, and one from before reads
        let plain = serde_json::to_value(Kozijn::new("Gewoon", "K02", 900.0, 1400.0)).unwrap();
        assert!(plain.get("carvings").is_none());
        assert!(serde_json::from_value::<Kozijn>(plain).unwrap().carvings.is_empty());
    }

    #[test]
    fn carvings_lie_on_the_members_of_the_frame_and_on_ornamental_parts() {
        let mut k = Kozijn::new("Sier", "K07", 1000.0, 1400.0);
        k.set_trim_parts(
            r#"[{"kind":"cap","material":"meranti","widthMm":1120,"heightMm":180,"thicknessMm":28,"x":-60,"y":-180},
                {"kind":"console","material":"meranti","widthMm":80,"heightMm":160,"thicknessMm":70,"x":0,"y":1400,"quantity":2}]"#,
        )
        .unwrap();
        k.set_carvings(
            r#"[{"on":"frame_top","paths":[[[0,1],[0.5,0],[1,1]]],"aspect":2,"repeat":1,"marginMm":10},
                {"on":"trim","index":0,"technique":"cut_out","paths":[[[0,1],[1,0]]],"repeat":1,"marginMm":10},
                {"on":"trim","index":1,"paths":[[[0,0],[1,1]]],"repeat":1,"marginMm":10}]"#,
        )
        .unwrap();
        let geometry = crate::geometry::compute_2d_geometry(&k);
        let carved = &geometry.carvings;
        assert_eq!(carved.len(), 3);
        assert_eq!((carved[0].member.as_str(), carved[0].piece_id.as_str()), ("Bovendorpel", "K07-DB"));
        let top = &geometry.frame_rects[0];
        assert!(carved[0].lines[0].iter().all(|p| p[1] >= top.y && p[1] <= top.y + top.height));
        // on the cap above the frame, cut through
        assert_eq!((carved[1].member.as_str(), carved[1].piece_id.as_str(), carved[1].technique), ("Kap", "K07-S1", CarvingTechnique::CutOut));
        assert!(carved[1].lines[0].iter().all(|p| p[1] < 0.0), "{:?}", carved[1].lines);
        // on both consoles, the second mirrored about the centre line
        assert_eq!(carved[2].piece_id, "K07-S2");
        assert_eq!(carved[2].lines.len(), 2);
        let (first, second) = (&carved[2].lines[0], &carved[2].lines[1]);
        near(second[0], [1000.0 - first[0][0], first[0][1]]);
        assert!(carved[2].length_mm > 0.0);
        // a carving on a part that was taken away is left out, not drawn elsewhere
        k.trim_parts.pop();
        assert_eq!(crate::geometry::compute_2d_geometry(&k).carvings.len(), 2);
    }

    #[test]
    fn a_carving_follows_the_bend_of_an_arched_head() {
        use crate::kozijn::ShapeType;
        let mut k = Kozijn::new("Boog", "K08", 1200.0, 1500.0);
        // a line along the middle of the tile, and one across it
        k.set_carvings(r#"[{"on":"frame_arc","paths":[[[0,0.5],[1,0.5]],[[0.5,0],[0.5,1]]],"aspect":4,"repeat":3,"marginMm":10}]"#).unwrap();
        // a straight frame has no bent member: nothing is carved
        assert!(crate::geometry::compute_2d_geometry(&k).carvings.is_empty());

        k.frame.shape.shape_type = ShapeType::Arched;
        let geometry = crate::geometry::compute_2d_geometry(&k);
        let arcs: Vec<_> = geometry.curved_timber.iter().filter(|m| m.role == crate::curved_timber::TimberRole::Arc).collect();
        assert!(!arcs.is_empty(), "an arched frame has a bent head");
        assert_eq!(geometry.carvings.len(), arcs.len());
        let part = arcs[0];
        let carved = &geometry.carvings[0];
        assert_eq!((carved.member.as_str(), carved.piece_id.as_str(), carved.repeats), ("Boogstuk", "K08-BO1", 3));
        let piece = crate::production::compute_production_data(&k);
        assert!(piece.cut_list.iter().any(|c| c.piece_id == carved.piece_id), "the piece on the cut list");
        assert_eq!(piece.carving_list[0].on_piece, carved.piece_id);

        let crate::curved_contour::Segment::Arc { center, radius, .. } = &part.outer_edge else { panic!("a bent member has a bent edge") };
        let arc = part.arc.as_ref().unwrap();
        let width = 2.0 * (arc.outer_radius_mm - arc.centerline_radius_mm);
        let from_centre = |p: &[f64; 2]| (p[0] - center[0]).hypot(p[1] - center[1]);
        // every point lies in the timber, the margin from both edges
        for p in carved.lines.iter().flatten() {
            let r = from_centre(p);
            assert!(r <= radius - 10.0 + 1e-6 && r >= radius - width + 10.0 - 1e-6, "{r} of {radius}, {width} wide");
        }
        // the line along the tile lies on the centre line of the member, and is bent: many points
        let along = &carved.lines[0];
        assert!(along.len() > 4);
        assert!(along.iter().all(|p| (from_centre(p) - arc.centerline_radius_mm).abs() < 1e-6));
        // it runs from left to right, and the three tiles follow each other
        assert!(along[0][0] < along[along.len() - 1][0]);
        assert!(carved.lines[0][0][0] < carved.lines[2][0][0] && carved.lines[2][0][0] < carved.lines[4][0][0]);
        // the line across the tile points at the centre: from the outside of the bend inward
        let across = &carved.lines[1];
        assert!(from_centre(&across[0]) > from_centre(&across[across.len() - 1]));
        assert!((from_centre(&across[0]) - (radius - 10.0)).abs() < 1e-6);
        let unit = |p: &[f64; 2]| { let r = from_centre(p); [(p[0] - center[0]) / r, (p[1] - center[1]) / r] };
        let (a, b) = (unit(&across[0]), unit(&across[across.len() - 1]));
        assert!((a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9, "a radius of the arch");
        // what the cutter travels is the length of the bent lines
        assert!(carved.length_mm > 3.0 * (width - 20.0));
    }
}
