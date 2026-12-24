use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::hardware::HardwareSet;
use crate::kozijn::{Glazing, Material, OpeningDirection, Placement};
use crate::profile::ProfileRef;

/// A curtain wall (vliesgevel) — non-load-bearing facade hung from the building structure.
/// Unlike a Kozijn, it has no outer frame border; mullions and transoms define the grid directly.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Vliesgevel {
    pub id: Uuid,
    pub name: String,
    pub mark: String,
    /// Overall facade width in mm
    pub overall_width: f64,
    /// Overall facade height in mm
    pub overall_height: f64,
    pub material: Material,
    /// Default profile for mullions (vertical members)
    pub mullion_profile: ProfileRef,
    /// Default profile for transoms (horizontal members)
    pub transom_profile: ProfileRef,
    /// Profile face width for mullions in mm
    pub mullion_width: f64,
    /// Profile face width for transoms in mm
    pub transom_width: f64,
    /// Vertical member lines (mullions), sorted by x_position
    pub mullions: Vec<MullionLine>,
    /// Horizontal member lines (transoms), sorted by y_position
    pub transoms: Vec<TransomLine>,
    /// Panels filling the grid cells (row-major: row * num_cols + col)
    pub panels: Vec<CurtainPanel>,
    #[serde(default)]
    pub placement: Placement,
    /// Structural system type (stick, unitised, semi-unitised)
    #[serde(default)]
    pub structural_type: Option<StructuralType>,
    /// Thermal break width in mm (for aluminum profiles)
    #[serde(default)]
    pub thermal_break_width: Option<f64>,
    /// The curtain wall system; without one the section is a general one
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system: Option<super::system::ChosenSystem>,
}

/// Which members: the mullions along the width, or the transoms up the height.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Axis {
    Mullion,
    Transom,
}

/// A vertical mullion line in the curtain wall grid.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MullionLine {
    /// X position in mm from the left edge
    pub x_position: f64,
    /// Override profile (None = use default mullion_profile)
    pub profile: Option<ProfileRef>,
    /// Anchor points connecting to building structure
    #[serde(default)]
    pub anchors: Vec<AnchorPoint>,
}

/// A horizontal transom line in the curtain wall grid.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransomLine {
    /// Y position in mm from the bottom edge
    pub y_position: f64,
    /// Override profile (None = use default transom_profile)
    pub profile: Option<ProfileRef>,
    /// Anchor points
    #[serde(default)]
    pub anchors: Vec<AnchorPoint>,
}

/// An anchor/fixing point connecting mullion/transom to building structure.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnchorPoint {
    /// Position along the member in mm
    pub position_along: f64,
    pub anchor_type: AnchorType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StructuralType {
    Stick,
    Unitised,
    SemiUnitised,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnchorType {
    Spigot,
    Bolted,
    Welded,
    Bracket,
}

/// A single panel in the curtain wall grid.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurtainPanel {
    /// Column index (0 = leftmost zone)
    pub col: usize,
    /// Row index (0 = bottom zone)
    pub row: usize,
    pub panel_type: CurtainPanelType,
    pub glazing: Option<Glazing>,
    /// For operable panels (rare in curtain walls)
    #[serde(default)]
    pub opening_direction: Option<OpeningDirection>,
    #[serde(default)]
    pub hardware_set: Option<HardwareSet>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CurtainPanelType {
    Glass,
    OpaquePanel,
    SpandrelPanel,
    Ventilation,
    Door,
    OpenableWindow,
}

impl CurtainPanelType {
    pub fn label_nl(&self) -> &'static str {
        match self {
            Self::Glass => "Glas",
            Self::OpaquePanel => "Dicht paneel",
            Self::SpandrelPanel => "Borstwering",
            Self::Ventilation => "Ventilatie",
            Self::Door => "Deur",
            Self::OpenableWindow => "Draairaam",
        }
    }

    pub fn is_glazed(&self) -> bool {
        matches!(self, Self::Glass | Self::OpenableWindow)
    }

    pub fn is_operable(&self) -> bool {
        matches!(self, Self::Door | Self::OpenableWindow)
    }
}

impl Default for CurtainPanel {
    fn default() -> Self {
        Self {
            col: 0,
            row: 0,
            panel_type: CurtainPanelType::Glass,
            glazing: Some(Glazing::default()),
            opening_direction: None,
            hardware_set: None,
        }
    }
}

impl Vliesgevel {
    /// Number of vertical zones (columns) = mullions.len() + 1
    pub fn num_cols(&self) -> usize {
        self.mullions.len() + 1
    }

