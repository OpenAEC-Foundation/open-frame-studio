use crate::kozijn::{Cell, Kozijn, OpeningDirection, PanelType, Project, ShapeType};
use crate::layout::{compute_layout_geometry, LayoutRect, VakNode, Vakvulling};
use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Variant {
    mark: String,
    width: u32,
    height: u32,
    x: f64,
    y: f64,
    z: f64,
    #[serde(default)]
    scan_layout: Option<VakNode>,
}

// Import the reviewed leaf order, never copy a source leaf's hardware or machining.
fn apply_scan(k: &mut Kozijn, node: VakNode) -> Result<(), String> {
    fn validate(
        node: &VakNode,
        depth: usize,
        ids: &mut std::collections::HashSet<String>,
    ) -> Result<(), String> {
        let id = match node {
            VakNode::Split { id, children, .. } => {
                if depth >= 12 || !(2..=21).contains(&children.len()) {
                    return Err("Te veel onderverdelingen".into());
                }
                for c in children {
                    if !(1.0..=12000.0).contains(&c.size) {
                        return Err("Ongeldige vakmaat".into());
                    }
                    validate(&c.node, depth + 1, ids)?;
                }
                id
            }
            VakNode::Leaf { id, .. } => id,
        };
        let key = id
            .as_ref()
            .filter(|s| !s.is_empty() && s.len() <= 80)
            .ok_or("Vakidentiteit ontbreekt")?;
        if !ids.insert(key.clone()) || ids.len() > 400 {
            return Err("Dubbele of te veel vakidentiteiten".into());
        }
        Ok(())
    }
    if k.frame.shape.shape_type != ShapeType::Rectangular {
        return Err("Kies een rechthoekig basismerk".into());
    }
    validate(&node, 0, &mut Default::default())?;
    let fw = k.frame.frame_width;
    let rect = LayoutRect {
        x: fw,
        y: fw,
        width: k.inner_width(),
        height: k.inner_height(),
    };
    let geom = compute_layout_geometry(&node, rect, k.layout_divider_width());
    if geom.leaves.is_empty() || geom.leaves.len() > 200 {
        return Err("Controleer aantal vakken".into());
    }
    let mut cells = Vec::new();
    let mut settings = serde_json::json!({});
    for leaf in geom.leaves {
        if leaf.leaf_index != cells.len() || leaf.rect.width < 40. || leaf.rect.height < 40. {
            return Err("Vak is te klein voor het gekozen profiel".into());
        }
        let (kind, side, out) = match leaf.vulling {
            Vakvulling::Glas { .. } => (PanelType::FixedGlass, None, None),
            Vakvulling::Deur {
                hinge_side,
                opens_outward,
                ..
            } => (PanelType::Door, hinge_side, opens_outward),
            Vakvulling::Raam {
                open_type,
                hinge_side,
                opens_outward,
                ..
            } => {
                let kind = match open_type.as_str() {
                    "draai" => PanelType::Turn,
                    "draaikiep" => PanelType::TurnTilt,
                    "valraam" => PanelType::Tilt,
                    "uitzet" => PanelType::TopHung,
                    _ => return Err("Onbekend draaisymbool".into()),
                };
                (kind, hinge_side, opens_outward)
            }
            _ => return Err("Niet ondersteunde scanvulling".into()),
        };
        if matches!(
            kind,
            PanelType::Turn | PanelType::TurnTilt | PanelType::Door
        ) {
            let hand = match side.as_deref() {
                Some("links") => "left",
                Some("rechts") => "right",
                _ => return Err("Controleer de scharnierkant".into()),
            };
            settings[cells.len().to_string()] = serde_json::json!({"hinge":hand});
        }
        let mut cell = Cell {
            glazing: k.cells[0].glazing.clone(),
            ..Cell::default()
        };
        cell.change_panel_opening(
            kind,
            out.map(|v| {
                if v {
                    OpeningDirection::Outward
                } else {
                    OpeningDirection::Inward
                }
            }),
            &k.frame,
        );
        cells.push(cell)
    }
    k.studio["cells"] = settings;
    k.studio["scanReview"] = serde_json::json!(true);
    k.cells = cells;
    k.layout = Some(node);
    Ok(())
}

