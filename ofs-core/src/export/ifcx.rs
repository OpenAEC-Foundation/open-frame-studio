//! IFCX export (the JSON form of IFC5, alpha) on the shared OpenAEC schema.
//!
//! The solids and the identities are those of the IFC export: the path of a
//! frame is the UUID behind its IFC GlobalId, and so is that of its parts.
//! Local axes as in the IFC: X width, Z up, metres. Attributes keep their mm.
use std::collections::BTreeSet;

use serde_json::{json, Map, Value};
use uuid::Uuid;

use super::{ifc, ifcx_facade, outline};
use crate::{
    frame_detail::{self, FrameDetail},
    geometry::{compute_2d_geometry, KozijnGeometry2D},
    layout::Vakvulling as V,
    kozijn::{Cell, Kozijn, Material, OpeningDirection, PanelType, Project, ShapeType},
    production::{compute_production_data, CutListItem, MemberType},
    profile::ProfileDefinition,
};

/// The release of the shared schema a file refers to.
pub const SCHEMA_VERSION: &str = "2026.52.1";
const OPERATION: &str = "bsi::ifc::prop::OperationType";
/// Our own definitions, travelling along: that release does not hold all of them.
const OWN_SCHEMA: &str = include_str!("open-frame-studio.ifcx");

/// The model for others: shapes and data, without the project of the editor with its quotations.
pub fn generate_ifcx(project: &Project, output_path: &str) -> Result<(), String> {
    if !std::path::Path::new(output_path).extension().is_some_and(|ext| ext.eq_ignore_ascii_case("ifcx")) {
        return Err("Kies een bestand met extensie .ifcx".into());
    }
    if project.kozijnen.is_empty() && project.vliesgevels.is_empty() {
        return Err("IFCX-export: het project bevat geen kozijnen of vliesgevels".into());
    }
    // An export is for others: rather no file than one with a part missing.
    let (doc, without) = tree(project, &chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string())?;
    if let Some(s) = without.first() {
        return Err(s.to_string());
    }
    // The version stands before the data, for who reads only the beginning.
    let text = format!("{{{}}}", ["header", "imports", "schemas", "data"].map(|key| format!("\"{key}\":{}", doc[key])).join(","));
    std::fs::write(output_path, text).map_err(|e| format!("IFCX-bestand niet geschreven: {e}"))
}

/// Something that is kept in the file with all its data, but without a shape.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Shapeless {
    pub what: String,
    pub reason: String,
}
impl std::fmt::Display for Shapeless {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.what, self.reason)
    }
}

/// What this project cannot show as a shape in IFCX.
pub fn shapeless(project: &Project) -> Result<Vec<Shapeless>, String> {
    Ok(tree(project, "")?.1)
}

/// The nodes of one element. Whatever is wrong with it, the rest of the project goes on.
fn trial(build: impl FnOnce(&mut Nodes) -> Result<(), String>) -> Result<Nodes, String> {
    let nodes = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut nodes = Nodes::default();
        build(&mut nodes).map(|_| nodes)
    }))
    .map_err(|_| "de vorm is niet te berekenen".to_string())??;
    if nodes.data.iter().any(has_null) {
        return Err("IFCX-export: een maat of waarde is ongeldig".into());
    }
    Ok(nodes)
}

/// The tree of a project of which everything has a shape.
#[cfg(test)]
pub(super) fn document(project: &Project, timestamp: &str) -> Result<Value, String> {
    let (doc, without) = tree(project, timestamp)?;
    without.first().map_or(Ok(doc), |s| Err(s.to_string()))
}

