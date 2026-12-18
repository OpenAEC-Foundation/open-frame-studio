use crate::kozijn::{Project, ShapeType};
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
}

impl Project {
    /// Build the complete series first, so an invalid last row changes nothing.
    pub fn make_series(&mut self, source: &str, data: &str) -> Result<String, String> {
        let base = self
            .kozijnen
            .iter()
            .find(|k| k.id.to_string() == source)
            .ok_or("Onbekend basismerk")?;
        if base.layout.is_some()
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
