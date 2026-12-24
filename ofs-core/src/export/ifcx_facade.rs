//! Curtain walls and combinations of frames in the IFCX export.
use std::collections::HashMap;

use serde_json::{json, Map, Value};
use uuid::Uuid;

use super::ifcx::{child, labelled, mesh, piece, round, without_null, Nodes};
use super::outline::Part;
use crate::{
    combination::CombinationKozijn,
    kozijn::{Kozijn, Material, Placement},
    production::CutListItem,
    profile::ProfileDefinition,
    vliesgevel::{production::compute_vliesgevel_production, system::depth_of, AnchorPoint, CurtainPanelType, Vliesgevel},
};

pub(super) const WALL: &str = "openaec::frame::curtainWall";
const PANEL: &str = "openaec::frame::curtainPanel";
const COMBINATION: &str = "openaec::frame::combination";

/// X width, Y inwards, Z up; the place is the lower left corner on the inside.
pub(super) fn transform(p: &Placement) -> Value {
    let (sin, cos) = p.orientation.to_radians().sin_cos();
    json!({ "transform": [
        [cos, sin, 0., 0.], [-sin, cos, 0., 0.], [0., 0., 1., 0.],
        [p.x / 1000., p.y / 1000., p.z / 1000., 1.],
    ] })
}

