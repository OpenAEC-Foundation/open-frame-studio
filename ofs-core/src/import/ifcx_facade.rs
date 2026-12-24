//! Curtain walls and combinations of frames out of an IFCX file of our own.
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use uuid::Uuid;

use super::ifcx::{uuid_of, Element, IfcxImport, Model};
use crate::{
    combination::{CombinationKozijn, CombinationMember, Coupling},
    ifc_marks::{self, material_named, Measure},
    kozijn::{Glazing, Placement, Project},
    vliesgevel::Vliesgevel,
};

pub(super) const WALL: &str = "openaec::frame::curtainWall";
const COMBINATION: &str = "openaec::frame::combination";

/// A curtain wall that can be chosen.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundWall {
    pub guid: String,
    pub level: String,
    #[serde(flatten)]
    pub wall: Vliesgevel,
}

/// A combination, with the paths of its frames instead of their ids.
#[derive(Debug, Clone)]
pub struct FoundCombination {
    path: String,
    name: String,
    value: Value,
}

/// What came into the project.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Added {
    pub frame: Option<Uuid>,
    pub curtain_wall: Option<Uuid>,
    pub combinations: usize,
    pub notes: Vec<String>,
}

pub(super) fn find(model: &Model, elements: &[Element], out: &mut IfcxImport) {
    for e in elements {
        if let Some(v) = model.attr(&e.path, WALL) {
            match curtain_wall(model, e, v) {
                Some(wall) => out.curtain_walls.push(FoundWall { guid: crate::ifc_guid::uuid_to_ifc_guid(&wall.id), level: e.level.clone(), wall }),
                None => out.notes.push(format!("Vliesgevel {} is niet leesbaar en daarom overgeslagen.", v["mark"].as_str().unwrap_or("zonder merk"))),
            }
        }
        if let Some(v) = model.attr(&e.path, COMBINATION) {
            out.combinations.push(FoundCombination { path: e.path.clone(), name: model.label(&e.path), value: v.clone() });
        }
    }
    if !out.combinations.is_empty() {
        out.notes.push(format!("Kozijncombinaties in het bestand: {}. Kies alle kozijnen van een combinatie om ook de combinatie over te nemen.", out.combinations.len()));
    }
}

fn curtain_wall(model: &Model, e: &Element, v: &Value) -> Option<Vliesgevel> {
    let [along, _, up, origin] = e.matrix;
    if up[2] < 0.9999 {
        return None;
    }
    let mm = |v: f64| (v * 1e6).round() / 1000. + 0.;
    let anchors = |l: &Value| l["anchors"].as_array().into_iter().flatten()
        .map(|a| json!({ "positionAlong": a["alongMm"], "anchorType": a["anchorType"] })).collect::<Vec<_>>();
    let lines = |list: &str, from: &str, to: &str| v[list].as_array().map(|all| all.iter()
        .map(|l| json!({ to: l[from], "profile": l["profile"], "anchors": anchors(l) })).collect::<Vec<_>>());
    let panels: Vec<Value> = model.children(&e.path).iter().filter_map(|(_, path)| {
        let p = model.attr(path, "openaec::frame::curtainPanel")?;
        Some(json!({
            "col": p["column"], "row": p["row"], "panelType": p["panelType"],
            // an opaque panel has none in the file; the wall keeps one for when it becomes glass
            "glazing": model.attr(path, "openaec::frame::glazing").cloned().unwrap_or_else(|| json!(Glazing::default())),
            "openingDirection": p["openingDirection"],
            "hardwareSet": model.attr(path, "openaec::frame::hardware"),
        }))
    }).collect();
    let mut vg: Vliesgevel = serde_json::from_value(json!({
        "id": uuid_of(&e.path),
        "name": model.label(&e.path),
        "mark": v["mark"],
        "overallWidth": v["outerWidthMm"], "overallHeight": v["outerHeightMm"],
        "material": material_named(&model.attr(&e.path, "openaec::material")?["name"].as_str()?.to_string())?,
        "mullionProfile": v["mullionProfile"], "transomProfile": v["transomProfile"],
        "mullionWidth": v["mullionWidthMm"], "transomWidth": v["transomWidthMm"],
        "mullions": lines("mullions", "xMm", "xPosition")?,
        "transoms": lines("transoms", "yMm", "yPosition")?,
        "panels": panels,
        "placement": Placement {
            wall_id: None, x: mm(origin[0]), y: mm(origin[1]), z: mm(origin[2]),
            orientation: ((along[1].atan2(along[0]).to_degrees() * 1e4).round() / 1e4).rem_euclid(360.),
        },
        "structuralType": v["structuralType"],
        "thermalBreakWidth": v["thermalBreakWidthMm"],
        "system": v["system"].as_object().map(|s| json!({ "id": s.get("id"), "mullionDepth": s.get("mullionDepthMm"), "transomDepth": s.get("transomDepthMm") })),
    })).ok()?;
    let room = |zones: Vec<(f64, f64)>| zones.len() <= 500 && zones.iter().all(|(a, b)| b - a > 0.);
    let fits = vg.mullion_width > 0. && vg.transom_width > 0. && room(vg.column_zones()) && room(vg.row_zones());
    let (cols, rows) = (vg.num_cols(), vg.num_rows());
    vg.panels.sort_by_key(|p| (p.row, p.col));
    // every cell once
    let whole = vg.panels.len() == cols * rows && vg.panels.iter().enumerate().all(|(i, p)| p.row * cols + p.col == i && p.col < cols);
    (fits && whole).then_some(vg)
}