    /// Number of horizontal zones (rows) = transoms.len() + 1
    pub fn num_rows(&self) -> usize {
        self.transoms.len() + 1
    }

    /// Get the X boundaries of each column zone, between the mullions. Those at
    /// the edges lie within the overall width.
    /// Returns (start_x, end_x) pairs for each column.
    pub fn column_zones(&self) -> Vec<(f64, f64)> {
        let mut zones = Vec::new();
        let mut x = self.mullion_width;
        for m in &self.mullions {
            zones.push((x, m.x_position - self.mullion_width / 2.0));
            x = m.x_position + self.mullion_width / 2.0;
        }
        zones.push((x, self.overall_width - self.mullion_width));
        zones
    }

    /// Get the Y boundaries of each row zone, between the transoms. Those at
    /// the bottom and the top lie within the overall height.
    /// Returns (start_y, end_y) pairs for each row.
    pub fn row_zones(&self) -> Vec<(f64, f64)> {
        let mut zones = Vec::new();
        let mut y = self.transom_width;
        for t in &self.transoms {
            zones.push((y, t.y_position - self.transom_width / 2.0));
            y = t.y_position + self.transom_width / 2.0;
        }
        zones.push((y, self.overall_height - self.transom_width));
        zones
    }

    /// Get panel at grid position
    pub fn panel_at(&self, col: usize, row: usize) -> Option<&CurtainPanel> {
        self.panels.iter().find(|p| p.col == col && p.row == row)
    }

    /// Get mutable panel at grid position
    pub fn panel_at_mut(&mut self, col: usize, row: usize) -> Option<&mut CurtainPanel> {
        self.panels.iter_mut().find(|p| p.col == col && p.row == row)
    }

    /// Rebuild panels after grid changes.
    /// Preserves existing panels where possible, adds defaults for new cells.
    pub fn rebuild_panels(&mut self) {
        let nc = self.num_cols();
        let nr = self.num_rows();
        let mut new_panels = Vec::with_capacity(nc * nr);

        for row in 0..nr {
            for col in 0..nc {
                if let Some(existing) = self.panels.iter().find(|p| p.col == col && p.row == row) {
                    new_panels.push(existing.clone());
                } else {
                    new_panels.push(CurtainPanel {
                        col,
                        row,
                        ..CurtainPanel::default()
                    });
                }
            }
        }
        self.panels = new_panels;
    }

    pub fn size(&self, axis: Axis) -> f64 {
        match axis { Axis::Mullion => self.overall_width, Axis::Transom => self.overall_height }
    }

    pub fn face(&self, axis: Axis) -> f64 {
        match axis { Axis::Mullion => self.mullion_width, Axis::Transom => self.transom_width }
    }

    /// The centres of the members between the edges, along their axis.
    pub fn positions(&self, axis: Axis) -> Vec<f64> {
        match axis {
            Axis::Mullion => self.mullions.iter().map(|m| m.x_position).collect(),
            Axis::Transom => self.transoms.iter().map(|t| t.y_position).collect(),
        }
    }

    pub(super) fn set_position(&mut self, axis: Axis, index: usize, to: f64) {
        match axis {
            Axis::Mullion => self.mullions[index].x_position = to,
            Axis::Transom => self.transoms[index].y_position = to,
        }
    }

    fn insert_line(&mut self, axis: Axis, index: usize, at: f64) {
        match axis {
            Axis::Mullion => self.mullions.insert(index, MullionLine { x_position: at, profile: None, anchors: vec![] }),
            Axis::Transom => self.transoms.insert(index, TransomLine { y_position: at, profile: None, anchors: vec![] }),
        }
    }

    /// Keep the first members, or add some at the end. The caller places them.
    pub(super) fn set_line_count(&mut self, axis: Axis, count: usize) {
        match axis {
            Axis::Mullion => self.mullions.truncate(count),
            Axis::Transom => self.transoms.truncate(count),
        }
        for i in self.positions(axis).len()..count {
            self.insert_line(axis, i, 0.0);
        }
        self.rebuild_panels();
    }

