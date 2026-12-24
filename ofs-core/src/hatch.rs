//! The hatch of each material in a section, as the detail model in Revit
//! draws it: a background colour and families of parallel lines. The table
//! (`ui/src/lib/hatches.json`) is shared with the editor, which draws the
//! same hatches on screen; here they are worked out as line pieces for a
//! sheet. Spacings and dashes are in mm on paper.

use crate::connection_section::ShapeKind;
use crate::kozijn::{Material, WoodType};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Deserialize)]
pub struct HatchLine {
    /// Degrees, anticlockwise from the horizontal of the sheet.
    pub angle: f64,
    pub spacing: f64,
    /// How far the family lies off the origin, across its lines.
    #[serde(default)]
    pub offset: f64,
    /// Dash and gap along the line; solid where absent.
    #[serde(default)]
    pub dash: Option<[f64; 2]>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Hatch {
    pub label: String,
    /// The filled region type of the detail model it was taken from.
    pub revit: String,
    pub background: [u8; 3],
    pub color: [u8; 3],
    pub lines: Vec<HatchLine>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Table {
    hatches: HashMap<String, Hatch>,
    wood: HashMap<String, String>,
    timber_kinds: Vec<String>,
    turned_kinds: Vec<String>,
    kinds: HashMap<String, String>,
}

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| serde_json::from_str(include_str!("../../ui/src/lib/hatches.json")).expect("hatches.json"))
}

fn kind_name(kind: ShapeKind) -> &'static str {
    use ShapeKind::*;
    match kind {
        Threshold => "threshold",
        Cavity => "cavity",
        Drawn => "drawn",
        Sash => "sash",
        Glass => "glass",
        Bead => "bead",
        OuterLeaf => "outerLeaf",
        Insulation => "insulation",
        InnerLeaf => "innerLeaf",
        Frame => "frame",
        Carrier => "carrier",
        Existing => "existing",
        Lat => "lat",
        Seal => "seal",
        Water => "water",
        Folie => "folie",
        Plaster => "plaster",
        Trim => "trim",
        SillBrick => "sillBrick",
        Sheet => "sheet",
        Mortar => "mortar",
        Floor => "floor",
    }
}

/// What a frame is made of, as a key of the table.
pub fn frame_key(material: &Material) -> &'static str {
    let wood = match material {
        Material::Pvc => return "kunststof",
        Material::Aluminum => return "aluminium",
        Material::WoodAluminum => return "naaldhout",
        Material::Wood(WoodType::Meranti) => "meranti",
        Material::Wood(WoodType::Eiken) => "eiken",
        Material::Wood(WoodType::Vuren) => "vuren",
        Material::Wood(WoodType::Accoya) => "accoya",
    };
    table().wood.get(wood).map_or("loofhout", String::as_str)
}

/// The hatch of a part of a section, by what it is and what the frame is
/// made of. Adjoining timber (a sash against its frame, a lat against its
/// carrier) is turned a quarter, as in the detail model. `None` where the
/// part has no material of its own.
pub fn of_section(kind: ShapeKind, material: &Material) -> Option<Hatch> {
    let t = table();
    let name = kind_name(kind);
    let key = if t.timber_kinds.iter().any(|k| k == name) { frame_key(material) } else { t.kinds.get(name)?.as_str() };
    let mut hatch = t.hatches.get(key)?.clone();
    if t.turned_kinds.iter().any(|k| k == name) {
        for line in &mut hatch.lines {
            line.angle = (line.angle + 90.0) % 180.0;
        }
    }
    Some(hatch)
}