/// Adds the chosen frames and curtain walls, and the combinations of which all frames were chosen.
pub fn add(p: &mut Project, found: &IfcxImport, selection: &[(String, i8)], measures: &HashMap<String, Measure>, walls: &[String], path: &str) -> Result<Added, String> {
    let mut chosen = vec![];
    for guid in walls {
        let f = found.curtain_walls.iter().find(|w| w.guid == *guid).ok_or("Vliesgevel ontbreekt in het bestand")?;
        if p.vliesgevels.iter().any(|vg| vg.id == f.wall.id) {
            return Err(format!("Vliesgevel {} staat al in het project", f.wall.mark));
        }
        chosen.push(f.wall.clone());
    }
    let mut added = Added::default();
    if !selection.is_empty() {
        added.frame = Some(super::ifcx::add_frames(p, found, selection, measures, path)?);
        added.combinations = add_combinations(p, found, selection)?;
    }
    for mut vg in chosen {
        let mark = vg.mark.clone();
        let mut n = 1;
        while p.vliesgevels.iter().any(|v| v.mark == vg.mark) {
            n += 1;
            vg.mark = format!("{mark} ({n})");
        }
        for own in found.library.iter().filter(|own| ifc_marks::refers(&json!(vg), &own.id)) {
            match p.custom_profiles.iter().find(|q| q.id == own.id) {
                None => p.set_custom_profile(own.clone()),
                Some(q) if json!(q) != json!(own) => added.notes.push(format!("Profiel {} heeft in dit project een andere doorsnede dan in het bestand; die van het project geldt.", own.name)),
                _ => {}
            }
        }
        added.curtain_wall.get_or_insert(vg.id);
        p.vliesgevels.push(vg);
    }
    Ok(added)
}

fn add_combinations(p: &mut Project, found: &IfcxImport, selection: &[(String, i8)]) -> Result<usize, String> {
    // which mark each place in the file has become
    let mut mark_of = HashMap::new();
    for k in &p.kozijnen {
        for i in ifc_marks::instances(k)?.into_iter().filter(|i| selection.iter().any(|(guid, _)| *guid == i.guid)) {
            mark_of.insert(i.id, k.id);
        }
    }
    let of = |v: &Value| mark_of.get(&uuid_of(v.as_str()?)).copied();
    let mut count = 0;
    for c in &found.combinations {
        let members: Option<Vec<_>> = c.value["members"].as_array().into_iter().flatten().map(|m| Some(CombinationMember {
            kozijn_id: of(&m["frame"])?, offset_x: m["offsetXMm"].as_f64()?, offset_y: m["offsetYMm"].as_f64()?,
        })).collect();
        let Some(members) = members.filter(|m| !m.is_empty()) else { continue };
        let mut id = uuid_of(&c.path);
        if p.combinations.iter().any(|q| q.id == id) {
            id = Uuid::new_v4();
        }
        let couplings = c.value["couplings"].as_array().into_iter().flatten().filter_map(|l| Some(Coupling {
            member_a_id: of(&l["from"])?, member_b_id: of(&l["to"])?,
            coupling_type: serde_json::from_value(l["couplingType"].clone()).ok()?, coupling_width: l["widthMm"].as_f64()?,
        })).collect();
        p.combinations.push(CombinationKozijn { id, name: c.name.clone(), mark: c.value["mark"].as_str().unwrap_or_default().into(), members, couplings });
        count += 1;
    }
    Ok(count)
}