/// The same tree for the project file and the export. A new, empty project has a spatial tree too.
/// Someone's work can always be saved: what has no shape gets a node without one.
pub(crate) fn tree(project: &Project, timestamp: &str) -> Result<(Value, Vec<Shapeless>), String> {
    let mut nodes = Nodes::default();
    // The path of what is in the IFC too is the UUID of its GlobalId.
    let [root, site, building, storey] = ifc::spatial_ids(&project.id);

    let mut frames = Map::new();
    let mut without = vec![];
    let mut bare = vec![];
    let mut claimed = BTreeSet::from([root, site, building, storey]);
    let twice = || "IFCX-export: dubbel ID in het project".to_string();
    let mut claim = |ids: &BTreeSet<Uuid>| {
        let free = ids.is_disjoint(&claimed);
        if free {
            claimed.extend(ids);
        }
        free
    };
    let (mut originals, mut all, mut built) = (vec![], vec![], std::collections::HashMap::new());
    for k in &project.kozijnen {
        let shape = crate::ifc_marks::expand(std::slice::from_ref(k)).and_then(|places| {
            let mut own = Nodes::default();
            for f in &places {
                let part = trial(|n| {
                    ifc::validate_ifc_export(f, ifc::LodLevel::Lod300)?;
                    add_frame(n, f, &project.custom_profiles)
                })?;
                if !own.seen.is_disjoint(&part.seen) {
                    return Err(twice());
                }
                own.seen.extend(part.seen);
                built.insert(f.id, part.data);
            }
            if claim(&own.seen) { Ok(places) } else { Err(twice()) }
        });
        match shape {
            Ok(places) => {
                originals.push(k.clone());
                all.extend(places);
            }
            Err(reason) => {
                without.push(Shapeless { what: format!("Kozijn {}", k.mark), reason });
                bare.push((k.id, "IfcWindow", &k.mark, &k.placement));
            }
        }
    }
    let combinations: Vec<_> = project.combinations.iter().filter(|c| {
        let free = claim(&BTreeSet::from([c.id]));
        if !free {
            without.push(Shapeless { what: format!("Kozijncombinatie {}", c.mark), reason: twice() });
        }
        free
    }).cloned().collect();
    // Keep host references in world space before combinations make placements relative.
    let mut walls = std::collections::BTreeMap::<String, Map<String, Value>>::new();
    let taken: BTreeSet<String> = built.values().flatten().filter_map(|n| Some(n["path"].as_str()?.to_string()))
        .chain([root, site, building, storey].map(|id| id.to_string()))
        .chain(project.combinations.iter().map(|c| c.id.to_string()))
        .chain(project.vliesgevels.iter().map(|vg| vg.id.to_string()))
        .chain(project.kozijnen.iter().map(|k| k.id.to_string())).collect();
    for frame in &all {
        let Some(host) = frame.placement.wall_id.as_deref().filter(|s| !s.trim().is_empty()) else { continue };
        if taken.contains(host) {
            without.push(Shapeless { what: format!("Wand van kozijn {}", frame.mark), reason: format!("Dubbel IFCX-pad voor wand {host}") });
            continue;
        }
        let opening = Uuid::new_v5(&frame.id, b"frame-opening");
        let mut attrs = labelled("IfcOpeningElement", &frame.mark);
        attrs.insert("openaec::opening".into(), json!({"host":host, "fills":[frame.id]}));
        // A placed frame does not establish the rough opening dimensions or wall thickness.
        attrs.insert("usd::xformop".into(), ifcx_facade::transform(&frame.placement));
        nodes.add(opening, Map::new(), attrs)?;
        child(walls.entry(host.to_owned()).or_default(), &frame.mark, opening);
    }
    let inside = ifcx_facade::add_combinations(&mut nodes, &combinations, &originals, &mut all, &mut frames)?;
    for k in &all {
        if inside.contains(&k.id) {
            // its place is now that in the combination
            add_frame(&mut nodes, k, &project.custom_profiles).map_err(|e| format!("Kozijn {}: {e}", k.mark))?;
        } else {
            nodes.data.extend(built.remove(&k.id).unwrap_or_default());
            child(&mut frames, &k.mark, k.id);
        }
    }
    for vg in &project.vliesgevels {
        let shape = trial(|n| ifcx_facade::add_curtain_wall(n, vg, &project.custom_profiles))
            .and_then(|part| if claim(&part.seen) { Ok(part.data) } else { Err(twice()) });
        match shape {
            Ok(data) => {
                nodes.data.extend(data);
                child(&mut frames, &vg.mark, vg.id);
            }
            Err(reason) => {
                without.push(Shapeless { what: format!("Vliesgevel {}", vg.mark), reason });
                bare.push((vg.id, "IfcCurtainWall", &vg.mark, &vg.placement));
            }
        }
    }
    for (id, class, mark, at) in bare {
        // of two with one ID the first has the node
        if claim(&BTreeSet::from([id])) {
            let mut attributes = labelled(class, mark);
            if [at.x, at.y, at.z, at.orientation].iter().all(|v| v.is_finite()) {
                attributes.insert("usd::xformop".into(), ifcx_facade::transform(at));
            }
            nodes.data.push(json!({ "path": id.to_string(), "attributes": attributes }));
            child(&mut frames, mark, id);
        }
    }

    for (host, openings) in walls {
        let mut key = format!("Wand {}", host.replace('/', "-"));
        while frames.contains_key(&key) { key.push('_'); }
        frames.insert(key, json!(host));
        nodes.data.push(json!({"path":host,"children":openings,"attributes":labelled("IfcWall", &host)}));
    }
    let name = &project.project_info.name;
    let mut attributes = labelled("IfcProject", if name.is_empty() { "Project" } else { name });
    if let Some(declared) = project.declaration.as_ref().and_then(declaration) {
        attributes.insert("openaec::frame::declaration".into(), declared);
    }
    let library: Vec<Value> = project.custom_profiles.iter().filter(|p| project.kozijnen.iter().any(|k| crate::ifc_marks::uses(k, &p.id)) || project.vliesgevels.iter().any(|vg| crate::ifc_marks::refers(&json!(vg), &p.id))).map(|p| {
        let mut plain = p.clone();
        let details = std::mem::take(&mut plain.details);
        let mut v = in_mm(without_null(json!(plain)));
        if !details.is_empty() {
            v["details"] = json!(details);
        }
        v
    }).collect();
    if !library.is_empty() {
        attributes.insert("openaec::frame::profileLibrary".into(), json!(library));
    }
    nodes.add(root, one("Bouwlocatie", site), attributes)?;
    nodes.add(site, one("Gebouw", building), labelled("IfcSite", "Bouwlocatie"))?;
    nodes.add(building, one("Kozijnen", storey), labelled("IfcBuilding", "Gebouw"))?;
    nodes.add(storey, frames, labelled("IfcBuildingStorey", "Kozijnen"))?;

    let own: Value = serde_json::from_str(OWN_SCHEMA).map_err(|e| e.to_string())?;
    let doc = json!({
        "header": {
            "id": format!("urn:uuid:{}", project.id),
            "ifcxVersion": "ifcx_alpha",
            "dataVersion": "1.0.0",
            "author": "Open Frame Studio",
            "timestamp": timestamp,
        },
        "imports": [{ "uri": format!(
            "https://github.com/OpenAEC-Foundation/ifcx-schema/releases/download/v{SCHEMA_VERSION}/openaec.ifcx"
        ) }],
        "schemas": own["schemas"],
        "data": nodes.data,
    });
    // A dimension that is no number ends up as null: no file rather than a wrong one.
    if has_null(&doc["data"]) {
        return Err("IFCX-export: een maat of waarde is ongeldig".into());
    }
    Ok((doc, without))
}

#[derive(Default)]
pub(super) struct Nodes {
    data: Vec<Value>,
    seen: BTreeSet<Uuid>,
}
impl Nodes {
    pub(super) fn add(&mut self, id: Uuid, children: Map<String, Value>, attributes: Map<String, Value>) -> Result<(), String> {
        if !self.seen.insert(id) {
            return Err("IFCX-export: dubbel ID in het project".into());
        }
        let mut node = json!({ "path": id.to_string(), "attributes": attributes });
        if !children.is_empty() {
            node["children"] = Value::Object(children);
        }
        self.data.push(node);
        Ok(())
    }

    /// The same element once more, at another place.
    pub(super) fn occurrence(&mut self, id: Uuid, of: Uuid, transform: Value) -> Result<(), String> {
        self.add(id, Map::new(), Map::from_iter([("usd::xformop".into(), transform)]))?;
        self.data.last_mut().ok_or("IFCX-export: leeg")?["inherits"] = json!({ "type": of.to_string() });
        Ok(())
    }
}

/// Names of children are unique within their parent.
pub(super) fn child(children: &mut Map<String, Value>, name: &str, id: Uuid) {
    // A slash separates the steps of a path.
    let name = name.replace('/', "-");
    let mut key = name.clone();
    let mut n = 1;
    while children.contains_key(&key) {
        n += 1;
        key = format!("{name} ({n})");
    }
    children.insert(key, json!(id.to_string()));
}
fn one(name: &str, id: Uuid) -> Map<String, Value> {
    let mut children = Map::new();
    child(&mut children, name, id);
    children
}