/// The pieces of one family of lines that lie inside `polygon` (a closed
/// outline, in mm on paper): each as its two ends. Dashes are cut along the
/// line, measured from the origin, so they line up from part to part.
pub fn segments(polygon: &[[f64; 2]], line: &HatchLine) -> Vec<[[f64; 2]; 2]> {
    let mut out = Vec::new();
    if polygon.len() < 3 || !(line.spacing > 1e-6) {
        return out;
    }
    let (sin, cos) = line.angle.to_radians().sin_cos();
    // along the line, and across it
    let along = |p: &[f64; 2]| p[0] * cos + p[1] * sin;
    let across = |p: &[f64; 2]| -p[0] * sin + p[1] * cos;
    let (lo, hi) = polygon.iter().map(across).fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
    let first = ((lo - line.offset) / line.spacing).ceil() as i64;
    let last = ((hi - line.offset) / line.spacing).floor() as i64;
    if last - first > 20_000 {
        return out;
    }
    let at = |u: f64, v: f64| [u * cos - v * sin, u * sin + v * cos];
    for k in first..=last {
        let level = line.offset + k as f64 * line.spacing;
        // where the outline crosses this line; half-open so a corner counts once
        let mut cuts: Vec<f64> = Vec::new();
        for i in 0..polygon.len() {
            let (a, b) = (&polygon[i], &polygon[(i + 1) % polygon.len()]);
            let (va, vb) = (across(a), across(b));
            if (va <= level) != (vb <= level) {
                let t = (level - va) / (vb - va);
                cuts.push(along(a) + t * (along(b) - along(a)));
            }
        }
        cuts.sort_by(f64::total_cmp);
        for pair in cuts.chunks_exact(2) {
            let (from, to) = (pair[0], pair[1]);
            if to - from < 1e-6 {
                continue;
            }
            match line.dash {
                Some([on, off]) if on > 1e-6 && off > 1e-6 => {
                    let period = on + off;
                    let mut start = (from / period).floor() * period;
                    while start < to {
                        let (a, b) = (start.max(from), (start + on).min(to));
                        if b - a > 1e-6 {
                            out.push([at(a, level), at(b, level)]);
                        }
                        start += period;
                    }
                }
                _ => out.push([at(from, level), at(to, level)]),
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(size: f64) -> Vec<[f64; 2]> {
        vec![[0.0, 0.0], [size, 0.0], [size, size], [0.0, size]]
    }

    #[test]
    fn softwood_is_hatched_one_way_and_hardwood_crossed() {
        let vuren = of_section(ShapeKind::Frame, &Material::Wood(WoodType::Vuren)).unwrap();
        assert_eq!(vuren.lines.len(), 1);
        assert_eq!(vuren.background, [240, 220, 185]);
        let meranti = of_section(ShapeKind::Frame, &Material::Wood(WoodType::Meranti)).unwrap();
        assert_eq!(meranti.lines.iter().map(|l| l.angle).collect::<Vec<_>>(), [45.0, 135.0]);
        assert!(meranti.revit.starts_with("FR_DP_13_meranti"));
        assert_eq!(of_section(ShapeKind::Frame, &Material::Pvc).unwrap().label, "Kunststof");
        // a sash against its frame: the same wood, turned a quarter
        let sash = of_section(ShapeKind::Sash, &Material::Wood(WoodType::Vuren)).unwrap();
        assert_eq!((vuren.lines[0].angle, sash.lines[0].angle), (45.0, 135.0));
    }

    #[test]
    fn the_wall_has_its_own_hatches_and_a_line_has_none() {
        let wood = Material::Wood(WoodType::Meranti);
        assert_eq!(of_section(ShapeKind::OuterLeaf, &wood).unwrap().lines[0].spacing, 10.16);
        assert!(of_section(ShapeKind::Glass, &wood).unwrap().lines.is_empty());
        assert_eq!(of_section(ShapeKind::Insulation, &wood).unwrap().lines.len(), 2);
        for kind in [ShapeKind::Existing, ShapeKind::Cavity, ShapeKind::Water, ShapeKind::Folie, ShapeKind::Drawn] {
            assert!(of_section(kind, &wood).is_none());
        }
        // every hatch of the table reads
        assert!(table().hatches.len() >= 15);
    }

    #[test]
    fn the_lines_of_a_hatch_stay_inside_the_part() {
        let line = HatchLine { angle: 45.0, spacing: 1.0, offset: 0.0, dash: None };
        let pieces = segments(&square(10.0), &line);
        // across the diagonal of 14.14 mm: a line every mm
        assert!((13..=15).contains(&pieces.len()), "{}", pieces.len());
        for [a, b] in &pieces {
            for p in [a, b] {
                assert!(p[0] > -1e-6 && p[0] < 10.0 + 1e-6 && p[1] > -1e-6 && p[1] < 10.0 + 1e-6, "{p:?}");
            }
            // at 45 degrees
            assert!(((b[1] - a[1]) - (b[0] - a[0])).abs() < 1e-6);
        }
        let total: f64 = pieces.iter().map(|[a, b]| (b[0] - a[0]).hypot(b[1] - a[1])).sum();
        // the lines of a hatch of 1 mm cover the area once: 100 mm of line
        assert!((total - 100.0).abs() < 8.0, "{total}");
    }

    #[test]
    fn a_dashed_family_is_cut_along_the_line_and_a_hollow_part_is_skipped_over() {
        let dashed = HatchLine { angle: 0.0, spacing: 2.0, offset: 1.0, dash: Some([1.0, 1.0]) };
        let pieces = segments(&square(10.0), &dashed);
        // five lines of ten mm, each five dashes of one mm
        assert_eq!(pieces.len(), 25);
        assert!(pieces.iter().all(|[a, b]| (b[0] - a[0] - 1.0).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-9));
        // a U: the line across its opening is in two pieces
        let u = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [7.0, 10.0], [7.0, 3.0], [3.0, 3.0], [3.0, 10.0], [0.0, 10.0]];
        let solid = HatchLine { angle: 0.0, spacing: 4.0, offset: 1.0, dash: None };
        let pieces = segments(&u, &solid);
        assert_eq!(pieces.len(), 1 + 2 + 2, "{pieces:?}");
        assert!(segments(&[[0.0, 0.0], [1.0, 1.0]], &solid).is_empty());
    }
}
