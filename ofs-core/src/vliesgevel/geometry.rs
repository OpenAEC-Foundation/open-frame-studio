use serde::{Deserialize, Serialize};

use crate::vliesgevel::{Axis, Vliesgevel};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VliesgevelGeometry2D {
    pub overall_width: f64,
    pub overall_height: f64,
    pub mullion_rects: Vec<Rect>,
    pub transom_rects: Vec<Rect>,
    pub panel_rects: Vec<PanelRect>,
    /// The bays centre to centre, from the left and from the bottom
    pub column_sizes: Vec<f64>,
    pub row_sizes: Vec<f64>,
    /// What lies outside the usual limits
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub col: usize,
    pub row: usize,
    pub panel_type: String,
}

pub fn compute_vliesgevel_2d(vg: &Vliesgevel) -> VliesgevelGeometry2D {
    let mw = vg.mullion_width;
    let tw = vg.transom_width;

    // Mullion rectangles (full height)
    let lines = vg.mullions.iter().map(|m| m.x_position - mw / 2.0);
    let mullion_rects: Vec<Rect> = [0.0].into_iter().chain(lines).chain([vg.overall_width - mw]).map(|x| Rect {
        x,
        y: 0.0,
        width: mw,
        height: vg.overall_height,
    }).collect();

    // Transom rectangles (span between mullions / edges)
    let lines = vg.transoms.iter().map(|t| t.y_position - tw / 2.0);
    let transom_rects: Vec<Rect> = [0.0].into_iter().chain(lines).chain([vg.overall_height - tw]).map(|y| Rect {
        x: 0.0,
        y,
        width: vg.overall_width,
        height: tw,
    }).collect();

    // Panel rectangles
    let col_zones = vg.column_zones();
    let row_zones = vg.row_zones();
    let mut panel_rects = Vec::new();

    for panel in &vg.panels {
        if panel.col < col_zones.len() && panel.row < row_zones.len() {
            let (x1, x2) = col_zones[panel.col];
            let (y1, y2) = row_zones[panel.row];
            panel_rects.push(PanelRect {
                x: x1,
                y: y1,
                width: (x2 - x1).max(0.0),
                height: (y2 - y1).max(0.0),
                col: panel.col,
                row: panel.row,
                panel_type: format!("{:?}", panel.panel_type),
            });
        }
    }

    VliesgevelGeometry2D {
        overall_width: vg.overall_width,
        overall_height: vg.overall_height,
        mullion_rects,
        transom_rects,
        panel_rects,
        column_sizes: vg.bays(Axis::Mullion),
        row_sizes: vg.bays(Axis::Transom),
        warnings: super::validation::validate_vliesgevel(vg).iter().map(|e| e.to_string().replace('.', ",")).collect(),
    }
}
