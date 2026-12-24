use serde::{Deserialize, Serialize};

use crate::production::{
    BomItem, CutListItem, GasketListItem, GasketType, GlassListItem, MemberType,
};
use crate::vliesgevel::Vliesgevel;

const SAW_KERF_MM: f64 = 4.0;
/// Without a system: the glass is smaller than the daylight.
const GLASS_CLEARANCE_MM: f64 = 4.0;
const GASKET_OVERLAP_MM: f64 = 20.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VliesgevelProductionData {
    pub mark: String,
    pub name: String,
    pub mullion_list: Vec<CutListItem>,
    pub transom_list: Vec<CutListItem>,
    pub glass_list: Vec<GlassListItem>,
    pub gasket_list: Vec<GasketListItem>,
    pub bom: Vec<BomItem>,
}

pub fn compute_vliesgevel_production(vg: &Vliesgevel) -> VliesgevelProductionData {
    let mark = &vg.mark;
    let mut mullion_list = Vec::new();
    let mut transom_list = Vec::new();
    let mut glass_list = Vec::new();
    let mut gasket_list = Vec::new();

    // Mullions: full height, miter cut at 45 degrees (aluminum)
    for (i, m) in vg.mullions.iter().enumerate() {
        let net = vg.overall_height;
        mullion_list.push(CutListItem {
            piece_id: format!("{}-M{}", mark, i + 1),
            member_type: MemberType::DividerV,
            profile_name: m
                .profile
                .as_ref()
                .map(|p| p.name.clone())
                .unwrap_or_else(|| vg.mullion_profile.name.clone()),
            material: vg.material.label_nl().into(),
            net_length_mm: net,
            gross_length_mm: net + 2.0 * SAW_KERF_MM,
            miter_left_deg: 90.0,
            miter_right_deg: 90.0,
            quantity: 1,
            arc: None,
            profile_side: None,
            start_cope_radius_mm: None,
            end_cope_radius_mm: None,
            divider_start: None,
            divider_end: None,
            masonry_notches: Vec::new(),
            blank_mm: None,
            tenoning_length_mm: None,
        });
    }

    // Edge mullions (left + right border)
    for (id_suffix, member_type) in [
        ("ML", MemberType::FrameLeft),
        ("MR", MemberType::FrameRight),
    ] {
        let net = vg.overall_height;
        mullion_list.push(CutListItem {
            piece_id: format!("{}-{}", mark, id_suffix),
            member_type,
            profile_name: vg.mullion_profile.name.clone(),
            material: vg.material.label_nl().into(),
            net_length_mm: net,
            gross_length_mm: net + 2.0 * SAW_KERF_MM,
            miter_left_deg: 90.0,
            miter_right_deg: 90.0,
            quantity: 1,
            arc: None,
            profile_side: None,
            start_cope_radius_mm: None,
            end_cope_radius_mm: None,
            divider_start: None,
            divider_end: None,
            masonry_notches: Vec::new(),
            blank_mm: None,
            tenoning_length_mm: None,
        });
    }

    // Transoms: span between mullions in each zone
    let col_zones = vg.column_zones();
    for (i, t) in vg.transoms.iter().enumerate() {
        for (col, (x1, x2)) in col_zones.iter().enumerate() {
            let net = x2 - x1;
            if net > 0.0 {
                transom_list.push(CutListItem {
                    piece_id: format!("{}-T{}-{}", mark, i + 1, col + 1),
                    member_type: MemberType::DividerH,
                    profile_name: t
                        .profile
                        .as_ref()
                        .map(|p| p.name.clone())
                        .unwrap_or_else(|| vg.transom_profile.name.clone()),
                    material: vg.material.label_nl().into(),
                    net_length_mm: net,
                    gross_length_mm: net + 2.0 * SAW_KERF_MM,
                    miter_left_deg: 90.0,
                    miter_right_deg: 90.0,
                    quantity: 1,
                    arc: None,
                    profile_side: None,
                    start_cope_radius_mm: None,
                    end_cope_radius_mm: None,
                    divider_start: None,
                    divider_end: None,
                    masonry_notches: Vec::new(),
                    blank_mm: None,
                    tenoning_length_mm: None,
                });
            }
        }
    }

    // Top + bottom transoms (edge transoms)
    for (id_suffix, member_type) in [
        ("TB", MemberType::FrameBottom),
        ("TT", MemberType::FrameTop),
    ] {
        for (col, (x1, x2)) in col_zones.iter().enumerate() {
            let net = x2 - x1;
            if net > 0.0 {
                transom_list.push(CutListItem {
                    piece_id: format!("{}-{}-{}", mark, id_suffix, col + 1),
                    member_type,
                    profile_name: vg.transom_profile.name.clone(),
                    material: vg.material.label_nl().into(),
                    net_length_mm: net,
                    gross_length_mm: net + 2.0 * SAW_KERF_MM,
                    miter_left_deg: 90.0,
                    miter_right_deg: 90.0,
                    quantity: 1,
                    arc: None,
                    profile_side: None,
                    start_cope_radius_mm: None,
                    end_cope_radius_mm: None,
                    divider_start: None,
                    divider_end: None,
                    masonry_notches: Vec::new(),
                    blank_mm: None,
                    tenoning_length_mm: None,
                });
            }
        }
    }

    // Panels: glass or opaque. In a known system the glass reaches behind the plate.
    let beyond = vg.known_system().map_or(-GLASS_CLEARANCE_MM, |s| s.glass_bite);
    let row_zones = vg.row_zones();
    for panel in &vg.panels {
        if panel.col >= col_zones.len() || panel.row >= row_zones.len() {
            continue;
        }
        let (x1, x2) = col_zones[panel.col];
        let (y1, y2) = row_zones[panel.row];
        let pw = (x2 - x1).max(0.0);
        let ph = (y2 - y1).max(0.0);

        if panel.panel_type.is_glazed() {
            let gw = pw + 2.0 * beyond;
            let gh = ph + 2.0 * beyond;
            if gw > 0.0 && gh > 0.0 {
                let glazing = panel.glazing.as_ref();
                glass_list.push(GlassListItem {
                    cut_contour: None,
                    piece_id: format!("{}-G{}-{}", vg.mark, panel.row + 1, panel.col + 1),
                    cell_index: panel.row * vg.num_cols() + panel.col,
                    glass_type: glazing
                        .map(|g| g.glass_type.clone())
                        .unwrap_or("HR++".into()),
                    width_mm: gw,
                    height_mm: gh,
                    thickness_mm: glazing.map(|g| g.thickness_mm).unwrap_or(24.0),
                    ug_value: glazing.map(|g| g.ug_value).unwrap_or(1.0),
                    area_m2: (gw * gh) / 1e6,
                    quantity: 1,
                    production_ready: true,
                    production_issue: None,
                });

                // Glazing gaskets per panel
                let perimeter = 2.0 * (gw + gh) + GASKET_OVERLAP_MM;
                gasket_list.push(GasketListItem {
                    reference: None,
                    gasket_type: GasketType::GlazingInner,
                    length_mm: perimeter,
                    quantity: 1,
                });
                gasket_list.push(GasketListItem {
                    reference: None,
                    gasket_type: GasketType::GlazingOuter,
                    length_mm: perimeter,
                    quantity: 1,
                });
            }
        }
    }

    // BOM
    let mut bom = Vec::new();
    let total_mullion_m: f64 = mullion_list
        .iter()
        .map(|c| c.gross_length_mm / 1000.0)
        .sum();
    let total_transom_m: f64 = transom_list
        .iter()
        .map(|c| c.gross_length_mm / 1000.0)
        .sum();
    bom.push(BomItem {
        category: "Stijlprofiel".into(),
        description: vg.mullion_profile.name.clone(),
        unit: "m".into(),
        quantity: total_mullion_m,
    });
    bom.push(BomItem {
        category: "Regelprofiel".into(),
        description: vg.transom_profile.name.clone(),
        unit: "m".into(),
        quantity: total_transom_m,
    });

    if let Some(system) = vg.known_system() {
        let lengths: Vec<f64> = mullion_list.iter().chain(&transom_list).map(|c| c.net_length_mm).collect();
        let metres = lengths.iter().sum::<f64>() / 1000.0;
        // one at either end, and none further apart than this
        let screws = |spacing: f64| lengths.iter().map(|l| (l / spacing).ceil() + 1.0).sum::<f64>();
        let mut line = |category: &str, article: Option<&String>, unit: &str, quantity: f64| bom.push(BomItem {
            category: category.into(),
            description: article.map_or_else(|| system.name.clone(), |a| format!("{} {a}", system.name)),
            unit: unit.into(),
            quantity,
        });
        line("Klemlijst", system.plate_article.as_ref(), "m", metres);
        line("Afdekkap", None, "m", metres);
        if let Some(article) = &system.base_article {
            line("Grondprofiel", Some(article), "m", metres);
        }
        if let Some(spacing) = system.plate_screw_spacing {
            line("Schroef klemlijst", None, "st", screws(spacing));
        }
        if let Some(spacing) = system.base_screw_spacing {
            line("Schroef grondprofiel", None, "st", screws(spacing));
        }
    }

    let total_glass_m2: f64 = glass_list.iter().map(|g| g.area_m2).sum();
    if total_glass_m2 > 0.0 {
        bom.push(BomItem {
            category: "Glas".into(),
            description: glass_list
                .first()
                .map(|g| g.glass_type.clone())
                .unwrap_or_default(),
            unit: "m2".into(),
            quantity: total_glass_m2,
        });
    }

    let total_gasket_m: f64 = gasket_list.iter().map(|g| g.length_mm / 1000.0).sum();
    bom.push(BomItem {
        category: "Rubber".into(),
        description: "EPDM afdichting".into(),
        unit: "m".into(),
        quantity: total_gasket_m,
    });

    VliesgevelProductionData {
        mark: vg.mark.clone(),
        name: vg.name.clone(),
        mullion_list,
        transom_list,
        glass_list,
        gasket_list,
        bom,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vliesgevel::grid::create_regular_grid;

    #[test]
    fn test_production_regular_grid() {
        let vg = create_regular_grid(6000.0, 3600.0, 1500.0, 1200.0);
        let prod = compute_vliesgevel_production(&vg);

        // 3 inner mullions + 2 edge mullions = 5
        assert_eq!(prod.mullion_list.len(), 5);

        // 2 inner transoms * 4 zones + 2 edge transoms * 4 zones = 16
        assert_eq!(prod.transom_list.len(), 16);

        // 12 glass panels (4 x 3)
        assert_eq!(prod.glass_list.len(), 12);

        // the pane at the corner fits between the edge members, with its clearance
        assert_eq!((prod.glass_list[0].width_mm, prod.glass_list[0].height_mm), (1417.0, 1117.0));
        let edge = prod.transom_list.iter().find(|t| t.piece_id == "VG01-TB-1").unwrap();
        assert_eq!(edge.net_length_mm, 1425.0);

        // Each glass has inner + outer gasket = 24
        assert_eq!(prod.gasket_list.len(), 24);

        assert!(!prod.bom.is_empty());
    }
}
