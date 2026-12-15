//! The section of a connection, generated from the model: the member of the
//! frame, its carrier and other timber, the water layer, the foils, the seal
//! in each plane, and the wall as far as it is known. The same drawing the
//! editor shows; the workshop drawing prints it.
//!
//! Local coordinates are those of a profile: x from the wall side of the
//! member (0) to the daylight side, y from the outside face (0) to the inside
//! face (the depth). A side is turned the way it is built: a left jamb has its
//! wall on the left, a right jamb on the right, a head the wall above it and a
//! sill below it. In the plan sections outside is up, in the vertical ones it
//! is left. The sheet has y pointing down.

use crate::edge::{Delivery, FolieType, Fixing, SealType, WaterMaterial};
use crate::kozijn::Frame;

/// Outlines of the wood profiles of the library: id, name, section.
const WOOD_SECTIONS: &[(&str, &str, &[[f64; 2]])] = include!(concat!(env!("OUT_DIR"), "/wood_sections.rs"));

/// The part of a section a shape stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapeKind {
    OuterLeaf,
    Insulation,
    InnerLeaf,
    Frame,
    Carrier,
    /// A carrier that is already in the wall, or is not ours.
    Existing,
    Lat,
    Seal,
    Water,
    Folie,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SectionShape {
    pub kind: ShapeKind,
    /// The number of its legend line.
    pub n: Option<usize>,
    /// An open line; otherwise a closed outline.
    pub line: bool,
    /// Dash and gap in points, where the line is not solid.
    pub dash: Option<(i64, i64)>,
    pub points: Vec<[f64; 2]>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SectionLegend {
    pub n: usize,
    pub text: String,
    /// Who delivers it, where that is a question for this part.
    pub delivery: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConnectionSection {
    pub side: usize,
    pub shapes: Vec<SectionShape>,
    pub legend: Vec<SectionLegend>,
    /// What is missing for a complete drawing: `noWall`, `negge`.
    pub notes: Vec<&'static str>,
    /// x0, y0, x1, y1 on the sheet, with a margin.
    pub bounds: [f64; 4],
}

impl ConnectionSection {
    pub fn is_plan(&self) -> bool {
        self.side < 2
    }
}

const SIDE_NL: [&str; 4] = ["Links", "Rechts", "Boven", "Onder"];

/// Where a point of the local section stands on the sheet.
pub fn turn(side: usize, [x, y]: [f64; 2]) -> [f64; 2] {
    match side {
        0 => [x, y],
        1 => [-x, y],
        2 => [y, x],
        _ => [y, -x],
    }
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<[f64; 2]> {
    vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
}

fn mm(v: f64) -> f64 {
    let r = (v * 100.0).round() / 100.0;
    if r == 0.0 { 0.0 } else { r }
}

fn fixing_nl(fixing: Fixing) -> &'static str {
    match fixing {
        Fixing::Geniet => "geniet",
        Fixing::Gelijmd => "gelijmd",
        Fixing::Zelfklevend => "zelfklevend",
        Fixing::Keder => "keder in groef",
        Fixing::Geklemd => "geklemd",
        Fixing::Los => "los",
    }
}

fn size(v: f64) -> String {
    if v.fract() == 0.0 { format!("{}", v as i64) } else { format!("{}", mm(v)) }
}

impl Frame {
    /// The member of one side: the outline of its profile, or a block of the
    /// frame's size where the profile is not one of the wood profiles.
    pub fn member_outline(&self, side: usize) -> (Vec<[f64; 2]>, Option<String>) {
        let reference = match side {
            0 => self.left_profile.as_ref(),
            1 => self.right_profile.as_ref(),
            2 => self.top_profile.as_ref(),
            _ => self.bottom_profile.as_ref().or(self.sill_profile.as_ref()),
        }
        .unwrap_or(&self.profile);
        if let Some(own) = self.member_profiles.get(&reference.id).filter(|p| p.cross_section.len() > 2) {
            return (own.cross_section.clone(), Some(own.name.clone()));
        }
        if let Some((_, name, points)) = WOOD_SECTIONS.iter().find(|(id, _, _)| *id == reference.id) {
            return (points.to_vec(), Some((*name).to_string()));
        }
        (rect(0.0, 0.0, self.frame_width, self.frame_depth), Some(reference.name.clone()).filter(|n| !n.is_empty()))
    }

    /// The section of one side, as shapes and a numbered legend.
    pub fn connection_section(&self, side: usize) -> ConnectionSection {
        let side = side.min(3);
        let supply = &self.aansluiting.supply;
        let wall = &self.aansluiting.wall;
        let edge = self.edges.get(side);
        let (outline, member_name) = self.member_outline(side);
        let width = outline.iter().map(|p| p[0]).fold(0.0, f64::max);
        let depth = outline.iter().map(|p| p[1]).fold(0.0, f64::max);

        let mut shapes: Vec<SectionShape> = Vec::new();
        let mut legend: Vec<SectionLegend> = Vec::new();
        let mut notes: Vec<&'static str> = Vec::new();
        let number = |text: String, delivery: Option<&'static str>, legend: &mut Vec<SectionLegend>| {
            let n = legend.len() + 1;
            legend.push(SectionLegend { n, text, delivery });
            n
        };
        let who = |d: Delivery| Some(d.label_nl());

        let carrier = edge.and_then(|e| e.carrier.as_ref());
        let made = carrier.is_some_and(|c| c.kind.is_made());
        let thickness = carrier.map_or(0.0, |c| c.height);
        let gap = edge.map_or(5.0, |e| e.stelruimte_mm.max(0.0));
        // the opening face of the wall: beyond the carrier and the setting room
        let reveal = -(thickness + gap);

        // ── the wall, as far as it is known ──
        let outer = wall.outer_leaf_mm.unwrap_or(0.0);
        let cavity = wall.cavity_mm.unwrap_or(0.0);
        let insulation = wall.insulation_mm.unwrap_or(0.0);
        let inner = wall.inner_leaf_mm.unwrap_or(0.0);
        let negge = wall.negge_mm.unwrap_or(0.0);
        let reach = 70.0;
        if outer > 0.0 || cavity > 0.0 || inner > 0.0 {
            let inner_at = -negge + outer + cavity;
            if outer > 0.0 {
                let n = number(format!("Buitenblad {} mm", size(outer)), None, &mut legend);
                shapes.push(SectionShape { kind: ShapeKind::OuterLeaf, n: Some(n), line: false, dash: None, points: rect(reveal - reach, -negge, reveal, -negge + outer) });
            }
            if insulation > 0.0 && cavity > 0.0 {
                let n = number(format!("Isolatie {} mm", size(insulation)), None, &mut legend);
                shapes.push(SectionShape { kind: ShapeKind::Insulation, n: Some(n), line: false, dash: None, points: rect(reveal - reach, inner_at - insulation.min(cavity), reveal, inner_at) });
            }
            if inner > 0.0 {
                let n = number(format!("Binnenblad {} mm", size(inner)), None, &mut legend);
                shapes.push(SectionShape { kind: ShapeKind::InnerLeaf, n: Some(n), line: false, dash: None, points: rect(reveal - reach, inner_at, reveal, inner_at + inner) });
            }
            if wall.negge_mm.is_none() && outer > 0.0 {
                notes.push("negge");
            }
        } else {
            notes.push("noWall");
        }

        // ── the member ──
        let detail = member_name.clone().unwrap_or_else(|| format!("{}×{}", size(width), size(depth)));
        let n = number(format!("Kozijnhout {detail}"), None, &mut legend);
        shapes.push(SectionShape { kind: ShapeKind::Frame, n: Some(n), line: false, dash: None, points: outline });

        // ── the carrier and the other timber ──
        let loose = edge.map(|e| e.overig.as_slice()).unwrap_or(&[]);
        if let Some(c) = carrier {
            let label = c.profile.as_ref().map(|p| format!(", {}", p.name)).unwrap_or_default();
            let material = if c.material.is_empty() { String::new() } else { format!(" {}", c.material) };
            let text = format!("{} {} × {}{material}{label}", c.kind.label_nl(), size(c.height), size(c.width));
            let (kind, delivery, dash) = if made {
                (ShapeKind::Carrier, who(supply.drager), None)
            } else {
                (ShapeKind::Existing, Some(Delivery::Derden.label_nl()), Some((3, 2)))
            };
            let n = number(text, delivery, &mut legend);
            shapes.push(SectionShape { kind, n: Some(n), line: false, dash, points: rect(-thickness, c.offset_mm, 0.0, c.offset_mm + c.width) });
        }
        for lat in loose {
            let material = if lat.material.is_empty() { String::new() } else { format!(" {}", lat.material) };
            let n = number(format!("{} {} × {}{material}", lat.kind.label_nl(), size(lat.height), size(lat.width)), who(supply.drager), &mut legend);
            shapes.push(SectionShape { kind: ShapeKind::Lat, n: Some(n), line: false, dash: None, points: rect(-thickness - lat.height, lat.offset_mm, -thickness, lat.offset_mm + lat.width) });
        }
        let base = -thickness - loose.iter().map(|l| l.height).fold(0.0, f64::max);

        // ── the seal in each plane of the joint ──
        if let Some(e) = edge {
            let band = (depth / 4.0).min(12.0);
            let planes = [
                ("buiten", e.seals.buiten, [0.0, band]),
                ("midden", e.seals.midden, [depth / 2.0 - 6.0, depth / 2.0 + 6.0]),
                ("binnen", e.seals.binnen, [(depth - band).max(0.0), depth]),
            ];
            for (plane, seal, [y0, y1]) in planes {
                if seal == SealType::Geen {
                    continue;
                }
                let n = number(format!("{} {plane}", seal.label_nl()), who(supply.afdichting), &mut legend);
                shapes.push(SectionShape { kind: ShapeKind::Seal, n: Some(n), line: false, dash: None, points: rect(base - gap, y0, base, y1) });
            }

            // ── the water layer: along the face of the carrier, over its width ──
            let water = &e.water;
            if water.material != WaterMaterial::Geen {
                let strip = if water.width_mm > 0.0 { water.width_mm } else { 150.0 };
                let along = carrier.map_or(strip, |c| strip.min(if c.width > 0.0 { c.width } else { strip }));
                let start = carrier.map_or(0.0, |c| c.offset_mm);
                let delivery = if water.material == WaterMaterial::Lood { supply.lood } else { supply.folie };
                let n = number(format!("{} {} mm, {}", water.material.label_nl(), size(strip), fixing_nl(water.fixing)), who(delivery), &mut legend);
                shapes.push(SectionShape {
                    kind: ShapeKind::Water, n: Some(n), line: true, dash: None,
                    points: vec![[-thickness - 1.5, start + along], [-thickness - 1.5, start], [-0.5, start]],
                });
            }

            // ── the foils across the joint, on the outside and the inside plane ──
            for (folie, y, place) in [(e.folie_buiten, -2.0, "buiten"), (e.folie_binnen, depth + 2.0, "binnen")] {
                if folie == FolieType::Geen {
                    continue;
                }
                let dash = match folie {
                    FolieType::Dampopen => Some((4, 2)),
                    FolieType::Vochtvariabel => Some((1, 2)),
                    _ => None,
                };
                let n = number(format!("Folie {}, {place}", folie.label_nl()), who(supply.folie), &mut legend);
                shapes.push(SectionShape { kind: ShapeKind::Folie, n: Some(n), line: true, dash, points: vec![[reveal - 25.0, y], [0.0, y]] });
            }
        }

        // ── what is put on the sheet ──
        for shape in &mut shapes {
            shape.points = shape.points.iter().map(|p| turn(side, *p).map(mm)).collect();
        }
        let all: Vec<[f64; 2]> = shapes.iter().flat_map(|s| s.points.iter().copied()).collect();
        let min = |i: usize| all.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min) - 12.0;
        let max = |i: usize| all.iter().map(|p| p[i]).fold(f64::NEG_INFINITY, f64::max) + 12.0;
        ConnectionSection { side, shapes, legend, notes, bounds: [min(0), min(1), max(0), max(1)] }
    }

    /// The sides that have something to show: a carrier, a part, a water layer
    /// or a seal that was asked for.
    pub fn connection_sides(&self) -> Vec<usize> {
        (0..4usize)
            .filter(|side| {
                self.edges.get(*side).is_some_and(|e| {
                    e.carrier.is_some() || !e.parts.is_empty() || !e.overig.is_empty()
                })
            })
            .collect()
    }
}