pub(super) fn labelled(class: &str, label: &str) -> Map<String, Value> {
    let mut a = Map::new();
    a.insert("bsi::ifc::class".into(), json!({
        "code": class,
        "uri": format!("https://identifier.buildingsmart.org/uri/buildingsmart/ifc/4.3/class/{class}"),
    }));
    a.insert("openaec::label".into(), json!(label));
    a
}

pub(super) fn without_null(v: Value) -> Value {
    match v {
        Value::Object(o) => o.into_iter().filter(|(_, v)| !v.is_null()).map(|(k, v)| (k, without_null(v))).collect(),
        Value::Array(a) => a.into_iter().map(without_null).collect(),
        v => v,
    }
}

/// The sizes that carry their unit in the shared schema, by the name they
/// have in OFS.
const SIZES: [&str; 38] = [
    "minGlassThickness", "maxGlassThickness", "minGlassThicknessFixed", "maxGlassThicknessFixed", "minGlassThicknessVent", "maxGlassThicknessVent",
    "dividerFaceWidth", "meetingGap", "sashFaceWidth", "sashBuildDepth", "beadWidthBase", "sashOverlap", "sashClearance", "sashSeatDepth",
    "sponningDiepte", "sponningHoogte", "glaslatBreedte", "aanzichtbreedte", "glasinval", "glaslatHoogte",
    "frameWidth", "frameDepth", "sashWidth", "sashDepth",
    "width", "depth", "sightline", "glazingRebate", "crossSection", "glaslatWidth", "glaslatHeight", "achterhout", "jointPlanes", "points",
    "opdekWidth", "secondWidth", "secondDepth", "kernhout",
];

fn renamed(v: Value, name: &dyn Fn(String) -> String) -> Value {
    match v {
        // what the editor keeps besides is not ours to rename
        Value::Object(o) => o.into_iter().map(|(k, v)| if k == "details" { (k, v) } else { (name(k), renamed(v, name)) }).collect(),
        Value::Array(a) => a.into_iter().map(|v| renamed(v, name)).collect(),
        v => v,
    }
}

fn in_mm(v: Value) -> Value {
    renamed(v, &|k| if SIZES.contains(&k.as_str()) { k + "Mm" } else { k })
}

/// The names of the shared schema back to those of OFS.
pub(crate) fn from_mm(v: &Value) -> Value {
    renamed(v.clone(), &|k| match k.strip_suffix("Mm") {
        Some(own) if SIZES.contains(&own) => own.to_string(),
        _ => k,
    })
}

/// The articles of the frame itself, its material per side and its set.
fn profile_refs(f: &crate::kozijn::Frame) -> Value {
    let name = |m: Option<crate::kozijn::Material>| m.map(|m| m.label_nl());
    let mut v = in_mm(without_null(json!({
        "frame": f.profile,
        "sill": f.sill_profile,
        "members": { "top": f.top_profile, "bottom": f.bottom_profile, "left": f.left_profile, "right": f.right_profile },
        "materials": { "top": name(f.top_material), "bottom": name(f.bottom_material), "left": name(f.left_material), "right": name(f.right_material) },
        "snapshot": f.profile_snapshot,
        "set": f.profile_set,
        "perimeterStop": f.perimeter_stop,
    })));
    if let Some(set) = &f.profile_set {
        v["set"]["material"] = json!(set.material.label_nl());
    }
    if let Some(o) = v.as_object_mut() {
        o.retain(|_, v| *v != json!({}));
    }
    v
}

/// The parts of a frame that can have a colour of their own.
pub(crate) const COLOURED: [&str; 10] = ["left", "right", "top", "bottom", "divider", "sash", "door", "panel", "bead", "bars"];

/// Of each part the colour inside and outside, as far as it is chosen.
pub(crate) fn colours(from: &Value) -> Option<Value> {
    let all: Map<String, Value> = COLOURED.iter().filter_map(|part| {
        let sides: Map<String, Value> = ["inside", "outside"].iter().filter_map(|side| {
            let colour = from[*part][*side].as_str().filter(|c| !c.is_empty() && c.len() <= 40)?;
            Some((side.to_string(), json!(colour)))
        }).collect();
        (!sides.is_empty()).then(|| (part.to_string(), Value::Object(sides)))
    }).collect();
    (!all.is_empty()).then_some(Value::Object(all))
}

fn has_null(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Array(a) => a.iter().any(has_null),
        Value::Object(o) => o.values().any(has_null),
        _ => false,
    }
}