pub(super) fn add_curtain_wall(nodes: &mut Nodes, vg: &Vliesgevel, own: &[ProfileDefinition]) -> Result<(), String> {
    let (width, height) = (vg.overall_width, vg.overall_height);
    let (cols, rows) = (vg.column_zones(), vg.row_zones());
    let room = |zones: &[(f64, f64)]| zones.iter().all(|(a, b)| b - a > 0.);
    if !room(&cols) || !room(&rows) {
        return Err("een vak heeft geen ruimte tussen de stijlen en regels".into());
    }
    let layers = vg.layers(own);
    // the place of the wall is on the inside of the mullions
    let depth = if layers.clamp.is_some() { layers.depth } else { depth_of(&vg.mullion_profile, own) };
    // The drawing counts down from the top, `outside` is the way in from the outside face.
    let block = |x: (f64, f64), y: (f64, f64), thick: f64, outside: f64| Part {
        path: vec![[x.0, height - y.1], [x.1, height - y.1], [x.1, height - y.0], [x.0, height - y.0]],
        holes: vec![],
        role: "FrameMember",
        depth: thick,
        offset: depth - outside - thick,
        cell: None,
        cut: None,
    };
    let around = |middle: f64, size: f64| (middle - size / 2., middle + size / 2.);
    let (mw, tw) = (vg.mullion_width, vg.transom_width);

    // Where each line of the saw list is, and in which profile.
    let mut places = HashMap::new();
    let mark = &vg.mark;
    for (i, m) in vg.mullions.iter().enumerate() {
        places.insert(format!("{mark}-M{}", i + 1), (around(m.x_position, mw), (0., height), m.profile.as_ref().unwrap_or(&vg.mullion_profile)));
    }
    places.insert(format!("{mark}-ML"), ((0., mw), (0., height), &vg.mullion_profile));
    places.insert(format!("{mark}-MR"), ((width - mw, width), (0., height), &vg.mullion_profile));
    for (c, x) in cols.iter().enumerate() {
        for (i, t) in vg.transoms.iter().enumerate() {
            places.insert(format!("{mark}-T{}-{}", i + 1, c + 1), (*x, around(t.y_position, tw), t.profile.as_ref().unwrap_or(&vg.transom_profile)));
        }
        places.insert(format!("{mark}-TB-{}", c + 1), (*x, (0., tw), &vg.transom_profile));
        places.insert(format!("{mark}-TT-{}", c + 1), (*x, (height - tw, height), &vg.transom_profile));
    }

    let mut children = Map::new();
    let mut pieces = vec![];
    let made = compute_vliesgevel_production(vg);
    let colour = if matches!(vg.material, Material::Wood(_)) { [0.55, 0.35, 0.2] } else { [0.8, 0.8, 0.8] };
    let list: Vec<&CutListItem> = made.mullion_list.iter().chain(&made.transom_list).collect();
    for item in list {
        let (x, y, profile) = places.remove(&item.piece_id).ok_or("onbekend onderdeel in de zaaglijst")?;
        let id = Uuid::new_v5(&vg.id, format!("ifcx:{}", item.piece_id.trim_start_matches(mark.as_str())).as_bytes());
        let mut a = labelled("IfcMember", &item.piece_id);
        a.insert("usd::usdgeom::mesh".into(), {
            // the member itself, and what clamps the glass in front of it
            let body = block(x, y, depth_of(profile, own), layers.member);
            let clamp = layers.clamp.map(|c| block(x, y, c, 0.));
            mesh(&[&body].into_iter().chain(&clamp).collect::<Vec<_>>(), height)?
        });
        a.insert("bsi::ifc::presentation::diffuseColor".into(), json!(colour));
        a.insert("bsi::ifc::presentation::opacity".into(), json!(1.));
        a.insert("openaec::material".into(), json!({ "name": item.material }));
        a.insert("openaec::frame::piece".into(), piece(item));
        nodes.add(id, Map::new(), a)?;
        child(&mut children, &item.piece_id, id);
        pieces.push(id.to_string());
    }

    let mut panels = vec![];
    for p in &vg.panels {
        let (Some(x), Some(y)) = (cols.get(p.col), rows.get(p.row)) else { continue };
        let id = Uuid::new_v5(&vg.id, format!("ifcx:panel:{}:{}", p.row, p.col).as_bytes());
        let label = format!("{} {}-{}", p.panel_type.label_nl(), p.row + 1, p.col + 1);
        let class = match p.panel_type {
            CurtainPanelType::Door => "IfcDoor",
            CurtainPanelType::OpenableWindow => "IfcWindow",
            _ => "IfcPlate",
        };
        let glass = p.glazing.as_ref().filter(|_| p.panel_type.is_glazed());
        let thick = layers.thickness(p);
        let mut a = labelled(class, &label);
        a.insert("usd::usdgeom::mesh".into(), mesh(&[&block(*x, *y, thick, layers.glass)], height)?);
        let (colour, opacity) = if p.panel_type.is_glazed() { ([0.7, 0.85, 0.95], 0.3) } else { ([0.6, 0.6, 0.6], 1.) };
        a.insert("bsi::ifc::presentation::diffuseColor".into(), json!(colour));
        a.insert("bsi::ifc::presentation::opacity".into(), json!(opacity));
        if p.panel_type.is_operable() {
            a.insert("bsi::ifc::prop::IsExternal".into(), json!(true));
        }
        if p.panel_type.is_glazed() {
            a.insert("openaec::material".into(), json!({ "name": "Glas" }));
        }
        if let Some(g) = glass {
            a.insert("openaec::frame::glazing".into(), super::ifcx::glazing(g));
        }
        if let Some(set) = &p.hardware_set {
            a.insert("openaec::frame::hardware".into(), without_null(json!(set)));
        }
        a.insert(PANEL.into(), without_null(json!({
            "column": p.col, "row": p.row, "panelType": p.panel_type,
            "widthMm": round(x.1 - x.0), "heightMm": round(y.1 - y.0),
            "openingDirection": p.opening_direction,
        })));
        nodes.add(id, Map::new(), a)?;
        child(&mut children, &label, id);
        panels.push(id.to_string());
    }

    let anchors = |list: &[AnchorPoint]| (!list.is_empty()).then(|| list.iter()
        .map(|a| json!({ "alongMm": a.position_along, "anchorType": a.anchor_type })).collect::<Vec<_>>());
    let mut a = labelled("IfcCurtainWall", if vg.name.is_empty() { mark } else { &vg.name });
    a.insert("bsi::ifc::prop::IsExternal".into(), json!(true));
    a.insert("bsi::ifc::prop::TypeName".into(), json!(mark));
    a.insert("bsi::ifc::prop::Height".into(), json!(height / 1000.));
    a.insert("openaec::material".into(), json!({ "name": vg.material.label_nl() }));
    a.insert(WALL.into(), without_null(json!({
        "mark": mark,
        "outerWidthMm": width,
        "outerHeightMm": height,
        "mullionWidthMm": mw,
        "transomWidthMm": tw,
        "mullionProfile": vg.mullion_profile,
        "transomProfile": vg.transom_profile,
        "mullions": vg.mullions.iter().map(|m| json!({ "xMm": m.x_position, "profile": m.profile, "anchors": anchors(&m.anchors) })).collect::<Vec<_>>(),
        "transoms": vg.transoms.iter().map(|t| json!({ "yMm": t.y_position, "profile": t.profile, "anchors": anchors(&t.anchors) })).collect::<Vec<_>>(),
        "structuralType": vg.structural_type,
        "thermalBreakWidthMm": vg.thermal_break_width,
        "system": vg.system.as_ref().map(|s| json!({ "id": s.id, "mullionDepthMm": s.mullion_depth, "transomDepthMm": s.transom_depth })),
        "panels": panels,
        "pieces": pieces,
    })));
    a.insert("usd::xformop".into(), transform(&vg.placement));
    nodes.add(vg.id, children, a)
}

