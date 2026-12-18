//! Transactional edits for the live API. No project or output paths come from clients.
use ofs_core::{
    grid, ifc_marks,
    kozijn::{Kozijn, OpeningDirection, PanelType, Project},
    template,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::Path;
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CellEdit {
    index: usize,
    panel_type: PanelType,
    opening_direction: Option<OpeningDirection>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Position {
    x_mm: f64,
    y_mm: f64,
    z_mm: f64,
    orientation_degrees: f64,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Patch {
    id: Option<Uuid>,
    mark: Option<String>,
    name: Option<String>,
    template: Option<String>,
    width_mm: Option<u32>,
    height_mm: Option<u32>,
    interior: Option<bool>,
    color_inside: Option<String>,
    color_outside: Option<String>,
    cells: Option<Vec<CellEdit>>,
    placement: Option<Position>,
    apply_to_all: Option<bool>,
}
fn text(s: &str, n: usize) -> Result<String, String> {
    let v = s.trim();
    if v.is_empty() || v.chars().count() > n || s.chars().any(char::is_control) {
        return Err("Ongeldige tekst of lengte".into());
    }
    Ok(v.to_owned())
}
pub fn edit(p: &mut Project, create: bool, args: Value) -> Result<Value, String> {
    if !args.is_object() || args.as_object().unwrap().values().any(Value::is_null) {
        return Err("Gebruik een object zonder null-waarden".into());
    }
    let a: Patch = serde_json::from_value(args).map_err(|e| format!("Ongeldige invoer: {e}"))?;
    for d in [a.width_mm, a.height_mm].into_iter().flatten() {
        if !(200..=12000).contains(&d) {
            return Err("Maat buiten 200–12000 mm".into());
        }
    }
    let mut k = if create {
        if a.id.is_some() || a.apply_to_all.is_some() || a.mark.is_none() {
            return Err("Nieuw kozijn vereist een merk, zonder ID".into());
        }
        let w = a.width_mm.ok_or("Breedte ontbreekt")? as f64;
        let h = a.height_mm.ok_or("Hoogte ontbreekt")? as f64;
        let sj = template::default_sjabloon();
        match a.template.as_deref().unwrap_or("fixed_glass") {
            "fixed_glass" => Kozijn::new("Kozijn", "K01", w, h),
            "single_turn_tilt" => grid::template_single_turn_tilt_sj(w, h, &sj),
            "double_turn_tilt" => grid::template_double_turn_tilt_sj(w, h, &sj),
            "front_door" => grid::template_front_door_sj(w, h, &sj),
            "sliding_door" => grid::template_sliding_door_sj(w, h, &sj),
            "klapraam" => grid::template_top_hung_sj(w, h, &sj),
            "hefschuif" => grid::template_lift_slide_sj(w, h, &sj),
            "pivot" => grid::template_pivot_sj(w, h, &sj),
            "stolp" => grid::template_stolp_sj(w, h, &sj),
            _ => return Err("Onbekend sjabloon".into()),
        }
    } else {
        if a.template.is_some() || a.placement.is_some() {
            return Err("Sjabloon en plaatsing alleen bij aanmaken".into());
        }
        if a.mark.is_none()
            && a.name.is_none()
            && a.width_mm.is_none()
            && a.height_mm.is_none()
            && a.interior.is_none()
            && a.color_inside.is_none()
            && a.color_outside.is_none()
            && a.cells.is_none()
        {
            return Err("Geen wijziging opgegeven".into());
        }
        let id = a.id.ok_or("Kozijn-ID ontbreekt")?;
        let old = p
            .kozijnen
            .iter()
            .find(|k| k.id == id)
            .ok_or("Kozijn niet gevonden")?;
        if ifc_marks::count(old) > 1 && a.apply_to_all != Some(true) {
            return Err(
                "Gedeeld merk. Geef applyToAll=true of koppel eerst een exemplaar los".into(),
            );
        }
        old.clone()
    };
    if let Some(v) = a.mark {
        let mark = text(&v, 60)?;
        if p.kozijnen
            .iter()
            .any(|other| other.id != k.id && other.mark.to_lowercase() == mark.to_lowercase())
            || (create && p.free_mark(&mark) != mark)
        {
            return Err("Merk bestaat al".into());
        }
        k.mark = mark;
    }
    if let Some(v) = a.name {
        k.name = text(&v, 120)?
    }
    if let Some(v) = a.interior {
        k.interior = v
    }
    if let Some(v) = a.color_inside {
        k.frame.color_inside = text(&v, 50)?
    }
    if let Some(v) = a.color_outside {
        k.frame.color_outside = text(&v, 50)?
    }
    if let Some(pos) = a.placement {
        if [pos.x_mm, pos.y_mm, pos.z_mm]
            .iter()
            .any(|v| v.abs() > 1e10)
            || pos.orientation_degrees.abs() > 360.
        {
            return Err("Ongeldige plaatsing".into());
        }
        k.placement.x = pos.x_mm;
        k.placement.y = pos.y_mm;
        k.placement.z = pos.z_mm;
        k.placement.orientation = pos.orientation_degrees;
    }
    if a.width_mm.is_some() || a.height_mm.is_some() {
        if let Some(w) = a.width_mm {
            k.frame.outer_width = w as f64
        }
        if let Some(h) = a.height_mm {
            k.frame.outer_height = h as f64
        }
        if k.inner_width() <= 0. || k.inner_height() <= 0. {
            return Err("Onvoldoende ruimte voor profielen".into());
        }
        k.fit_grid_to_frame();
        if k.grid.columns.iter().any(|v| v.size <= 0.) || k.grid.rows.iter().any(|v| v.size <= 0.) {
            return Err("Ongeldige vakmaten".into());
        }
    }
    if let Some(cells) = a.cells {
        if k.layout.is_some() || cells.is_empty() {
            return Err("Geef rastervakken op. Vrije vakken bewerk je in de editor".into());
        }
        let mut seen = std::collections::HashSet::new();
        for c in cells {
            if !seen.insert(c.index) || c.index >= k.cells.len() {
                return Err("Ongeldig of dubbel vaknummer".into());
            }
            k.change_cell_opening(c.index, c.panel_type, c.opening_direction)?;
            let key = c.index.to_string();
            if let Some(obj) = k
                .studio
                .get_mut("cells")
                .and_then(Value::as_object_mut)
                .and_then(|o| o.get_mut(&key))
                .and_then(Value::as_object_mut)
            {
                if matches!(
                    c.opening_direction,
                    Some(OpeningDirection::Left | OpeningDirection::Right)
                ) {
                    obj.insert("hinge".into(), json!(c.opening_direction));
                } else if c.opening_direction.is_none() {
                    obj.remove("hinge");
                }
            }
        }
    }
    let result = json!({"id":k.id,"mark":k.mark,"name":k.name,"widthMm":k.frame.outer_width,"heightMm":k.frame.outer_height,"aantal":ifc_marks::count(&k),"created":create});
    if create {
        p.add_new_kozijn(k);
    } else {
        let target = p
            .kozijnen
            .iter_mut()
            .find(|v| v.id == k.id)
            .ok_or("Kozijn ontbreekt")?;
        *target = k
    }
    Ok(result)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Export {
    ids: Option<Vec<Uuid>>,
}
pub fn export(mut p: Project, args: Value, root: &Path) -> Result<Value, String> {
    if !args.is_object() || args.get("ids").is_some_and(Value::is_null) {
        return Err("Ongeldige selectie".into());
    }
    let a: Export =
        serde_json::from_value(args).map_err(|_| "Gebruik alleen ids of een leeg object")?;
    if let Some(ids) = a.ids {
        p.kozijnen.retain(|k| ids.contains(&k.id));
        if ids.is_empty() || ids.len() != p.kozijnen.len() {
            return Err("Lege, dubbele of onbekende kozijnselectie".into());
        }
        p.combinations.clear();
        p.vliesgevels.clear();
    }
    let marks = p.kozijnen.len();
    let amount = p.kozijnen.iter().map(ifc_marks::count).sum::<usize>();
    let dir = root.join("Open Frame Studio");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file = dir.join(format!("kozijnen-{}.ifc", Uuid::new_v4()));
    let path = file.to_str().ok_or("Ongeldige map")?;
    std::fs::File::create_new(&file).map_err(|e| e.to_string())?;
    if let Err(e) = ofs_core::export::ifc::generate_ifc_parts_project(&p, path) {
        let _ = std::fs::remove_file(&file);
        return Err(e);
    }
    Ok(json!({"path":path,"marks":marks,"instances":amount}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edit_rejects_partial_or_ambiguous_changes() {
        let mut p = Project::new("Test", "P");
        let new = json!({"mark":"API-01","widthMm":1200,"heightMm":1500});
        let id = edit(&mut p, true, new.clone()).unwrap()["id"].clone();
        assert!(edit(&mut p, true, new).is_err());
        assert_eq!(p.kozijnen.len(), 1);
        for change in [
            json!({"id":id,"widthMm":0}),
            json!({"id":id,"heightMm":900.5}),
            json!({"id":id,"widthMm":1800,"cells":[{"index":8,"panelType":"door"}]}),
            json!({"id":id,"name":"X","path":"anything"}),
        ] {
            assert!(edit(&mut p, false, change).is_err());
        }
        assert_eq!(p.kozijnen[0].frame.outer_width, 1200.);
        p.kozijnen[0].studio["ifcInstances"] = json!([{}, {}]);
        assert!(edit(&mut p, false, json!({"id":id,"widthMm":1600})).is_err());
        edit(
            &mut p,
            false,
            json!({"id":id,"widthMm":1600,"applyToAll":true}),
        )
        .unwrap();
        assert_eq!(p.kozijnen[0].frame.outer_width, 1600.);
    }
    #[test]
    fn export_only_existing_marks_to_a_new_file() {
        let mut p = Project::new("Test", "P");
        let k = edit(
            &mut p,
            true,
            json!({"mark":"M1","widthMm":1200,"heightMm":1500}),
        )
        .unwrap();
        let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
        for args in [
            json!({"ids":[]}),
            json!({"path":"x"}),
            json!({"ids":[Uuid::new_v4()]}),
            json!({"ids":null}),
        ] {
            assert!(export(p.clone(), args, &dir).is_err());
        }
        let a = export(p.clone(), json!({"ids":[k["id"]]}), &dir).unwrap();
        let b = export(p, json!({}), &dir).unwrap();
        assert_ne!(a["path"], b["path"]);
        for out in [a, b] {
            let file = Path::new(out["path"].as_str().unwrap());
            assert!(file.starts_with(&dir));
            assert!(std::fs::read_to_string(file)
                .unwrap()
                .contains("IFCELEMENTASSEMBLY"));
            std::fs::remove_file(file).unwrap();
        }
        std::fs::remove_dir(dir.join("Open Frame Studio")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
