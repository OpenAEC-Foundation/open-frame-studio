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
    /// What the value leaves out, to be judged by hand.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

/// Calculate Uw-value according to EN ISO 10077-1
///
/// Formula: Uw = (ΣAf×Uf + ΣAg×Ug + Σlg×Ψg) / (ΣAf + ΣAg)
///
/// Every light counts with its own area, perimeter, Ug and spacer, taken from
/// the drawn daylight openings: an arch is not the rectangle round it, and the
/// timber of a leaf counts as frame. Uf is the one value of the frame profile.
pub fn calculate_uw(kozijn: &Kozijn, profiles: &[ProfileDefinition]) -> ThermalResult {
    let g = compute_2d_geometry(kozijn);
    let area_total = outline_area(kozijn, &g) / 1e6;

    // Look up Uf from profile library
    let uf_value = profiles
        .iter()
        .find(|p| p.id == kozijn.frame.profile.id)
        .map(|p| p.uf_value)
        .unwrap_or(1.8); // default wood

    let vakken: std::collections::HashMap<usize, crate::kozijn::Cell> = kozijn.vakken().into_iter().collect();
    let (mut area_glass, mut glass_perimeter, mut ug_area, mut psi_length) = (0.0, 0.0, 0.0, 0.0);
    for cr in &g.cell_rects {
        let Some(cell) = vakken.get(&cr.cell_index) else { continue };
        let fits: Vec<(f64, f64)> = cr
            .fit
            .iter()
            .chain(&cr.second_fit)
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
        for (area, perimeter) in lights {
            if !(area > 0.0 && perimeter > 0.0) {
                continue;
            }
            area_glass += area / 1e6;
            glass_perimeter += perimeter / 1e3;
            ug_area += area / 1e6 * cell.infill_u_value();
            psi_length += perimeter / 1e3 * psi_of(&cell.glazing.spacer_type);
        }
    }
    let area_glass = area_glass.min(area_total);
    let area_frame = area_total - area_glass;
    let ug_value = if area_glass > 0.0 { ug_area / area_glass } else { 1.0 };
    let psi_value = if glass_perimeter > 0.0 { psi_length / glass_perimeter } else { 0.0 };

    // EN ISO 10077-1 formula
    let uw_value = if area_total > 0.0 {
        (area_frame * uf_value + area_glass * ug_value + glass_perimeter * psi_value) / area_total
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
    if vakken.values().any(|c| c.roeden.is_some()) {
        notes.push("Roeden zijn niet meegeteld: tel de toeslag van EN 14351-1 bijlage J erbij (tot 0,4 W/m\u{00b2}K)".to_string());
    }
    if !profiles.iter().any(|p| p.id == kozijn.frame.profile.id) {
        notes.push("Uf is een standaardwaarde (1,8 W/m\u{00b2}K): het profiel heeft geen eigen waarde".to_string());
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
        rating,
        notes,
    }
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