fn add_frame(nodes: &mut Nodes, k: &Kozijn, profiles: &[ProfileDefinition]) -> Result<(), String> {
    let g = compute_2d_geometry(k);
    let production = compute_production_data(k);
    let solids = outline::pieces(k)?;
    let cuts = cut_of_solids(k, &g, &solids, &production.cut_list);
    let outlined = ifc::outlined(k);
    let height = k.frame.outer_height;
    let vakken: std::collections::HashMap<_, _> = k.vakken().into_iter().collect();

    let mut children = Map::new();
    let mut in_cell: std::collections::BTreeMap<usize, Map<String, Value>> = Default::default();
    let (mut pieces, mut member, mut divider) = (vec![], 0, 0);
    for (i, solid) in solids.iter().enumerate() {
        let (label, class) = match solid.role {
            "FrameMember" => ("Kozijnhout", "IfcMember"),
            "Divider" => ("Tussenhout", "IfcMember"),
            "Glazing" => ("Ruit", "IfcPlate"),
            "Panel" => ("Paneel", "IfcPlate"),
            "Sash" => ("Raamhout", "IfcMember"),
            "DoorLeaf" => ("Deurhout", "IfcMember"),
            "GlazingBar" => ("Roede", "IfcMember"),
            other => (other, "IfcMember"),
        };
        // The same identities as in the IFC with parts.
        let id = if outlined {
            k.legacy_part_id(10000 + i as u128)
        } else {
            match (solid.role, solid.cell) {
                ("FrameMember", _) => k.frame_part_id(member),
                ("Divider", _) if divider < g.v_dividers.len() => k.vertical_part_id(divider),
                ("Divider", _) => k.horizontal_part_id(divider - g.v_dividers.len()),
                (_, Some(cell)) => k.glass_part_id(cell),
                _ => return Err("IFCX-export: onbekend onderdeel".into()),
            }
        };
        match solid.role {
            "FrameMember" => member += 1,
            "Divider" => divider += 1,
            _ => {}
        }
        // An open side leaves a member without a size.
        if solid.area() < 1e-6 {
            continue;
        }
        let item = cuts[i].map(|n| &production.cut_list[n]);
        let label = item.map_or(label, |item| item.piece_id.as_str());
        let mut a = labelled(class, label);
        a.insert("usd::usdgeom::mesh".into(), mesh(&super::steps::solids(solid, &g).iter().collect::<Vec<_>>(), height)?);
        let glass = solid.role == "Glazing";
        let (colour, opacity) = match (glass, &k.frame.material) {
            (true, _) => ([0.7, 0.85, 0.95], 0.3),
            (_, Material::Wood(_)) => ([0.55, 0.35, 0.2], 1.),
            _ => ([0.8, 0.8, 0.8], 1.),
        };
        a.insert("bsi::ifc::presentation::diffuseColor".into(), json!(colour));
        a.insert("bsi::ifc::presentation::opacity".into(), json!(opacity));
        if let Some(cell) = solid.cell.and_then(|c| vakken.get(&c)).filter(|_| glass) {
            a.insert("openaec::frame::glazing".into(), glazing(&cell.glazing));
            a.insert("openaec::material".into(), json!({ "name": "Glas" }));
        } else if let Some(item) = item {
            a.insert("openaec::material".into(), json!({ "name": item.material }));
            a.insert("openaec::frame::piece".into(), piece(item));
            pieces.push(id.to_string());
        } else if matches!(solid.role, "FrameMember" | "Divider") {
            a.insert("openaec::material".into(), json!({ "name": k.frame.material.label_nl() }));
        }
        nodes.add(id, Map::new(), a)?;
        child(solid.cell.map_or(&mut children, |c| in_cell.entry(c).or_default()), label, id);
    }

    // The aluminium profiles on the sill and the tussendorpels.
    for (i, part) in &super::steps::profiles(&g) {
        let id = k.sill_profile_id(*i);
        let label = crate::timber_sill::piece_id(&k.mark, *i);
        let mut a = labelled("IfcMember", &label);
        a.insert("usd::usdgeom::mesh".into(), mesh(&[part], height)?);
        a.insert("bsi::ifc::presentation::diffuseColor".into(), json!([0.62, 0.65, 0.68]));
        a.insert("bsi::ifc::presentation::opacity".into(), json!(1.));
        a.insert("openaec::material".into(), json!({ "name": "Aluminium" }));
        nodes.add(id, Map::new(), a)?;
        child(part.cell.map_or(&mut children, |c| in_cell.entry(c).or_default()), &label, id);
    }

    // Ornamental parts: one body of all the layers of its carving.
    for (number, part) in k.made_trim_parts() {
        for copy in 0..part.places(k.frame.outer_width).len() {
            let layers = outline::trim_solids_of(&g, number, copy);
            if layers.is_empty() {
                continue;
            }
            let mut id = Uuid::from_u128(part.id.as_u128() ^ copy as u128);
            if nodes.seen.contains(&id) {
                id = Uuid::new_v5(&k.id, format!("ifcx:trim:{number}:{copy}").as_bytes());
            }
            let label = format!("{}-S{number}", k.mark);
            let mut a = labelled("IfcBuildingElementProxy", &label);
            a.insert("usd::usdgeom::mesh".into(), mesh(&layers.iter().collect::<Vec<_>>(), height)?);
            if !part.material.trim().is_empty() {
                a.insert("openaec::material".into(), json!({ "name": part.material.trim() }));
            }
            nodes.add(id, Map::new(), a)?;
            child(&mut children, &label, id);
        }
    }

    // What the saw list holds without a solid of its own: sash members, stops.
    for (n, item) in production.cut_list.iter().enumerate().filter(|(n, _)| !cuts.contains(&Some(*n))) {
        let id = Uuid::new_v5(&k.id, format!("ifcx:piece:{n}").as_bytes());
        let mut a = labelled("IfcMember", &item.piece_id);
        a.insert("openaec::material".into(), json!({ "name": item.material }));
        a.insert("openaec::frame::piece".into(), piece(item));
        nodes.add(id, Map::new(), a)?;
        child(&mut children, &item.piece_id, id);
        pieces.push(id.to_string());
    }

    let mut cells = vec![];
    let mut leaves = vec![];
    for r in &g.cell_rects {
        let cell = vakken.get(&r.cell_index).ok_or("Onbekend vak")?;
        let id = Uuid::new_v5(&k.id, format!("ifcx:cell:{}", r.cell_index).as_bytes());
        let label = format!("Vak {}", r.cell_index + 1);
        let mut value = json!({
            "panelType": cell.panel_type,
            "isEscape": cell.is_escape,
            "widthMm": round(r.rect.width),
            "heightMm": round(r.rect.height),
        });
        if let Some(direction) = &cell.opening_direction {
            value["openingDirection"] = json!(direction);
        }
        // As the drawing shows it, seen from the outside.
        let drawn = r.vulling.as_ref().and_then(|v| v.hinge_side()).map(|side| if side == "links" { "left" } else { "right" });
        let hinge = drawn.or(k.studio["cells"][r.cell_index.to_string()]["hinge"].as_str());
        if let Some(side) = hinge.filter(|s| cell.panel_type.is_operable() && matches!(*s, "left" | "right")) {
            value["hingeSide"] = json!(side);
        }
        let double = matches!(&r.vulling, Some(V::Deur { door_kind, .. }) if door_kind == "dubbel");
        if double {
            value["isDouble"] = json!(true);
        }
        if cell.panel_type.is_operable() {
            leaves.push((r, operation(cell, double, value["hingeSide"].as_str().map(|s| s == "left"))));
        }
        if let Some(colours) = colours(&k.studio["cells"][r.cell_index.to_string()]["colors"]) {
            value["colors"] = colours;
        }
        let mut sash = None;
        if cell.panel_type.is_operable() {
            sash = Some(in_mm(without_null(json!(crate::ifc_marks::Sash {
                profile: cell.sash_profile.clone(),
                top_profile: cell.sash_top_profile.clone(),
                bottom_profile: cell.sash_bottom_profile.clone(),
                width: cell.sash_width,
                depth: cell.sash_depth,
                snapshot: cell.sash_profile_snapshot.clone(),
            }))));
        }
        if let Some(bars) = &cell.roeden {
            value["bars"] = json!(bars);
        }
        let side = match &r.vulling {
            Some(V::Glas { glaslat, .. } | V::Raam { glaslat, .. } | V::Deur { glaslat, .. }) => glaslat.as_deref(),
            _ => None,
        }.filter(|s| matches!(*s, "binnen" | "buiten"));
        if cell.glaslat.is_some() || side.is_some() {
            value["bead"] = json!(cell.glaslat);
            if let Some(side) = side {
                if value["bead"].is_null() {
                    value["bead"] = json!({});
                }
                value["bead"]["position"] = json!(side);
            }
        }
        let mut a = Map::new();
        a.insert("openaec::label".into(), json!(label));
        a.insert("openaec::frame::cell".into(), value);
        if let Some(filling) = &cell.panel_filling {
            a.insert(frame_detail::FILLING.into(), without_null(json!(filling)));
        }
        if let Some(sash) = sash {
            a.insert("openaec::frame::sash".into(), sash);
        }
        let mut fittings = without_null(json!(cell.hardware_set));
        if !cell.hardware.is_empty() {
            fittings["items"] = without_null(json!(cell.hardware));
        }
        if let Some(V::Raam { hardware: Some(shown), .. } | V::Deur { hardware: Some(shown), .. }) = &r.vulling {
            fittings["shown"] = json!(shown);
        }
        if fittings.is_object() {
            a.insert("openaec::frame::hardware".into(), fittings);
        }
        nodes.add(id, in_cell.remove(&r.cell_index).unwrap_or_default(), a)?;
        child(&mut children, &label, id);
        cells.push(id.to_string());
    }

    let f = &k.frame;
    let mut value = json!({
        "mark": k.mark,
        "interior": k.interior,
        "outerWidthMm": f.outer_width,
        "outerHeightMm": f.outer_height,
        "frameWidthMm": f.frame_width,
        "frameDepthMm": f.frame_depth,
        "shape": f.shape.shape_type,
        "cells": cells,
        "pieces": pieces,
    });
    for (key, colour) in [("colorInside", &f.color_inside), ("colorOutside", &f.color_outside)] {
        if !colour.is_empty() {
            value[key] = json!(colour);
        }
    }
    if let Some(colours) = colours(&k.studio["colors"]) {
        value["colors"] = colours;
    }
    if k.layout.is_none() {
        value["division"] = division(&k.grid);
    }
    if f.shape.shape_type != ShapeType::Rectangular {
        // What the kind of shape uses; the rest may be left from an earlier choice.
        let s = &f.shape;
        let used: &[(&str, Option<f64>)] = match s.shape_type {
            ShapeType::Trapezoid | ShapeType::ArchedTrapezoid => &[("leftAngleDeg", s.left_angle), ("rightAngleDeg", s.right_angle)],
            ShapeType::Elliptical => &[("ellipseRxMm", s.ellipse_rx), ("ellipseRyMm", s.ellipse_ry)],
            ShapeType::Triangle => &[("apexOffsetMm", s.apex_offset)],
            _ => &[],
        };
        let given: Map<String, Value> = used.iter().filter_map(|(key, v)| Some((key.to_string(), json!((*v)?)))).collect();
        if !given.is_empty() {
            value["shapeParameters"] = Value::Object(given);
        }
        if let (ShapeType::Arched | ShapeType::ArchedTrapezoid, Some(h)) = (f.shape.shape_type, f.shape.arch_height) {
            value["archHeightMm"] = json!(h);
        }
        // From the bottom left corner, Y up.
        let ring = outline::parts(k)?.into_iter().next().ok_or("Geen buitencontour")?.path;
        value["outlineMm"] = json!(ring.iter().map(|[x, y]| [round(*x), round(height - y)]).collect::<Vec<_>>());
    }
    let door = vakken.values().any(|c| c.panel_type == PanelType::Door);
    let mut a = labelled(if door { "IfcDoor" } else { "IfcWindow" }, if k.name.is_empty() { &k.mark } else { &k.name });
    a.insert("bsi::ifc::prop::IsExternal".into(), json!(!k.interior));
    a.insert("bsi::ifc::prop::TypeName".into(), json!(k.mark));
    a.insert("bsi::ifc::prop::Height".into(), json!(height / 1000.));
    // For who does not know our cells, and only where one leaf is all there is across.
    if let [(leaf, Some(way))] = leaves.as_slice() {
        // the boxes of cells along a bent mullion overlap, their middles do not
        let beside = |r: &crate::geometry::Rect2D| (r.x + r.width / 2. - leaf.rect.x - leaf.rect.width / 2.).abs() > leaf.rect.width / 2.;
        if !g.cell_rects.iter().any(|r| beside(&r.rect)) {
            a.insert(OPERATION.into(), json!(way));
        }
    }
    a.insert("openaec::frame::frame".into(), value);
    a.insert("openaec::frame::profiles".into(), profile_refs(f));
    let mut detail = Map::new();
    FrameDetail::of(k).write(&mut detail);
    a.extend(detail.into_iter().map(|(key, v)| (key, without_null(v))));
    a.insert("openaec::material".into(), json!({ "name": f.material.label_nl() }));
    let u = crate::thermal::calculate_uw(k, profiles);
    a.insert("openaec::frame::thermal".into(), json!({
        "uwValue": u.uw_value, "ufValue": u.uf_value, "ugValue": u.ug_value, "psiValue": u.psi_value,
        "areaTotalM2": u.area_total_m2, "areaGlassM2": u.area_glass_m2, "areaFrameM2": u.area_frame_m2,
        "glassPerimeterM": u.glass_perimeter_m, "notes": u.notes,
    }));
    a.insert("usd::xformop".into(), ifcx_facade::transform(&k.placement));
    nodes.add(k.id, children, a)
}