/// The frames of the combinations, each at its place in its combination.
///
/// A frame that stands somewhere in the model stays there, and says where its
/// combination is; the others follow from their offsets. A frame has one place
/// in the tree: who uses it again gets an occurrence of it. The placement of
/// the frames in `frames` becomes that within the combination.
pub(super) fn add_combinations(nodes: &mut Nodes, combinations: &[CombinationKozijn], originals: &[Kozijn], frames: &mut [Kozijn], storey: &mut Map<String, Value>) -> Result<Vec<Uuid>, String> {
    // every place of a mark, in the order in which they are given out
    let mut free: HashMap<Uuid, Vec<usize>> = HashMap::new();
    let mut at = 0;
    for k in originals {
        let count = crate::ifc_marks::instances(k)?.len().max(1);
        free.insert(k.id, (at..at + count).collect());
        at += count;
    }
    let first: HashMap<Uuid, Uuid> = originals.iter().map(|k| (k.id, frames[free[&k.id][0]].id)).collect();
    let mut inside = vec![];
    for c in combinations {
        // a frame that was removed from the project is still named here
        let members: Vec<_> = c.members.iter().filter_map(|m| Some((m, originals.iter().find(|k| k.id == m.kozijn_id)?))).collect();
        if members.is_empty() {
            continue;
        }
        let bottom = members.iter().map(|(m, k)| m.offset_y + k.frame.outer_height).fold(f64::MIN, f64::max);
        let left = members.iter().map(|(m, _)| m.offset_x).fold(f64::MAX, f64::min);
        let top = members.iter().map(|(m, _)| m.offset_y).fold(f64::MAX, f64::min);
        let right = members.iter().map(|(m, k)| m.offset_x + k.frame.outer_width).fold(f64::MIN, f64::max);
        let own = |i: usize| (members[i].0.offset_x - left, bottom - members[i].0.offset_y - members[i].1.frame.outer_height);
        let placed = |p: &Placement| p.wall_id.is_some() || [p.x, p.y, p.z, p.orientation].iter().any(|v| *v != 0.);
        // the corner of the combination when member `i` is at `p`
        let corner = |i: usize, p: &Placement| {
            let ((x, z), (sin, cos)) = (own(i), p.orientation.to_radians().sin_cos());
            Placement { wall_id: None, x: p.x - cos * x, y: p.y - sin * x, z: p.z - z, orientation: p.orientation }
        };
        let fits = |i: usize, base: &Placement, p: &Placement| {
            let (at, (x, z)) = (within(base, p), own(i));
            (at.x - x).abs().max(at.y.abs()).max((at.z - z).abs()) < 1. && at.orientation.abs() < 0.01
        };
        // Of a mark with more places, those that fit each other: the corner that suits most members.
        let mut corners = vec![];
        for (i, (_, k)) in members.iter().enumerate() {
            corners.extend(free[&k.id].iter().map(|n| &frames[*n].placement).filter(|p| placed(p)).map(|p| corner(i, p)));
        }
        let suits = |base: &Placement| members.iter().enumerate().filter(|(i, (_, k))| free[&k.id].iter().any(|n| fits(*i, base, &frames[*n].placement))).count();
        let mut best = (0, Placement::default());
        for at in corners.into_iter().take(500) {
            let n = suits(&at);
            if n > best.0 {
                best = (n, at);
            }
        }
        let base = best.1;
        let mut taken = vec![None; members.len()];
        for exact in [true, false] {
            for (i, (_, k)) in members.iter().enumerate() {
                if taken[i].is_some() {
                    continue;
                }
                let list = free.get_mut(&k.id).ok_or("onbekend kozijn")?;
                let n = if exact { list.iter().position(|n| fits(i, &base, &frames[*n].placement)) } else { (!list.is_empty()).then_some(0) };
                taken[i] = n.map(|n| list.remove(n));
            }
        }

        let mut children = Map::new();
        let mut paths = vec![];
        for (i, (m, k)) in members.iter().enumerate() {
            let (x, z) = own(i);
            let beside = Placement { x, z, ..Default::default() };
            let id = match taken[i] {
                Some(n) => {
                    let f = &mut frames[n];
                    let p = &f.placement;
                    f.placement = if placed(p) { within(&base, p) } else { beside };
                    inside.push(f.id);
                    f.id
                }
                None => {
                    let id = Uuid::new_v5(&c.id, format!("ifcx:member:{i}").as_bytes());
                    nodes.occurrence(id, first[&k.id], transform(&beside))?;
                    id
                }
            };
            child(&mut children, &k.mark, id);
            paths.push((m.kozijn_id, id, json!({ "frame": id.to_string(), "offsetXMm": m.offset_x, "offsetYMm": m.offset_y })));
        }
        let path = |id: Uuid| paths.iter().find(|p| p.0 == id).map(|p| p.1.to_string());
        let couplings: Vec<Value> = c.couplings.iter().filter_map(|l| Some(json!({
            "from": path(l.member_a_id)?, "to": path(l.member_b_id)?,
            "couplingType": l.coupling_type, "widthMm": l.coupling_width,
        }))).collect();

        let name = [&c.name, &c.mark].into_iter().find(|n| !n.trim().is_empty()).map_or("Kozijncombinatie", |n| n.as_str());
        let mut a = labelled("IfcElementAssembly", name);
        if !c.mark.trim().is_empty() {
            a.insert("bsi::ifc::prop::TypeName".into(), json!(c.mark));
        }
        a.insert(COMBINATION.into(), json!({
            "mark": c.mark,
            "outerWidthMm": round(right - left),
            "outerHeightMm": round(bottom - top),
            "members": paths.iter().map(|p| &p.2).collect::<Vec<_>>(),
            "couplings": couplings,
        }));
        a.insert("usd::xformop".into(), transform(&base));
        nodes.add(c.id, children, a)?;
        child(storey, name, c.id);
    }
    Ok(inside)
}

