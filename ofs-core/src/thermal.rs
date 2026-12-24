use crate::geometry::{compute_2d_geometry, KozijnGeometry2D};
use crate::kozijn::Kozijn;
use crate::profile::ProfileDefinition;
use serde::{Deserialize, Serialize};

/// Thermal performance result per EN ISO 10077-1
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThermalResult {
    /// Window U-value Uw (W/m²K)
    pub uw_value: f64,
    /// Average frame U-value Uf (W/m²K)
    pub uf_value: f64,
    /// Average glass U-value Ug (W/m²K)
    pub ug_value: f64,
    /// Linear thermal transmittance at glass edge Ψg (W/mK)
    pub psi_value: f64,
    /// Total frame area (m²)
    pub area_frame_m2: f64,
    /// Total glass area (m²)
    pub area_glass_m2: f64,
    /// Total window area (m²)
    pub area_total_m2: f64,
    /// Glass perimeter for Ψg calculation (m)
    pub glass_perimeter_m: f64,
    /// Rating: "A" (< 1.3), "B" (1.3-1.8), "C" (1.8-2.5), "D" (> 2.5)
    pub rating: String,
    /// What the glazing bars add to Uw (W/m²K), counted in `uw_value`.
    #[serde(default)]
    pub bars_addition: f64,
    /// What the value leaves out or assumes, to be judged by hand.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

/// Calculate Uw-value according to EN ISO 10077-1
///
/// Formula: Uw = (ΣAf×Uf + ΣAg×Ug + Σlg×Ψg) / (ΣAf + ΣAg), and for glazing bars
/// the flat addition of EN 14351-1 annex J on top.
///
/// Every light counts with its own area, perimeter, Ug and spacer, taken from
/// the drawn daylight openings: an arch is not the rectangle round it, and the
/// timber of a leaf counts as frame. A leaf and a mullion or transom count with
/// the Uf of their own profile; without one they take that of the frame.
pub fn calculate_uw(kozijn: &Kozijn, profiles: &[ProfileDefinition]) -> ThermalResult {
    let g = compute_2d_geometry(kozijn);
    let area_total = outline_area(kozijn, &g) / 1e6;

    // The project's own profile goes before the library's of the same name.
    let uf_of = |id: &str| match profiles.iter().find(|p| p.id == id) {
        Some(own) => Some(own.uf_value).filter(|u| u.is_finite() && *u > 0.0),
        None => crate::library::uf(id),
    };
    let known_uf = uf_of(&kozijn.frame.profile.id);
    let uf_frame = known_uf.unwrap_or(DEFAULT_UF);
    let mut borrowed = false;
    let mut uf_part = |part: Option<&crate::profile::ProfileRef>| {
        let part = part.filter(|p| !p.id.is_empty() && p.id != kozijn.frame.profile.id)?;
        let own = uf_of(&part.id);
        borrowed |= own.is_none();
        own
    };
    // the area (m²) of the parts with a Uf of their own, and that area × Uf
    let mut parts: Vec<(f64, f64)> = divider_areas(kozijn, &g)
        .into_iter()
        .filter_map(|(area, profile)| Some((area / 1e6, uf_part(profile)?)))
        .collect();

    let vakken: std::collections::HashMap<usize, crate::kozijn::Cell> = kozijn.vakken().into_iter().collect();
    let (mut area_glass, mut glass_perimeter, mut ug_area, mut psi_length) = (0.0, 0.0, 0.0, 0.0);
    for cr in &g.cell_rects {
        let Some(cell) = vakken.get(&cr.cell_index) else { continue };
        let fits: Vec<(f64, f64)> = cr
            .fits()
            .map(|fit| match &fit.contours {
                Some(c) if !c.day.segments.is_empty() => (c.day.area().abs(), c.day.perimeter()),
                _ => (fit.day.width * fit.day.height, 2.0 * (fit.day.width + fit.day.height)),
            })
            .collect();
        let lights = if !fits.is_empty() {
            fits
        } else if let Some(c) = cr.opening_contour.as_ref().filter(|c| !c.segments.is_empty()) {
            vec![(c.area().abs(), c.perimeter())]
        } else {
            vec![(cr.rect.width * cr.rect.height, 2.0 * (cr.rect.width + cr.rect.height))]
        };
        if cell.panel_type.is_operable() {
            if let Some(uf) = uf_part(cell.sash_profile.as_ref()) {
                let opening = match cr.opening_contour.as_ref().filter(|c| !c.segments.is_empty()) {
                    Some(c) => c.area().abs(),
                    None => cr.rect.width * cr.rect.height,
                };
                let wood = opening - lights.iter().map(|l| l.0).sum::<f64>();
                parts.push((wood.max(0.0) / 1e6, uf));
            }
        }
        for (area, perimeter) in lights {
            if !(area > 0.0 && perimeter > 0.0) {
                continue;
            }
            area_glass += area / 1e6;
            glass_perimeter += perimeter / 1e3;
            ug_area += area / 1e6 * cell.infill_u_value();
            psi_length += perimeter / 1e3 * cell.glazing.stated_psi().unwrap_or_else(|| psi_of(&cell.glazing.spacer_type));
        }
    }
    let area_glass = area_glass.min(area_total);
    let area_frame = area_total - area_glass;
    let area_parts: f64 = parts.iter().map(|p| p.0).sum();
    let uf_value = if area_frame > 0.0 {
        let share = (area_frame / area_parts.max(f64::MIN_POSITIVE)).min(1.0);
        uf_frame + parts.iter().map(|(area, uf)| area * share * (uf - uf_frame)).sum::<f64>() / area_frame
    } else {
        uf_frame
    };
    let bars = g.cell_rects.iter().filter(|cr| !cr.roeden.is_empty()).filter_map(|cr| vakken.get(&cr.cell_index)?.roeden.as_ref());
    let (bars_addition, bars_kind) = bars.map(bars_addition).fold((0.0, ""), |most, b| if b.0 > most.0 { b } else { most });
    let ug_value = if area_glass > 0.0 { ug_area / area_glass } else { 1.0 };
    let psi_value = if glass_perimeter > 0.0 { psi_length / glass_perimeter } else { 0.0 };

    // EN ISO 10077-1 formula
    let uw_value = if area_total > 0.0 {
        (area_frame * uf_value + area_glass * ug_value + glass_perimeter * psi_value) / area_total + bars_addition
    } else {
        0.0
    };

    let rating = match uw_value {
        v if v < 1.3 => "A",
        v if v < 1.8 => "B",
        v if v < 2.5 => "C",
        _ => "D",
    }
    .to_string();

    let mut notes = Vec::new();
    if bars_addition > 0.0 {
        let amount = format!("{bars_addition:.1}").replace('.', ",");
        notes.push(format!("Roeden ({bars_kind}): Uw is met {amount} W/m\u{00b2}K verhoogd, de vaste toeslag van EN 14351-1 bijlage J voor het hele kozijn"));
    }
    if known_uf.is_none() {
        notes.push("Uf is een standaardwaarde (1,8 W/m\u{00b2}K): het profiel heeft geen eigen waarde".to_string());
    }
    if borrowed {
        notes.push("Een vleugel of tussenstijl heeft een profiel zonder Uf en telt mee met de Uf van het kozijn".to_string());
    }

    ThermalResult {
        uw_value: round2(uw_value),
        uf_value: round2(uf_value),
        ug_value: round2(ug_value),
        psi_value: round3(psi_value),
        area_frame_m2: round3(area_frame),
        area_glass_m2: round3(area_glass),
        area_total_m2: round3(area_total),
        glass_perimeter_m: round2(glass_perimeter),
        bars_addition,
        rating,
        notes,
    }
}

/// Uf of a frame whose profile gives none: softwood of the usual depth.
const DEFAULT_UF: f64 = 1.8;

/// The flat addition to Uw for glazing bars (EN 14351-1 annex J), and the kind
/// of bar it is for: none for a bar stuck on the pane, 0.1 for one cross in the
/// cavity, 0.2 for more, 0.4 for a bar that divides the glass.
fn bars_addition(bars: &crate::roeden::Roeden) -> (f64, &'static str) {
    use crate::roeden::{RoedeKind, RoedePattern};
    let cross = match bars.pattern {
        RoedePattern::Grid => bars.vertical <= 1 && bars.horizontal <= 1,
        // two lines are at most one cross
        RoedePattern::Free => bars.lines.len() <= 2,
        RoedePattern::Fan => false,
    };
    match bars.kind {
        RoedeKind::Applied => (0.0, "opgelegd"),
        RoedeKind::InCavity if cross => (0.1, "\u{00e9}\u{00e9}n kruis tussen het glas"),
        RoedeKind::InCavity => (0.2, "meer kruisen tussen het glas"),
        RoedeKind::Dividing => (0.4, "glasdelend"),
    }
}

/// The face area (mm²) of each mullion and transom of the grid with the profile
/// it is made of. Where two cross, the area counts once.
fn divider_areas<'a>(kozijn: &'a Kozijn, g: &KozijnGeometry2D) -> Vec<(f64, Option<&'a crate::profile::ProfileRef>)> {
    if kozijn.layout.is_some() {
        return vec![]; // a free layout has no profile per divider
    }
    let profiles = kozijn.grid.columns.iter().skip(1).chain(kozijn.grid.rows.iter().skip(1)).map(|d| d.divider_profile.as_ref());
    let faces = g.v_dividers.iter().chain(&g.h_dividers).enumerate().map(|(i, r)| match g.curved_dividers.get(i) {
        Some(c) if !c.segments.is_empty() => crate::roeden::polygon_of(c),
        _ => vec![[r.x, r.y], [r.x + r.width, r.y], [r.x + r.width, r.y + r.height], [r.x, r.y + r.height]],
    });
    let size = |shapes: &[Vec<Vec<[f64; 2]>>]| -> f64 {
        shapes.iter().map(|s| crate::carved_parts::area(&s[0]).abs() - s[1..].iter().map(|h| crate::carved_parts::area(h).abs()).sum::<f64>()).sum()
    };
    let (mut together, mut before) = (vec![], 0.0);
    faces
        .zip(profiles)
        .map(|(mut face, profile)| {
            if crate::carved_parts::area(&face) < 0.0 {
                face.reverse();
            }
            together.push(vec![face]);
            together = crate::carved_parts::joined(std::mem::take(&mut together));
            let now = size(&together);
            let own = now - before;
            before = now;
            (own, profile)
        })
        .collect()
}