    /// A member at this position. The cells it runs through fall in two with the
    /// same filling; a door or a window stays one, with glass beside or above it.
    pub(super) fn add_line(&mut self, axis: Axis, at: f64) {
        let lines = self.positions(axis);
        let index = lines.iter().position(|p| *p > at).unwrap_or(lines.len());
        self.insert_line(axis, index, at);
        let mut second = Vec::new();
        for panel in &mut self.panels {
            let place = panel.place(axis);
            if place == index {
                let mut half = if panel.panel_type.is_operable() {
                    CurtainPanel { col: panel.col, row: panel.row, ..CurtainPanel::default() }
                } else {
                    panel.clone()
                };
                *half.place_mut(axis) = index + 1;
                second.push(half);
            } else if place > index {
                *panel.place_mut(axis) += 1;
            }
        }
        self.panels.extend(second);
        self.rebuild_panels();
    }

    /// Take a member out. Of the two cells that become one the left or lower
    /// filling stays, unless only the other one opens.
    pub(super) fn remove_line(&mut self, axis: Axis, index: usize) {
        match axis {
            Axis::Mullion => { self.mullions.remove(index); }
            Axis::Transom => { self.transoms.remove(index); }
        }
        let old = std::mem::take(&mut self.panels);
        let opens = |col: usize, row: usize| old.iter().any(|p| p.col == col && p.row == row && p.panel_type.is_operable());
        for mut panel in old.iter().cloned() {
            let place = panel.place(axis);
            if place == index || place == index + 1 {
                let at = |i: usize| match axis {
                    Axis::Mullion => opens(i, panel.row),
                    Axis::Transom => opens(panel.col, i),
                };
                let second = !at(index) && at(index + 1);
                if (place == index + 1) != second { continue; }
            }
            if place > index {
                *panel.place_mut(axis) -= 1;
            }
            self.panels.push(panel);
        }
        self.rebuild_panels();
    }
}

impl CurtainPanel {
    fn place(&self, axis: Axis) -> usize {
        match axis { Axis::Mullion => self.col, Axis::Transom => self.row }
    }

    fn place_mut(&mut self, axis: Axis) -> &mut usize {
        match axis { Axis::Mullion => &mut self.col, Axis::Transom => &mut self.row }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kozijn::{Material, WoodType};

    fn make_test_vliesgevel() -> Vliesgevel {
        Vliesgevel {
            id: Uuid::new_v4(),
            name: "Test vliesgevel".into(),
            mark: "VG01".into(),
            overall_width: 6000.0,
            overall_height: 3600.0,
            material: Material::Aluminum,
            mullion_profile: ProfileRef::default_frame(),
            transom_profile: ProfileRef::default_frame(),
            mullion_width: 50.0,
            transom_width: 50.0,
            mullions: vec![
                MullionLine { x_position: 1500.0, profile: None, anchors: vec![] },
                MullionLine { x_position: 3000.0, profile: None, anchors: vec![] },
                MullionLine { x_position: 4500.0, profile: None, anchors: vec![] },
            ],
            transoms: vec![
                TransomLine { y_position: 1200.0, profile: None, anchors: vec![] },
                TransomLine { y_position: 2400.0, profile: None, anchors: vec![] },
            ],
            panels: vec![],
            placement: Placement::default(),
            structural_type: None,
            thermal_break_width: None,
            system: None,
        }
    }

    #[test]
    fn test_grid_zones() {
        let vg = make_test_vliesgevel();
        assert_eq!(vg.num_cols(), 4); // 3 mullions -> 4 zones
        assert_eq!(vg.num_rows(), 3); // 2 transoms -> 3 zones

        let cols = vg.column_zones();
        assert_eq!(cols.len(), 4);
        assert_eq!(cols[0], (50.0, 1475.0)); // behind the edge mullion, to 1500 - 50/2
        assert_eq!(cols[3], (4525.0, 5950.0));

        let rows = vg.row_zones();
        assert_eq!(rows, [(50.0, 1175.0), (1225.0, 2375.0), (2425.0, 3550.0)]);
    }

    #[test]
    fn test_rebuild_panels() {
        let mut vg = make_test_vliesgevel();
        vg.rebuild_panels();
        assert_eq!(vg.panels.len(), 12); // 4 cols x 3 rows
    }

    #[test]
    fn test_add_remove_mullion() {
        let mut vg = make_test_vliesgevel();
        vg.rebuild_panels();
        assert_eq!(vg.num_cols(), 4);

        vg.add_line(Axis::Mullion, 2250.0);
        assert_eq!(vg.num_cols(), 5);
        assert_eq!(vg.panels.len(), 15); // 5 x 3

        vg.remove_line(Axis::Mullion, 0);
        assert_eq!(vg.num_cols(), 4);
        assert_eq!(vg.panels.len(), 12); // 4 x 3
    }
}