/// The name of a side for a title.
pub fn side_name(side: usize) -> &'static str {
    SIDE_NL[side.min(3)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edge::{CarrierKind, EdgeConfig, EdgePart, PartKind};
    use crate::kozijn::Kozijn;

    fn kozijn() -> Kozijn {
        let mut k = Kozijn::new("Raam", "K01", 1000.0, 1400.0);
        for side in 0..4 {
            let mut edge = EdgeConfig::default();
            edge.carrier.as_mut().unwrap().offset_mm = 10.0;
            edge.seals.binnen = SealType::Kit;
            edge.folie_buiten = FolieType::Dampopen;
            k.frame.set_edge_config(side, &serde_json::to_string(&edge).unwrap()).unwrap();
        }
        k.frame
            .set_aansluiting(r#"{"wall":{"outerLeafMm":100,"neggeMm":70,"cavityMm":140,"insulationMm":120,"innerLeafMm":150}}"#)
            .unwrap();
        k
    }

    fn bounds(points: &[[f64; 2]]) -> [f64; 4] {
        let min = |i: usize| points.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min);
        let max = |i: usize| points.iter().map(|p| p[i]).fold(f64::NEG_INFINITY, f64::max);
        [min(0), min(1), max(0), max(1)]
    }

    fn of(section: &ConnectionSection, kind: ShapeKind) -> Vec<&SectionShape> {
        section.shapes.iter().filter(|s| s.kind == kind).collect()
    }

    #[test]
    fn a_side_is_turned_the_way_it_is_built() {
        assert_eq!(turn(0, [-10.0, 30.0]), [-10.0, 30.0]);
        assert_eq!(turn(1, [-10.0, 30.0]), [10.0, 30.0]);
        assert_eq!(turn(2, [-10.0, 30.0]), [30.0, -10.0], "the wall of a head is above it");
        assert_eq!(turn(3, [-10.0, 30.0]), [30.0, 10.0], "the wall of a sill is below it");
    }

    #[test]
    fn the_member_is_the_outline_of_its_profile_and_the_sill_has_its_own() {
        let k = kozijn();
        let (stijl, name) = k.frame.member_outline(0);
        assert!(stijl.len() > 4, "the library profile has its rebate: {stijl:?}");
        assert!(name.unwrap().contains("67"));
        let (sill, _) = k.frame.member_outline(3);
        assert!(sill.len() > 4 && sill != stijl);
        // a profile that is not in the library is a block of the frame's size
        let mut other = k.clone();
        other.frame.profile.id = "onbekend".into();
        other.frame.left_profile = None;
        let (block, _) = other.frame.member_outline(0);
        assert_eq!(block, rect(0.0, 0.0, other.frame.frame_width, other.frame.frame_depth));
    }

    #[test]
    fn the_section_has_a_part_for_what_the_model_says_numbered_like_its_legend() {
        let k = kozijn();
        let s = k.frame.connection_section(0);
        for kind in [ShapeKind::OuterLeaf, ShapeKind::Insulation, ShapeKind::InnerLeaf, ShapeKind::Frame, ShapeKind::Carrier, ShapeKind::Seal, ShapeKind::Water, ShapeKind::Folie] {
            assert!(!of(&s, kind).is_empty(), "{kind:?}");
        }
        assert_eq!(of(&s, ShapeKind::Seal).len(), 2, "buiten (compriband) and binnen (kit)");
        assert_eq!(of(&s, ShapeKind::Folie).len(), 2);
        assert_eq!(of(&s, ShapeKind::Folie).iter().map(|f| f.dash).collect::<Vec<_>>(), [Some((4, 2)), None]);
        assert_eq!(s.legend.iter().map(|l| l.n).collect::<Vec<_>>(), (1..=s.legend.len()).collect::<Vec<_>>());
        assert_eq!(s.shapes.iter().filter_map(|x| x.n).collect::<Vec<_>>(), (1..=s.legend.len()).collect::<Vec<_>>());
        let text = |needle: &str| s.legend.iter().find(|l| l.text.starts_with(needle)).unwrap_or_else(|| panic!("{needle}: {:?}", s.legend));
        assert_eq!(text("Spouwlat").text, "Spouwlat 38 × 100 vuren");
        assert_eq!(text("Spouwlat").delivery, Some("Af fabriek"));
        assert_eq!(text("Compriband").delivery, Some("Door derden"));
        assert_eq!(text("DPC-folie").text, "DPC-folie 150 mm, geniet");
        assert_eq!(text("Buitenblad").text, "Buitenblad 100 mm");
    }

    #[test]
    fn the_carrier_the_wall_and_the_other_timber_stand_where_the_model_puts_them() {
        let mut k = kozijn();
        let s = k.frame.connection_section(0);
        assert_eq!(bounds(&of(&s, ShapeKind::Carrier)[0].points), [-38.0, 10.0, 0.0, 110.0]);
        // the wall stands beyond the carrier and the setting room
        let outer = bounds(&of(&s, ShapeKind::OuterLeaf)[0].points);
        assert_eq!((outer[2], outer[1], outer[3]), (-43.0, -70.0, 30.0));
        assert_eq!({ let i = bounds(&of(&s, ShapeKind::InnerLeaf)[0].points); (i[1], i[3]) }, (170.0, 320.0));
        assert_eq!({ let i = bounds(&of(&s, ShapeKind::Insulation)[0].points); (i[1], i[3]) }, (50.0, 170.0));
        // other timber beside the carrier
        let mut edge = k.frame.edges[0].clone();
        edge.overig = vec![crate::edge::EdgeLat { width: 56.0, height: 12.0, offset_mm: 20.0, ..crate::edge::EdgeLat::default() }];
        k.frame.set_edge_config(0, &serde_json::to_string(&edge).unwrap()).unwrap();
        let s = k.frame.connection_section(0);
        let lat = bounds(&of(&s, ShapeKind::Lat)[0].points);
        assert_eq!((lat[0], lat[2]), (-50.0, -38.0));
        // a right jamb is the mirror; head and sill stand on edge
        let right = k.frame.connection_section(1);
        assert_eq!(bounds(&of(&right, ShapeKind::Carrier)[0].points), [0.0, 10.0, 38.0, 110.0]);
        let head = k.frame.connection_section(2);
        assert_eq!(bounds(&of(&head, ShapeKind::Carrier)[0].points), [10.0, -38.0, 110.0, 0.0]);
        let sill = k.frame.connection_section(3);
        assert_eq!({ let b = bounds(&of(&sill, ShapeKind::Carrier)[0].points); (b[1], b[3]) }, (0.0, 38.0));
        assert!(s.is_plan() && !head.is_plan());
    }

    #[test]
    fn a_side_with_nothing_says_what_is_missing_and_a_carrier_that_is_not_ours_is_dashed() {
        let mut k = Kozijn::new("Raam", "K02", 1000.0, 1400.0);
        assert!(k.frame.connection_sides().is_empty());
        let bare = k.frame.connection_section(0);
        assert_eq!(bare.shapes.iter().map(|s| s.kind).collect::<Vec<_>>(), [ShapeKind::Frame]);
        assert_eq!(bare.notes, ["noWall"]);
        let mut edge = EdgeConfig::default();
        edge.carrier.as_mut().unwrap().kind = CarrierKind::BestaandeLat;
        k.frame.set_edge_config(0, &serde_json::to_string(&edge).unwrap()).unwrap();
        let s = k.frame.connection_section(0);
        let existing = of(&s, ShapeKind::Existing);
        assert_eq!((existing.len(), existing[0].dash), (1, Some((3, 2))));
        assert_eq!(s.legend.iter().find(|l| l.text.starts_with("Bestaande")).unwrap().delivery, Some("Door derden"));
        assert_eq!(k.frame.connection_sides(), [0]);
        // a wall without a negge is drawn from the outside face, and says so
        k.frame.set_aansluiting(r#"{"wall":{"outerLeafMm":100}}"#).unwrap();
        assert_eq!(k.frame.connection_section(0).notes, ["negge"]);
        // parts alone make a side worth drawing
        let mut parts = EdgeConfig::bare();
        parts.parts = vec![EdgePart { kind: PartKind::Waterslag, width_mm: None, ponds: None, note: String::new() }];
        k.frame.set_edge_config(3, &serde_json::to_string(&parts).unwrap()).unwrap();
        assert_eq!(k.frame.connection_sides(), [0, 3]);
    }
}