/// The area inside the outline of the frame, in mm².
fn outline_area(kozijn: &Kozijn, g: &KozijnGeometry2D) -> f64 {
    let whole = kozijn.frame.outer_width * kozijn.frame.outer_height;
    if let Some(c) = &g.curved_frame {
        return c.outer.area().abs();
    }
    if g.trapezoid_outer.len() >= 3 {
        return crate::carved_parts::area(&g.trapezoid_outer).abs();
    }
    // a stepped frame (melkmeisje): the parts of the layout outside the frame
    let Some(tree) = &kozijn.layout else { return whole };
    if !tree.leaves().iter().any(|v| v.is_buiten()) || g.frame_polygons.is_empty() {
        return whole;
    }
    let quad = |r: &crate::geometry::Rect2D| vec![vec![[r.x, r.y], [r.x + r.width, r.y], [r.x + r.width, r.y + r.height], [r.x, r.y + r.height]]];
    let parts = g
        .frame_polygons
        .iter()
        .map(|p| vec![if crate::carved_parts::area(p) < 0.0 { p.iter().rev().copied().collect() } else { p.clone() }])
        .chain(g.v_dividers.iter().chain(&g.h_dividers).map(quad))
        .chain(g.cell_rects.iter().filter(|c| !c.vulling.as_ref().is_some_and(|v| v.is_buiten())).map(|c| quad(&c.rect)))
        .collect();
    crate::carved_parts::joined(parts).iter().map(|s| crate::carved_parts::area(&s[0]).abs() - s[1..].iter().map(|h| crate::carved_parts::area(h).abs()).sum::<f64>()).sum()
}