impl Project {
    /// Build the complete series first, so an invalid last row changes nothing.
    pub fn make_series(&mut self, source: &str, data: &str) -> Result<String, String> {
        let base = self
            .kozijnen
            .iter()
            .find(|k| k.id.to_string() == source)
            .ok_or("Onbekend basismerk")?;
        if base.cells.is_empty()
            || base.layout.is_some()
            || !base.ornaments.is_empty()
            || !base.trim_parts.is_empty()
            || !base.carvings.is_empty()
            || base.cells.iter().any(|c| c.roeden.is_some())
            || !matches!(
                base.frame.shape.shape_type,
                ShapeType::Rectangular | ShapeType::Arched | ShapeType::Round
            )
        {
            return Err("Gebruik een rasterkozijn zonder maatgebonden sierwerk".into());
        }
        let rows: Vec<Variant> =
            serde_json::from_str(data).map_err(|_| "Controleer de maten en posities")?;
        if !(1..=100).contains(&rows.len()) {
            return Err("Geef 1 tot 100 maatvarianten op".into());
        }
        let mut used: std::collections::HashSet<_> = self
            .kozijnen
            .iter()
            .map(|k| k.mark.trim().to_lowercase())
            .collect();
        let mut variants = Vec::new();
        for row in rows {
            let mark = row.mark.trim();
            if mark.is_empty() || mark.len() > 60 || !used.insert(mark.to_lowercase()) {
                return Err(format!("Leeg of dubbel merk {mark}"));
            }
            if !(200..=12000).contains(&row.width)
                || !(200..=12000).contains(&row.height)
                || [row.x, row.y, row.z]
                    .iter()
                    .any(|x| !x.is_finite() || x.abs() > 1e10)
            {
                return Err(format!("{mark} heeft een ongeldige maat of positie"));
            }
            let mut k = base.duplicate(mark);
            k.name = format!("{} · {}", base.name, mark);
            k.placement.x = row.x;
            k.placement.y = row.y;
            k.placement.z = row.z;
            k.placement.wall_id = None;
            if let Some(obj) = k.studio.as_object_mut() {
                obj.retain(|key, _| !key.starts_with("ifc") && key != "floorLog");
            }
            k.studio["familyParent"] = serde_json::json!(base.id);
            k.studio["resolveHardware"] = serde_json::json!(true);
            k.frame.outer_width = row.width as f64;
            k.frame.outer_height = row.height as f64;
            if k.frame.shape.shape_type == ShapeType::Round && row.width != row.height
                || k.frame.shape.shape_type == ShapeType::Arched
                    && k.frame
                        .shape
                        .arch_height
                        .is_some_and(|h| h > k.frame.outer_width / 2. || h >= k.inner_height())
            {
                return Err(format!("Boog past niet in {mark}"));
            }
            k.fit_grid_to_frame();
            if k.grid
                .columns
                .iter()
                .chain(&k.grid.rows)
                .any(|s| s.size < 1. || !s.size.is_finite())
            {
                return Err(format!("Controleer vakmaten {mark}"));
            }
            if let Some(tree) = row.scan_layout {
                apply_scan(&mut k, tree)?;
            }
            let raw = serde_json::to_string(&k).map_err(|e| e.to_string())?;
            crate::export::preview_parts(&raw)?;
            variants.push(k);
        }
        let ids: Vec<Uuid> = variants.iter().map(|k| k.id).collect();
        let edits = serde_json::to_string(&variants).map_err(|e| e.to_string())?;
        let n = self.kozijnen.len();
        self.kozijnen.extend(variants);
        if let Err(e) = self.edit_frames(&edits) {
            self.kozijnen.truncate(n);
            return Err(e);
        }
        serde_json::to_string(&ids).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kozijn::Kozijn;
    #[test]
    fn reviewed_scan() {
        let mut p = Project::new("Test", "1");
        let k = Kozijn::new("raam", "K", 1200., 1500.);
        let id = k.id.to_string();
        p.kozijnen.push(k);
        let mut row = serde_json::json!({"mark":"N","width":1200,"height":1500,"x":0,"y":0,"z":0,
        "scanLayout":{"kind":"split","direction":"row","id":"a","children":[
        {"size":400,"node":{"id":"b","kind":"leaf","vulling":{"type":"glas"}}},
        {"size":599,"node":{"id":"b","kind":"leaf","vulling":{"type":"raam","openType":"draai","opensOutward":true,"hingeSide":"rechts"}}}]}});
        assert!(p
            .make_series(&id, &serde_json::json!([row]).to_string())
            .is_err());
        assert_eq!(p.kozijnen.len(), 1);
        row["scanLayout"]["children"][1]["node"]["id"] = serde_json::json!("c");
        p.make_series(&id, &serde_json::json!([row]).to_string())
            .unwrap();
        let k = &p.kozijnen[1];
        assert_eq!(k.cells.len(), 2);
        assert!(k.layout.is_some());
        assert_eq!(k.studio["cells"]["1"]["hinge"], "right");
    }

    #[test]
    fn atomic_series() {
        let mut p = Project::new("Test", "1");
        let mut k = Kozijn::new("raam", "K", 1200., 1500.);
        k.studio = serde_json::json!({"floorLog":[{}],"ifcInstances":[{}]});
        let id = k.id.to_string();
        p.kozijnen.push(k);
        let row = serde_json::json!({"mark":"N","width":900,"height":1200,"x":111,"y":0,"z":0});
        assert!(p
            .make_series(&id, &serde_json::json!([row, row]).to_string())
            .is_err());
        assert_eq!(p.kozijnen.len(), 1);
        p.make_series(&id, &serde_json::json!([row]).to_string())
            .unwrap();
        let copy = &p.kozijnen[1];
        assert!(copy.studio["floorLog"].is_null() && copy.studio["ifcInstances"].is_null());
        assert_eq!(copy.studio["familyParent"], id);
        assert_eq!(copy.placement.x, 111.);
        assert!((copy.grid.columns[0].size - copy.inner_width()).abs() < 1e-6);
    }
}