/// How a door or window opens in the words of IFC 4.3. There a leaf always swings
/// to +Y of its own placement, and left and right are seen that way. Ours points
/// inwards, so a leaf that swings outwards has no word; its cell says it.
fn operation(cell: &Cell, double: bool, left: Option<bool>) -> Option<&'static str> {
    let kind = cell.panel_type;
    let outwards = match cell.opening_direction {
        Some(OpeningDirection::Outward) => true,
        Some(OpeningDirection::Inward) => false,
        _ => kind == PanelType::TopHung,
    };
    if outwards && matches!(kind, PanelType::Door | PanelType::Turn | PanelType::TurnTilt | PanelType::Tilt | PanelType::TopHung) {
        return None;
    }
    Some(match (kind, left) {
        (PanelType::Door, _) if double => "DOUBLE_DOOR_SINGLE_SWING",
        (PanelType::Door, Some(true)) => "SINGLE_SWING_LEFT",
        (PanelType::Door, Some(false)) => "SINGLE_SWING_RIGHT",
        (PanelType::Turn, Some(true)) => "SIDEHUNGLEFTHAND",
        (PanelType::Turn, Some(false)) => "SIDEHUNGRIGHTHAND",
        (PanelType::TurnTilt, Some(true)) => "TILTANDTURNLEFTHAND",
        (PanelType::TurnTilt, Some(false)) => "TILTANDTURNRIGHTHAND",
        (PanelType::Tilt, _) => "BOTTOMHUNG",
        (PanelType::TopHung, _) => "TOPHUNG",
        (PanelType::Sliding | PanelType::LiftSlide, _) => "SLIDINGHORIZONTAL",
        (PanelType::Pivot, _) => "PIVOTVERTICAL",
        (PanelType::SashWindow, _) => "SLIDINGVERTICAL",
        _ => return None,
    })
}