/// Ψg of a pane by its spacer: usual values, to be replaced by the maker's.
fn psi_of(spacer: &str) -> f64 {
    match spacer {
        "aluminium" => 0.08,
        "warm-edge" | "warm_edge" => 0.04,
        "super-spacer" | "super_spacer" => 0.03,
        _ => 0.06, // generic default
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

#[cfg(test)]
mod door_panel_tests {
    use super::*;
    use crate::kozijn::PanelType;
    use crate::panel_filling::{FillingType, PanelFilling};

    #[test]
    fn lift_slide_counts_both_daylight_openings() {
        let p: crate::kozijn::Project =
            serde_json::from_str(include_str!("../../docs/Profielcontrole/Wagenmallen.ofs"))
                .unwrap();
        for k in &p.kozijnen[..2] {
            let result = calculate_uw(k, &[]);
            assert_eq!(result.area_glass_m2, 5.432);
            assert_eq!(result.area_frame_m2, 1.928);
            assert_eq!(result.glass_perimeter_m, 13.43);
        }
    }

    /// An arched window has the area under its arch, not of the rectangle round it, and
    /// lights with other glass count by their size.
    #[test]
    fn a_curved_frame_counts_its_own_area_and_each_light_its_own_glass() {
        let mut k = Kozijn::new("Boog", "B1", 1200.0, 1600.0);
        k.frame.shape.shape_type = crate::kozijn::ShapeType::Arched;
        k.frame.shape.arch_height = Some(600.0);
        let r = calculate_uw(&k, &[]);
        assert!((r.area_total_m2 - 1.2 - std::f64::consts::PI * 0.18).abs() < 0.001, "{}", r.area_total_m2);
        assert!((r.area_frame_m2 + r.area_glass_m2 - r.area_total_m2).abs() < 0.002);

        let mut k = Kozijn::new("Twee", "B2", 2000.0, 1000.0);
        k.add_column(400.0);
        k.cells[0].glazing.ug_value = 3.0;
        k.cells[1].glazing.ug_value = 1.0;
        let r = calculate_uw(&k, &[]);
        assert!(r.ug_value > 1.2 && r.ug_value < 1.7, "the small light weighs little: {}", r.ug_value);
        assert_eq!(r.area_total_m2, 2.0);
    }

    /// The library's own Uf counts, and a project's profile of that name goes before it.
    #[test]
    fn uf_comes_from_the_library_or_the_project() {
        let mut k = Kozijn::new("Vast", "B1", 1000.0, 1400.0);
        let mut with = |id: &str, own: &[ProfileDefinition]| {
            k.frame.profile.id = id.into();
            calculate_uw(&k, own)
        };
        let system = with("schuco-aws90si-plus", &[]);
        assert_eq!((system.uf_value, system.notes.len()), (0.71, 0));
        let unknown = with("bestaat-niet", &[]);
        assert_eq!((unknown.uf_value, unknown.notes.len()), (1.8, 1));
        let own = |uf: f64| ProfileDefinition { uf_value: uf, ..profile("schuco-aws90si-plus") };
        assert_eq!(with("schuco-aws90si-plus", &[own(2.5)]).uf_value, 2.5);
        // drawn without a Uf: not a frame that lets no heat through
        assert_eq!(with("schuco-aws90si-plus", &[own(0.0)]).uf_value, 1.8);
    }

    fn profile(id: &str) -> ProfileDefinition {
        serde_json::from_value(serde_json::json!({ "id": id, "name": id, "material": "wood", "width": 67, "depth": 114, "sightline": 50,
            "glazingRebate": 17, "crossSection": [[0, 0], [67, 0], [67, 114], [0, 114]], "ufValue": 1.0, "applicableAs": [] })).unwrap()
    }

    #[test]
    fn a_leaf_and_a_mullion_count_with_their_own_uf() {
        let named = |id: &str| Some(crate::profile::ProfileRef { id: id.into(), name: id.into() });
        let mut k = Kozijn::new("Twee", "B1", 2000.0, 1000.0);
        k.add_column(900.0);
        k.add_row(400.0);
        k.frame.profile.id = "kvt-67x114".into(); // 1.8
        for d in k.grid.columns.iter_mut().chain(&mut k.grid.rows) {
            d.divider_profile = None;
        }
        assert_eq!(calculate_uw(&k, &[]).uf_value, 1.8);
        k.grid.columns[1].divider_profile = named("stijl");
        k.grid.rows[1].divider_profile = named("dorpel");
        let own = |a: f64, b: f64| [ProfileDefinition { uf_value: a, ..profile("stijl") }, ProfileDefinition { uf_value: b, ..profile("dorpel") }];
        let g = compute_2d_geometry(&k);
        let (v, h) = (&g.v_dividers[0], &g.h_dividers[0]);
        let r = calculate_uw(&k, &own(1.0, 1.0));
        let faces = (v.width * v.height + h.width * h.height - v.width * h.height) / 1e6;
        let expected = 1.8 - 0.8 * faces / r.area_frame_m2;
        assert!((r.uf_value - expected).abs() < 0.006, "{} {expected}", r.uf_value);

        let mut turn = Kozijn::new("Raam", "B2", 1000.0, 1000.0);
        turn.frame.profile.id = "kvt-67x114".into();
        turn.cells[0].panel_type = PanelType::Turn;
        turn.cells[0].sash_profile = named("stijl");
        let r = calculate_uw(&turn, &own(1.0, 1.0));
        assert!(r.uf_value > 1.0 && r.uf_value < 1.8 && r.notes.is_empty(), "{r:?}");
        let r = calculate_uw(&turn, &[]);
        assert_eq!((r.uf_value, r.notes.len()), (1.8, 1), "a leaf without a Uf takes the frame's, and says so");
    }

    #[test]
    fn glazing_bars_add_what_the_product_standard_says() {
        use crate::roeden::{RoedeKind, RoedePattern, Roeden};
        let mut k = Kozijn::new("Vast", "B1", 1000.0, 1400.0);
        k.frame.profile.id = "kvt-67x114".into();
        let plain = calculate_uw(&k, &[]).uw_value;
        let mut with = |kind, vertical, horizontal| {
            k.cells[0].roeden = Some(Roeden { pattern: RoedePattern::Grid, kind, width_mm: 22.0, vertical, horizontal, rays: 0, rings: 0, lines: vec![] });
            let r = calculate_uw(&k, &[]);
            assert!((r.uw_value - plain - r.bars_addition).abs() < 0.011);
            assert_eq!(r.notes.len(), (r.bars_addition > 0.0) as usize);
            r.bars_addition
        };
        assert_eq!(with(RoedeKind::Applied, 3, 3), 0.0);
        assert_eq!(with(RoedeKind::InCavity, 1, 1), 0.1);
        assert_eq!(with(RoedeKind::InCavity, 2, 1), 0.2);
        assert_eq!(with(RoedeKind::Dividing, 0, 1), 0.4);
        assert_eq!(with(RoedeKind::Dividing, 0, 0), 0.0, "a pattern without a bar adds nothing");
    }

    #[test]
    fn the_psi_of_the_supplier_goes_before_the_usual_one() {
        let mut k = Kozijn::new("Vast", "B1", 1000.0, 1400.0);
        assert_eq!(calculate_uw(&k, &[]).psi_value, 0.04);
        k.cells[0].glazing.psi_value = Some(0.032);
        assert_eq!(calculate_uw(&k, &[]).psi_value, 0.032);
        k.cells[0].glazing.psi_value = Some(32.0);
        assert_eq!(calculate_uw(&k, &[]).psi_value, 0.04);
    }

    #[test]
    fn a_leaf_makes_the_glass_smaller() {
        let fixed = Kozijn::new("Vast", "B1", 1000.0, 1400.0);
        let mut turn = fixed.clone();
        turn.cells[0].panel_type = PanelType::Turn;
        let (a, b) = (calculate_uw(&fixed, &[]), calculate_uw(&turn, &[]));
        assert!(b.area_glass_m2 < a.area_glass_m2 && b.uw_value > a.uw_value);
    }

    fn door(panel_u: Option<f64>) -> Kozijn {
        let mut k = Kozijn::new("Deur", "D01", 1000.0, 2300.0);
        k.cells[0].panel_type = PanelType::Door;
        k.cells[0].panel_filling = panel_u.map(|u_value| PanelFilling {
            filling_type: FillingType::DoorPanel,
            u_value,
            ..Default::default()
        });
        k
    }

    /// A door whose leaf holds a panel is as warm as its panel, not as its glass (#14).
    #[test]
    fn a_door_with_a_panel_counts_the_panel_and_not_the_glass() {
        let glazed = calculate_uw(&door(None), &[]);
        let better = calculate_uw(&door(Some(0.6)), &[]);
        let worse = calculate_uw(&door(Some(1.8)), &[]);
        assert_eq!(glazed.ug_value, 1.0);
        assert_eq!((better.ug_value, worse.ug_value), (0.6, 1.8));
        assert!(better.uw_value < glazed.uw_value && glazed.uw_value < worse.uw_value);
    }

    /// The filling of a cell that is not a door asks nothing of the calculation.
    #[test]
    fn a_filling_left_on_a_window_does_not_count() {
        let mut k = door(Some(0.6));
        k.cells[0].panel_type = PanelType::TurnTilt;
        assert_eq!(calculate_uw(&k, &[]).ug_value, 1.0);
    }
}