/// The same place, seen from `base`.
fn within(base: &Placement, p: &Placement) -> Placement {
    let (sin, cos) = base.orientation.to_radians().sin_cos();
    let (dx, dy) = (p.x - base.x, p.y - base.y);
    // no noise in the last digits
    let fine = |v: f64| (v * 1e6).round() / 1e6 + 0.;
    Placement {
        wall_id: p.wall_id.clone(),
        x: fine(cos * dx + sin * dy),
        y: fine(cos * dy - sin * dx),
        z: fine(p.z - base.z),
        orientation: p.orientation - base.orientation,
    }
}

#[cfg(test)]
mod tests {
    use super::super::ifcx::{document, tests::follows_our_schema};
    use super::*;
    use crate::{
        combination::CouplingType,
        kozijn::Project,
        profile::ProfileRef,
        vliesgevel::{grid, AnchorType, StructuralType},
    };

    fn node<'a>(doc: &'a Value, id: Uuid) -> &'a Value {
        doc["data"].as_array().unwrap().iter().find(|n| n["path"] == json!(id)).unwrap()
    }
    /// The box of a mesh in mm: along, inwards, up.
    fn bounds(n: &Value) -> [[i64; 2]; 3] {
        let points = n["attributes"]["usd::usdgeom::mesh"]["points"].as_array().unwrap();
        [0, 1, 2].map(|i| {
            let all = points.iter().map(|p| (p[i].as_f64().unwrap() * 1000.).round() as i64);
            [all.clone().min().unwrap(), all.max().unwrap()]
        })
    }

    fn facade() -> Project {
        let mut p = Project::new("Gevel", "P1");
        let mut vg = grid::template_shopfront(6000., 3600.);
        vg.placement = Placement { x: 1000., y: 2000., z: 300., orientation: 90., ..Default::default() };
        vg.mullions[0].anchors.push(AnchorPoint { position_along: 100., anchor_type: AnchorType::Bracket });
        vg.structural_type = Some(StructuralType::Stick);
        vg.thermal_break_width = Some(24.);
        vg.panel_at_mut(1, 1).unwrap().panel_type = CurtainPanelType::SpandrelPanel;
        p.vliesgevels.push(vg);
        p
    }

    #[test]
    fn a_curtain_wall_is_filled_without_overlap() {
        let p = facade();
        follows_our_schema(p.clone());
        let doc = document(&p, "").unwrap();
        let vg = &p.vliesgevels[0];
        let wall = node(&doc, vg.id);
        assert_eq!(wall["attributes"]["bsi::ifc::class"]["code"], "IfcCurtainWall");
        let parts: Vec<&Value> = wall["children"].as_object().unwrap().values().map(|c| node(&doc, c.as_str().unwrap().parse().unwrap())).collect();
        // seen from the front the parts together are the whole wall, once
        let boxes: Vec<_> = parts.iter().map(|n| bounds(n)).collect();
        let area: i64 = boxes.iter().map(|[x, _, z]| (x[1] - x[0]) * (z[1] - z[0])).sum();
        assert_eq!(area, 6000 * 3600);
        for (i, a) in boxes.iter().enumerate() {
            assert!(a[0][0] >= 0 && a[0][1] <= 6000 && a[2][0] >= 0 && a[2][1] <= 3600);
            // between the outside and the depth of the profile, inwards
            assert!(a[1][0] >= -114 && a[1][1] <= 0, "{a:?}");
            for b in &boxes[i + 1..] {
                assert!([0, 2].iter().any(|&n| a[n][1] <= b[n][0] || b[n][1] <= a[n][0]), "{a:?} {b:?}");
            }
        }
        // the door stands at the ground
        let door = parts.iter().find(|n| n["attributes"]["bsi::ifc::class"]["code"] == "IfcDoor").unwrap();
        assert_eq!((bounds(door)[0], bounds(door)[2]), ([50, 1975], [50, 2375]));
        // every line of the saw list has its body, as long as the line says
        let made = compute_vliesgevel_production(vg);
        for item in made.mullion_list.iter().chain(&made.transom_list) {
            let n = parts.iter().find(|n| n["attributes"]["openaec::frame::piece"]["pieceId"] == json!(item.piece_id)).unwrap();
            let b = bounds(n);
            assert_eq!((b[0][1] - b[0][0]).max(b[2][1] - b[2][0]) as f64, item.net_length_mm, "{}", item.piece_id);
        }
        let found = crate::import::ifcx::read(&[&doc.to_string()]).unwrap();
        // all parts are in the picture, the door too
        assert_eq!(found.parts.len(), parts.len());
        assert!(found.candidates.is_empty() && found.notes.is_empty(), "{:?}", found.notes);
    }

    #[test]
    fn a_system_has_its_members_behind_the_glass_and_comes_back() {
        let mut p = facade();
        let id = p.vliesgevels[0].id.to_string();
        let change = json!({ "op": "system", "id": "reynaers-cw50", "mullionDepth": 105, "transomDepth": 62.5 });
        crate::vliesgevel::edit::edit(&mut p, &id, serde_json::from_value(change).unwrap()).unwrap();
        follows_our_schema(p.clone());
        let doc = document(&p, "").unwrap();
        let vg = &p.vliesgevels[0];
        let layers = vg.layers(&[]);
        let wall = node(&doc, vg.id);
        let part = |name: &str| bounds(node(&doc, wall["children"][name].as_str().unwrap().parse().unwrap()))[1];
        let mm = |outside: f64| (outside - layers.depth).round() as i64;
        let inward = |a: f64, b: f64| { let mut r = [-mm(a) , -mm(b)].map(|v| -v); r.sort(); r };
        // Y runs inwards to 0 on the inside of the mullions
        assert_eq!(part("VG01-M1"), inward(0., layers.depth));
        assert_eq!(part("VG01-TB-1"), inward(0., layers.member + 62.5));
        let glass = part("Glas 1-2");
        assert_eq!(glass[0], mm(layers.glass));
        assert!(glass[1] < mm(layers.member));
        let found = crate::import::ifcx::read(&[&doc.to_string()]).unwrap();
        assert_eq!(found.curtain_walls[0].wall.system, vg.system);
    }

    #[test]
    fn a_curtain_wall_comes_back_as_it_was() {
        let mut p = facade();
        let mut own = crate::frame_detail::tests::full().custom_profiles[0].clone();
        own.depth = 160.;
        p.vliesgevels[0].mullion_profile = ProfileRef { id: own.id.clone(), name: own.name.clone() };
        p.custom_profiles.push(own);
        p.vliesgevels[0].placement.orientation = 215.5;
        let found = crate::import::ifcx::read(&[&document(&p, "").unwrap().to_string()]).unwrap();
        let guid = found.curtain_walls[0].guid.clone();
        assert!(found.parts.iter().all(|s| s.guid.as_ref() == Some(&guid)) && found.parts.iter().any(|s| s.glass));
        let mut back = Project::new("Terug", "2");
        back.vliesgevels.push(grid::template_unitized(3000., 3000.));
        let add = |back: &mut Project| crate::import::ifcx_facade::add(back, &found, &[], &HashMap::new(), &[guid.clone()], "x");
        let added = add(&mut back).unwrap();
        assert_eq!((added.curtain_wall, added.frame), (Some(p.vliesgevels[0].id), None));
        // that mark was taken
        assert_eq!(back.vliesgevels[1].mark, "VG01 (2)");
        back.vliesgevels[1].mark = "VG01".into();
        assert_eq!(json!(back.vliesgevels[1]), json!(p.vliesgevels[0]));
        assert_eq!(json!(back.custom_profiles), json!(p.custom_profiles));
        // twice is once too many, and changes nothing
        assert!(add(&mut back).unwrap_err().contains("staat al"));
        assert_eq!(back.vliesgevels.len(), 2);

        // one panel gone: no wall with a hole in it
        let mut doc = document(&p, "").unwrap();
        doc["data"].as_array_mut().unwrap().retain(|n| n["attributes"][PANEL]["panelType"] != "door");
        let broken = crate::import::ifcx::read(&[&doc.to_string()]).unwrap();
        assert!(broken.curtain_walls.is_empty() && broken.notes[0].contains("VG01"), "{:?}", broken.notes);
    }

    #[test]
    fn a_combination_comes_back_with_its_frames() {
        let mut p = Project::new("Pui", "P1");
        for (mark, width) in [("A", 1000.), ("B", 1500.)] {
            p.kozijnen.push(Kozijn::new(mark, mark, width, 1200.));
        }
        let [a, b] = [0, 1].map(|i| p.kozijnen[i].id);
        let mut combo = CombinationKozijn::new("Voorpui", "PUI1");
        combo.add_member(a, 0., 0.);
        combo.add_member(b, 1000., 0.);
        combo.add_member(b, 2500., 0.);
        combo.add_coupling(a, b, CouplingType::SideToSide, 80.);
        p.kozijnen[0].placement = Placement { x: 5000., y: 700., z: 3000., orientation: 90., ..Default::default() };
        p.combinations.push(combo);
        let text = document(&p, "").unwrap().to_string();
        let found = crate::import::ifcx::read(&[&text]).unwrap();
        let measures: HashMap<String, crate::ifc_marks::Measure> = found.fits.iter().map(|(guid, fit)| (guid.clone(), crate::ifc_marks::Measure {
            width: fit.width, height: fit.height, depth: 114., offset: [0., 114., 0.], signature: "s".into(), ..Default::default()
        })).collect();
        // the last first: the order of choosing is no matter
        let mut all: Vec<_> = found.candidates.iter().map(|c| (c.guid.clone(), 0)).collect();
        all.reverse();
        let mut back = Project::new("Terug", "2");
        let added = crate::import::ifcx_facade::add(&mut back, &found, &all, &measures, &[], "x").unwrap();
        assert_eq!((added.combinations, back.kozijnen.len()), (1, 2));
        let c = &back.combinations[0];
        assert_eq!((c.id, c.name.as_str(), c.mark.as_str()), (p.combinations[0].id, "Voorpui", "PUI1"));
        let marks: Vec<_> = c.members.iter().map(|m| (back.kozijnen.iter().find(|k| k.id == m.kozijn_id).unwrap().frame.outer_width, m.offset_x, m.offset_y)).collect();
        assert_eq!(marks, [(1000., 0., 0.), (1500., 1000., 0.), (1500., 2500., 0.)]);
        assert_eq!((c.couplings.len(), c.couplings[0].coupling_width), (1, 80.));
        // and out again: everyone at the same place, and each member with the frame that stands there
        let doc = document(&back, "").unwrap();
        for m in node(&doc, c.id)["attributes"][COMBINATION]["members"].as_array().unwrap() {
            let at = &node(&doc, m["frame"].as_str().unwrap().parse().unwrap())["attributes"]["usd::xformop"]["transform"][3];
            assert!((at[0].as_f64().unwrap() * 1000. - m["offsetXMm"].as_f64().unwrap()).abs() < 0.01, "{at} {m}");
        }
        let sorted = |p: &Project| {
            let mut v: Vec<_> = places(p).into_iter().map(|f| f.1.map(|v| v.round() as i64)).collect();
            v.sort();
            v
        };
        assert_eq!(sorted(&back), sorted(&p));

        // without one of its frames there is no combination
        let mut part = Project::new("Deel", "3");
        let added = crate::import::ifcx_facade::add(&mut part, &found, &all[1..], &measures, &[], "x").unwrap();
        assert_eq!((added.combinations, part.combinations.len()), (0, 0));
    }

    /// Where the frames of a file are in the model.
    fn places(p: &Project) -> Vec<(String, [f64; 4])> {
        let found = crate::import::ifcx::read(&[&document(p, "").unwrap().to_string()]).unwrap();
        let mut all: Vec<_> = found.candidates.iter().map(|c| {
            let at = c.placement.as_ref().unwrap();
            assert_eq!(at.wall_id, None);
            // the reader gives the outside corner, the frame has its place on the inside
            let (sin, cos) = at.orientation.to_radians().sin_cos();
            (c.type_name.clone(), [(at.x - 114. * sin).round(), (at.y + 114. * cos).round(), at.z, at.orientation])
        }).collect();
        all.sort_by(|a, b| a.0.cmp(&b.0).then(b.1[2].total_cmp(&a.1[2])));
        all
    }

    #[test]
    fn a_combination_puts_its_frames_side_by_side() {
        let mut p = Project::new("Pui", "P1");
        for (mark, width, height) in [("A", 1000., 2300.), ("B", 1500., 1200.), ("C", 900., 900.)] {
            p.kozijnen.push(Kozijn::new(mark, mark, width, height));
        }
        let [a, b, c] = [0, 1, 2].map(|i| p.kozijnen[i].id);
        let mut combo = CombinationKozijn::new("Voorpui", "PUI1");
        combo.add_member(a, 0., 0.);
        combo.add_member(b, 1000., 0.);
        // the same frame once more, below the first
        combo.add_member(b, 1000., 1200.);
        combo.add_member(Uuid::new_v4(), 5000., 0.);
        combo.add_coupling(a, b, CouplingType::SideToSide, 100.);
        combo.add_coupling(a, Uuid::new_v4(), CouplingType::Corner, 100.);
        p.combinations.push(combo);
        follows_our_schema(p.clone());
        let at = |x, y, z, o| [x, y, z, o];
        // offsets count from the top, places from the bottom
        assert_eq!(places(&p), [
            ("A".into(), at(0., 0., 100., 0.)), ("B".into(), at(1000., 0., 1200., 0.)), ("B".into(), at(1000., 0., 0., 0.)), ("C".into(), at(0., 0., 0., 0.)),
        ]);
        let doc = document(&p, "").unwrap();
        let own = &node(&doc, p.combinations[0].id)["attributes"][COMBINATION];
        assert_eq!((own["members"].as_array().unwrap().len(), own["couplings"].as_array().unwrap().len()), (3, 1));
        assert_eq!((own["outerWidthMm"].as_f64(), own["outerHeightMm"].as_f64()), (Some(2500.), Some(2400.)));

        // a frame that has its place takes the others along, and keeps it
        p.kozijnen[1].placement = Placement { x: 5000., y: 700., z: 3000., orientation: 90., ..Default::default() };
        assert_eq!(places(&p)[..3], [
            ("A".into(), at(5000., -300., 1900., 90.)), ("B".into(), at(5000., 700., 3000., 90.)), ("B".into(), at(5000., 700., 1800., 90.)),
        ]);
        // a frame in two combinations stands once in the tree
        let mut other = CombinationKozijn::new("", "");
        other.add_member(c, 300., 0.);
        other.add_member(a, 1200., 0.);
        p.combinations.push(other);
        p.combinations.push(CombinationKozijn::new("Leeg", "L"));
        follows_our_schema(p.clone());
        assert_eq!(places(&p).len(), 5);
    }
}