/// The grid as it is drawn: a file with the same numbers gives the same vakken.
fn division(grid: &crate::kozijn::Grid) -> Value {
    let list = |parts: &[crate::kozijn::GridDivision]| -> Vec<Value> {
        parts.iter().map(|p| {
            let mut v = json!({ "sizeMm": p.size });
            for (key, size) in [("dividerWidthMm", p.divider_width), ("dividerDepthMm", p.divider_depth)] {
                if let Some(size) = size {
                    v[key] = json!(size);
                }
            }
            if let Some(profile) = &p.divider_profile {
                v["dividerProfile"] = json!(profile);
            }
            if !p.path.is_empty() {
                v["path"] = json!(p.path);
            }
            v
        }).collect()
    };
    let mut v = json!({ "columns": list(&grid.columns), "rows": list(&grid.rows) });
    for (key, on) in [("rowsFromDay", grid.rows_from_day), ("innerArchLegs", grid.inner_arch_legs), ("subArches", grid.sub_arches)] {
        if on {
            v[key] = json!(true);
        }
    }
    for (key, size) in [("innerArchOffsetMm", grid.inner_arch_offset), ("whiplashMm", grid.whiplash)] {
        if let Some(size) = size {
            v[key] = json!(size);
        }
    }
    v
}

/// Which line of the saw list each solid is, as far as that is certain.
fn cut_of_solids(k: &Kozijn, g: &KozijnGeometry2D, solids: &[outline::Part], list: &[CutListItem]) -> Vec<Option<usize>> {
    let mut cuts: Vec<Option<usize>> = solids.iter().map(|s| s.cut).collect();
    if cuts.iter().any(Option::is_some) || g.curved_frame.is_some() {
        return cuts;
    }
    let lines = |kind| list.iter().enumerate().filter(move |(_, i)| i.member_type == kind).map(|(n, _)| n).collect::<Vec<_>>();
    let of = |role| solids.iter().enumerate().filter(move |(_, s)| s.role == role).map(|(n, _)| n).collect::<Vec<_>>();
    let members = of("FrameMember");
    if members.len() == 4 {
        let kinds = [MemberType::FrameTop, MemberType::FrameBottom, MemberType::FrameLeft, MemberType::FrameRight];
        for (solid, kind) in members.into_iter().zip(kinds) {
            if let ([line], true) = (lines(kind).as_slice(), solids[solid].area() > 1e-6) {
                cuts[solid] = Some(*line);
            }
        }
    }
    let dividers = of("Divider");
    let (v, h) = (lines(MemberType::DividerV), lines(MemberType::DividerH));
    if dividers.len() == v.len() + h.len() && v.len() == g.v_dividers.len() {
        for (n, (solid, line)) in dividers.into_iter().zip(v.iter().chain(&h)).enumerate() {
            // In a free layout the picture may stop where the timber runs on.
            let span = |axis: usize| {
                let along = solids[solid].path.iter().map(|p| p[axis]);
                along.clone().fold(f64::MIN, f64::max) - along.fold(f64::MAX, f64::min)
            };
            let length = span(if n < v.len() { 1 } else { 0 });
            if k.layout.is_none() || (length - list[*line].net_length_mm).abs() < 0.5 {
                cuts[solid] = Some(*line);
            }
        }
    }
    cuts
}

pub(super) fn glazing(z: &crate::kozijn::Glazing) -> Value {
    let mut v = json!({
        "glassType": z.glass_type,
        "thicknessMm": z.thickness_mm,
        "ugValue": z.ug_value,
        "spacerType": z.spacer_type,
        "panes": z.panes.iter()
            .map(|p| json!({ "thicknessMm": p.thickness_mm, "paneType": p.pane_type }))
            .collect::<Vec<_>>(),
    });
    if let Some(psi) = z.psi_value {
        v["psiValue"] = json!(psi);
    }
    v
}

pub(super) fn piece(item: &CutListItem) -> Value {
    let mut v = json!({
        "pieceId": item.piece_id,
        "memberType": item.member_type,
        "profileName": item.profile_name,
        "netLengthMm": round(item.net_length_mm),
        "miterLeftDeg": item.miter_left_deg,
        "miterRightDeg": item.miter_right_deg,
        "quantity": item.quantity,
    });
    // Zero: this blank is not dimensioned yet.
    if item.gross_length_mm != 0. {
        v["grossLengthMm"] = json!(round(item.gross_length_mm));
    }
    v
}

fn declaration(d: &crate::dop::Declaration) -> Option<Value> {
    if d.manufacturer.trim().is_empty() {
        return None;
    }
    let mut v = json!({ "manufacturer": d.manufacturer });
    for (key, text) in [
        ("notifiedBody", &d.notified_body), ("report", &d.report), ("water", &d.water), ("wind", &d.wind),
        ("air", &d.air), ("sound", &d.sound), ("burglar", &d.burglar), ("impact", &d.impact),
    ] {
        if !text.trim().is_empty() {
            v[key] = json!(text);
        }
    }
    for (key, size) in [("maxWidthMm", d.max_width_mm), ("maxHeightMm", d.max_height_mm)] {
        if size > 0. {
            v[key] = json!(size);
        }
    }
    Some(v)
}

pub(super) fn round(v: f64) -> f64 {
    (v * 1000.).round() / 1000.
}

pub(super) fn mesh(solids: &[&outline::Part], height: f64) -> Result<Value, String> {
    let (mut points, mut faces) = (vec![], vec![]);
    for solid in solids {
        let (corners, triangles) = solid.mesh(height)?;
        let base = points.len() as u32;
        // The IFC counts the depth from the face against Y.
        points.extend(corners.iter().map(|[x, y, z]| [x, &-z, y].map(|v| (v * 1000.).round() / 1e6 + 0.)));
        faces.extend(triangles.iter().map(|i| i + base));
    }
    Ok(json!({ "points": points, "faceVertexIndices": faces }))
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    fn project() -> Project {
        let mut p = Project::new("Proef", "P1");
        let mut k = Kozijn::new("Voorkamer", "K/1", 2400., 1500.);
        k.add_column(1100.);
        k.placement.orientation = 30.;
        p.kozijnen.push(k);
        let mut k = Kozijn::new("Boog", "K2", 1200., 1800.);
        k.frame.shape.shape_type = ShapeType::Arched;
        k.frame.shape.arch_height = Some(300.);
        p.kozijnen.push(k);
        let mut k = Kozijn::new("Draairaam", "K3", 900., 1200.);
        k.cells[0].panel_type = PanelType::Turn;
        k.cells[0].opening_direction = Some(OpeningDirection::Outward);
        k.studio = json!({ "cells": { "0": { "hinge": "left" } } });
        k.studio["colors"] = json!({ "sash": { "outside": "RAL7016" }, "onzin": { "inside": "RAL1000" } });
        k.studio["cells"]["0"]["colors"] = json!({ "bars": { "inside": "#ffffff", "outside": "" } });
        let c = &mut k.cells[0];
        c.hardware_set = crate::hardware::default_hardware_set(c.panel_type, Some(OpeningDirection::Left), 800., 1100., 24., &k.frame.material, Default::default());
        assert!(c.hardware_set.is_some());
        c.hardware = vec![crate::kozijn::Hardware { hardware_type: crate::kozijn::HardwareType::Closer, position: "boven".into(), brand: None, model: Some("X".into()) }];
        c.glaslat = Some(Default::default());
        c.roeden = Some(serde_json::from_value(json!({ "pattern": "free", "lines": [[[0., 0.5], [1., 0.5]]] })).unwrap());
        p.kozijnen.push(k);
        p
    }

    fn valid(desc: &Value, v: &Value, at: &str) {
        let ok = match desc["dataType"].as_str().unwrap() {
            "Real" => v.is_number(),
            "Integer" => v.is_u64(),
            "Boolean" => v.is_boolean(),
            "Enum" => desc["enumRestrictions"]["options"].as_array().unwrap().contains(v),
            "Object" => {
                // an object of others, without fields of its own
                let Some(known) = desc["objectRestrictions"]["values"].as_object() else { return assert!(v.is_object(), "{at}: {v}") };
                for (key, d) in known {
                    match v.get(key) {
                        Some(v) => valid(d, v, &format!("{at}.{key}")),
                        None => assert!(d["optional"] == true, "{at}.{key} ontbreekt"),
                    }
                }
                v.as_object().unwrap().keys().all(|key| known.contains_key(key))
            }
            "Array" => {
                v.as_array().unwrap().iter().for_each(|v| valid(&desc["arrayRestrictions"]["value"], v, at));
                true
            }
            _ => v.is_string(),
        };
        assert!(ok, "{at}: {v}");
    }

    #[test]
    fn the_file_is_one_tree_that_follows_our_schema() {
        follows_our_schema(project());
        follows_our_schema(crate::frame_detail::tests::full());
    }

    /// IFC swings to the Y axis of the element and looks that way, and ours points inwards.
    #[test]
    fn the_hinge_side_goes_to_ifc_and_back() {
        use OpeningDirection::{Inward, Outward};
        for (kind, side, way, expected) in [
            (PanelType::Door, "left", Some(Inward), "SINGLE_SWING_LEFT"),
            (PanelType::Door, "right", Some(Inward), "SINGLE_SWING_RIGHT"),
            (PanelType::Turn, "left", Some(Inward), "SIDEHUNGLEFTHAND"),
            (PanelType::Turn, "right", Some(Inward), "SIDEHUNGRIGHTHAND"),
            (PanelType::TurnTilt, "left", Some(Inward), "TILTANDTURNLEFTHAND"),
            (PanelType::TurnTilt, "right", Some(Inward), "TILTANDTURNRIGHTHAND"),
            (PanelType::Tilt, "", Some(Inward), "BOTTOMHUNG"),
            (PanelType::TopHung, "", Some(Inward), "TOPHUNG"),
            // no word for these
            (PanelType::Door, "left", Some(Outward), ""),
            (PanelType::Door, "right", Some(Outward), ""),
            (PanelType::Turn, "left", Some(Outward), ""),
            (PanelType::Turn, "right", Some(Outward), ""),
            (PanelType::Tilt, "", Some(Outward), ""),
            (PanelType::TopHung, "", Some(Outward), ""),
            // it swings outwards where nothing is said
            (PanelType::TopHung, "", None, ""),
            // sliding is no swing
            (PanelType::Sliding, "", Some(Outward), "SLIDINGHORIZONTAL"),
        ] {
            let mut p = Project::new("Proef", "P1");
            let mut k = Kozijn::new("Deur", "K1", 1000., 2300.);
            k.placement.orientation = 90.;
            k.cells[0].change_panel_opening(kind, way, &k.frame);
            k.studio = json!({ "cells": { "0": { "hinge": side } } });
            p.kozijnen.push(k);
            let mut doc = document(&p, "").unwrap();
            // our own file loses neither
            let own = crate::import::ifcx::read(&[&doc.to_string()]).unwrap();
            let cell = &own.fits.values().next().unwrap().cells[0];
            assert_eq!((cell.hinge_side.as_str(), json!(cell.opening_direction)), (side, json!(way.map_or(json!(""), |w| json!(w)))));
            // and back, for who does not know our own words
            for n in doc["data"].as_array_mut().unwrap() {
                let a = n["attributes"].as_object_mut().unwrap();
                a.retain(|key, _| !key.starts_with("openaec::frame::"));
            }
            let found = crate::import::ifcx::read(&[&doc.to_string()]).unwrap();
            let [door] = found.candidates.as_slice() else { panic!("{:?}", found.candidates) };
            assert_eq!((door.operation.as_str(), door.placement.as_ref().unwrap().orientation), (expected, 90.));
        }
    }

    pub(in crate::export) fn follows_our_schema(p: Project) {
        let doc = document(&p, "2026-12-22T00:00:00Z").unwrap();
        assert!(doc["header"].get("openaecSchema").is_none());
        assert!(doc["imports"][0]["uri"].as_str().unwrap().contains(&format!("/v{SCHEMA_VERSION}/")));
        let data = doc["data"].as_array().unwrap();
        let paths: BTreeSet<_> = data.iter().map(|n| n["path"].as_str().unwrap()).collect();
        assert_eq!(paths.len(), data.len());
        let mut parents = std::collections::HashMap::new();
        for node in data {
            for (name, c) in node["children"].as_object().into_iter().flatten() {
                assert!(!name.contains('/') && paths.contains(c.as_str().unwrap()), "{name}");
                *parents.entry(c.as_str().unwrap()).or_insert(0) += 1;
            }
            for (key, v) in node["attributes"].as_object().unwrap() {
                if key.starts_with("openaec::frame::") {
                    valid(&doc["schemas"][key]["value"], v, key);
                }
            }
        }
        // everything hangs on the project, once
        assert!(paths.iter().all(|n| parents.get(n).copied().unwrap_or(0) == usize::from(*n != ifc::spatial_ids(&p.id)[0].to_string())));
        for k in &p.kozijnen {
            assert!(paths.contains(k.id.to_string().as_str()));
            for item in compute_production_data(k).cut_list {
                let found = data.iter().filter(|n| n["attributes"]["openaec::frame::piece"]["pieceId"] == json!(item.piece_id));
                assert_eq!(found.count(), 1, "{}", item.piece_id);
            }
        }
    }

    #[test]
    fn the_only_leaf_is_told_in_the_words_of_ifc() {
        let mut p = project();
        let mut door = Kozijn::new("Deur", "K4", 1000., 2700.);
        door.add_row(400.);
        door.cells[1].panel_type = PanelType::Door;
        door.studio = json!({ "cells": { "1": { "hinge": "right" } } });
        let mut beside = Kozijn::new("Zijlicht", "K5", 2000., 2300.);
        beside.add_column(900.);
        beside.cells[0].panel_type = PanelType::Door;
        beside.studio = json!({ "cells": { "0": { "hinge": "left" } } });
        let mut bent = Kozijn::new("Zweepslag", "K6", 1800., 1900.);
        bent.frame.shape.shape_type = ShapeType::Arched;
        bent.frame.shape.arch_height = Some(700.);
        bent.add_column(866.);
        bent.set_whiplash(Some(120.)).unwrap();
        bent.cells[0].panel_type = PanelType::Turn;
        bent.studio = json!({ "cells": { "0": { "hinge": "left" } } });
        p.kozijnen.extend([door, beside, bent]);
        let doc = document(&p, "").unwrap();
        // a shared name: the release defines it, not the file
        assert!(doc["schemas"].get(OPERATION).is_none());
        let way = |k: &Kozijn| doc["data"].as_array().unwrap().iter().find(|n| n["path"] == json!(k.id)).unwrap()["attributes"][OPERATION].clone();
        // a light above the door is no matter, one beside it is; the third swings outwards
        assert_eq!(p.kozijnen.iter().map(way).collect::<Vec<_>>(), [Value::Null, Value::Null, Value::Null, json!("SINGLE_SWING_RIGHT"), Value::Null, Value::Null]);
    }

    #[test]
    fn the_paths_are_the_global_ids_of_the_ifc() {
        for p in [project(), frame_detail::tests::full()] {
            let path = std::env::temp_dir().join(format!("ofs-ifcx-{}.ifc", Uuid::new_v4()));
            ifc::generate_ifc_parts_project(&p, path.to_str().unwrap()).unwrap();
            let text = std::fs::read_to_string(&path).unwrap();
            std::fs::remove_file(&path).unwrap();
            let doc = document(&p, "").unwrap();
            let mut same = 0;
            for n in doc["data"].as_array().unwrap() {
                let (id, a) = (n["path"].as_str().unwrap(), &n["attributes"]);
                let class = a["bsi::ifc::class"]["code"].as_str().unwrap_or_default();
                // a cell and a line of the saw list without a body are not in the IFC
                if a.get("openaec::frame::cell").is_some() || (a.get("usd::usdgeom::mesh").is_none() && class == "IfcMember") {
                    continue;
                }
                let guid = crate::ifc_guid::uuid_to_ifc_guid(&Uuid::parse_str(id).unwrap());
                assert!(text.contains(&format!("('{guid}'")), "{class} {id}");
                if matches!(class, "IfcProject" | "IfcSite" | "IfcBuilding" | "IfcBuildingStorey") {
                    assert!(text.contains(&format!("{}('{guid}'", class.to_uppercase())), "{class}");
                    same += 1;
                }
            }
            assert_eq!(same, 4);
        }
    }

    #[test]
    fn the_version_stands_before_the_data() {
        let path = std::env::temp_dir().join(format!("ofs-ifcx-{}.ifcx", Uuid::new_v4()));
        let p = project();
        generate_ifcx(&p, path.to_str().unwrap()).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert!(text.find("\"imports\":").unwrap() < text.find("\"data\":").unwrap());
        let (mut a, mut b) = (serde_json::from_str::<Value>(&text).unwrap(), document(&p, "").unwrap());
        for d in [&mut a, &mut b] {
            d["header"]["timestamp"] = Value::Null;
        }
        assert_eq!(a, b);
    }

    #[test]
    fn nothing_is_written_that_the_file_cannot_hold() {
        let mut p = project();
        p.kozijnen.clear();
        assert!(generate_ifcx(&p, "empty.ifcx").unwrap_err().contains("geen kozijnen"));
        p.vliesgevels.push(crate::vliesgevel::grid::create_regular_grid(1200., 1200., 1200., 1200.));
        p.vliesgevels[0].mullion_width = 700.;
        assert!(document(&p, "").unwrap_err().contains("geen ruimte"));
        let mut p = project();
        p.kozijnen[0].cells[0].glazing.ug_value = f64::NAN;
        assert!(document(&p, "").unwrap_err().contains("ongeldig"));
    }
}
