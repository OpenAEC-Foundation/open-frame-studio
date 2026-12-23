//! What an IFCX file holds of a frame besides its size, cells, colours and
//! profiles: ornaments, timber joints and the connection to the wall.
//! Written and read in one place, so that the two stay each other's mirror.
//!
//! The values are those of the project file. Only where the model leaves the
//! unit of a number unsaid, its name in the IFCX file says it.
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::{
    carving::Carving,
    curved_timber::FreeCornerChoice,
    edge::{Aansluiting, EdgeConfig},
    joint::Joint,
    kozijn::{FrameOrnament, Kozijn, TrimPart},
};

pub(crate) const ORNAMENT: &str = "openaec::frame::ornament";
pub(crate) const JOINTS: &str = "openaec::frame::joints";
pub(crate) const CONNECTION: &str = "openaec::frame::connection";
pub(crate) const FILLING: &str = "openaec::frame::filling";

/// Each part only where the source gives it.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FrameDetail {
    pub ornament: Option<Ornament>,
    pub joints: Option<Joints>,
    pub connection: Option<Connection>,
}

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Ornament {
    pub trim_parts: Vec<TrimPart>,
    pub carvings: Vec<Carving>,
    pub motifs: Vec<FrameOrnament>,
}

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Joints {
    /// Top left, top right, bottom left, bottom right.
    pub corners: Vec<Joint>,
    pub configured: bool,
    pub sash: Option<Joint>,
    pub free_corners: Vec<FreeCornerChoice>,
}

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Connection {
    /// Left, right, top, bottom.
    pub edges: Vec<EdgeConfig>,
    pub frame: Aansluiting,
}

impl FrameDetail {
    pub(crate) fn of(k: &Kozijn) -> Self {
        let f = &k.frame;
        Self {
            ornament: (!k.trim_parts.is_empty() || !k.carvings.is_empty() || !k.ornaments.is_empty()).then(|| Ornament {
                trim_parts: k.trim_parts.clone(),
                carvings: k.carvings.clone(),
                motifs: k.ornaments.clone(),
            }),
            joints: Some(Joints {
                corners: f.corner_joints.clone(),
                configured: f.joints_configured,
                sash: f.sash_joint.clone(),
                free_corners: f.shape.free_corners.clone(),
            }),
            connection: (!f.edges.is_empty() || !f.aansluiting.is_default())
                .then(|| Connection { edges: f.edges.clone(), frame: f.aansluiting.clone() }),
        }
    }

    /// Through the checks the screens use as well. Gives what those refused.
    pub(crate) fn give(&self, k: &mut Kozijn) -> Vec<String> {
        let mut refused = vec![];
        let mut check = |done: Result<(), String>| refused.extend(done.err());
        if let Some(o) = &self.ornament {
            check(k.set_trim_parts(&json!(o.trim_parts).to_string()));
            check(k.set_carvings(&json!(o.carvings).to_string()));
            k.ornaments = o.motifs.clone();
        }
        if let Some(j) = &self.joints {
            k.frame.corner_joints = j.corners.clone();
            k.frame.joints_configured = j.configured;
            k.frame.sash_joint = j.sash.clone();
            k.frame.shape.free_corners = j.free_corners.clone();
        }
        if let Some(c) = &self.connection {
            for (side, edge) in c.edges.iter().enumerate() {
                check(k.frame.set_edge_config(side, &json!(edge).to_string()));
            }
            check(k.frame.set_aansluiting(&json!(c.frame).to_string()));
        }
        refused
    }

    pub(crate) fn write(&self, to: &mut Map<String, Value>) {
        let mut put = |key: &str, v: Option<Value>, units: fn(&mut Value, bool)| {
            if let Some(mut v) = v {
                units(&mut v, false);
                to.insert(key.into(), v);
            }
        };
        put(ORNAMENT, self.ornament.as_ref().map(|v| json!(v)), ornament_units);
        put(JOINTS, self.joints.as_ref().map(|v| json!(v)), joint_units);
        put(CONNECTION, self.connection.as_ref().map(|v| json!(v)), connection_units);
    }

    /// `attr` gives an attribute of the frame; `lost` is told what it cannot read.
    pub(crate) fn read<'a>(attr: impl Fn(&str) -> Option<&'a Value>, mut lost: impl FnMut(&'static str)) -> Self {
        Self {
            ornament: read(attr(ORNAMENT), ornament_units, || lost("Sierdelen")),
            joints: read(attr(JOINTS), joint_units, || lost("Verbindingen")),
            connection: read(attr(CONNECTION), connection_units, || lost("Aansluiting op de wand")),
        }
    }
}

fn read<T: DeserializeOwned>(v: Option<&Value>, units: fn(&mut Value, bool), mut lost: impl FnMut()) -> Option<T> {
    let mut v = v?.clone();
    units(&mut v, true);
    T::deserialize(v).map_err(|_| lost()).ok()
}

/// Gives keys of an object their unit, or takes it off again.
fn unit(v: Option<&mut Value>, unit: &str, keys: &[&str], back: bool) {
    let Some(o) = v.and_then(Value::as_object_mut) else { return };
    for key in keys {
        let named = format!("{key}{unit}");
        let (from, to) = if back { (named.as_str(), *key) } else { (*key, named.as_str()) };
        if let Some(v) = o.remove(from) {
            o.insert(to.into(), v);
        }
    }
}
fn each<'a>(v: &'a mut Value, key: &str) -> impl Iterator<Item = &'a mut Value> {
    v.get_mut(key).and_then(Value::as_array_mut).into_iter().flatten()
}

fn ornament_units(v: &mut Value, back: bool) {
    each(v, "trimParts").for_each(|p| unit(Some(p), "Mm", &["x", "y"], back));
    each(v, "motifs").for_each(|p| {
        unit(Some(p), "Mm", &["x", "y", "size"], back);
        unit(Some(p), "Deg", &["rotation"], back);
    });
}
fn joint_units(v: &mut Value, back: bool) {
    let one = |j: &mut Value| {
        unit(Some(j), "Deg", &["angle"], back);
        unit(Some(j), "Mm", &["penLength"], back);
    };
    each(v, "corners").for_each(one);
    v.get_mut("sash").into_iter().for_each(one);
}
fn connection_units(v: &mut Value, back: bool) {
    for edge in each(v, "edges") {
        unit(Some(edge), "Mm", &["randsponningDepth", "randsponningWidth"], back);
        unit(edge.get_mut("carrier"), "Mm", &["width", "height"], back);
        each(edge, "overig").for_each(|lat| unit(Some(lat), "Mm", &["width", "height"], back));
        unit(edge.get_mut("timberDetail"), "Mm", &["gap", "stops", "base", "aboveWater"], back);
        unit(edge.get_mut("timberDetail"), "Deg", &["slope"], back);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{ifc_marks, kozijn::{Material, OpeningDirection, PanelType, Project, ShapeType}, profile::{ProfileDefinition, ProfileRef, ProfileSnapshot}};
    use std::collections::HashMap;

    fn from<T: DeserializeOwned>(v: Value) -> T {
        serde_json::from_value(v).unwrap()
    }

    /// Everything a user can choose on a frame that this module keeps.
    pub(crate) fn full() -> Project {
        let mut p = Project::new("Alles", "A1");
        let own = |id: &str| -> ProfileDefinition { from(json!({
            "id": id, "name": format!("Profiel {id}"), "material": "wood", "materialSubtype": "accoya", "width": 67, "depth": 114, "sightline": 50,
            "glazingRebate": 17, "crossSection": [[0, 0], [67, 0], [67, 114], [0, 114]], "ufValue": 1.6, "applicableAs": ["frame", "kozijn_stijl"],
            "sponning": { "sponningType": "draaikiep", "width": 12, "depth": 17, "position": "binnen", "opdekWidth": 13, "rubberCount": 2, "slopeDegrees": 9 },
            "kvtType": "a1", "profileSeries": "67", "isParametric": true, "glaslatWidth": 13, "jointPlanes": [30.5, 60],
            "grooveFigures": [{ "points": [[0, 0], [12, 17]], "category": "rubber_groef", "label": "R" }],
            "chambers": { "width": 3, "widthMm": 4 }, "supplier": "Eigen werk" })) };
        p.custom_profiles = vec![own("eigen-stijl"), own("eigen-lat"), own("ongebruikt")];
        let named = |id: &str| ProfileRef { id: id.into(), name: format!("Profiel {id}") };
        let snapshot: ProfileSnapshot = from(json!({ "systemId": "s", "sealingLevels": 2, "sponningDiepte": 12, "sponningHoogte": 17, "beadPosition": "binnen", "glasinval": 15.5 }));

        let mut k = Kozijn::new("Hout", "K1", 2400., 1500.);
        k.add_column(1100.);
        k.grid.columns[1].divider_profile = Some(named("tussenstijl"));
        let f = &mut k.frame;
        f.material = from(json!({ "wood": "accoya" }));
        (f.profile, f.left_profile, f.sill_profile) = (named("stijl"), Some(named("eigen-stijl")), Some(named("dorpel")));
        (f.top_material, f.profile_snapshot) = (Some(from(json!({ "wood": "eiken" }))), Some(snapshot.clone()));
        f.profile_set = Some(crate::template::builtin_sjablonen().remove(0));
        f.corner_joints = vec![from(json!({ "jointType": "finger", "throughMember": "dorpel", "angle": 90, "penLength": 35,
            "finger": { "tenonShoulderMm": 12, "throughShoulderMm": 3, "endDeductionMm": 1 } })); 4];
        (f.joints_configured, f.sash_joint) = (true, Some(from(json!({ "jointType": "verstek", "throughMember": "stijl", "angle": 45 }))));
        let edge = json!({ "randsponningType": "kalksponning", "randsponningDepth": 6, "randsponningWidth": 40, "stelruimteMm": 8, "anchorSpacingMm": 600,
            "carrier": { "kind": "stelkozijn", "width": 90, "height": 22, "material": "vuren", "profile": named("eigen-lat"), "offsetMm": 5 },
            "overig": [{ "kind": "aftimmerlat", "width": 45, "height": 18, "material": "grenen" }], "parts": [{ "kind": "lood", "widthMm": 150, "ponds": 18, "note": "voet" }],
            "water": { "material": "epdm", "widthMm": 200, "fixing": "keder" }, "seals": { "buiten": "kit", "binnen": "tape" }, "inbouwdiepteMm": 60,
            "timberDetail": { "gap": 0.8, "stops": 16, "slope": 10, "channel": "large", "sill": "composite", "base": 25, "aboveWater": 5, "ventilation": "holes", "protectedHead": true, "measuredGaps": { "0": 3.5 } } });
        for side in 0..4 {
            f.set_edge_config(side, &edge.to_string()).unwrap();
        }
        f.set_aansluiting(&json!({ "threshold": "holonite", "manchet": true, "wall": { "build": "renovatie", "innerLeaf": "beton", "cavityMm": 140 }, "supply": { "lood": "los" }, "airClass": "Klasse 4" }).to_string()).unwrap();
        k.set_trim_parts(&json!([
            { "kind": "cap", "name": "Kap", "material": "eiken", "widthMm": 2400, "heightMm": 200, "thicknessMm": 40, "x": 0, "y": -200, "outline": [[0, 1], [0.5, 0], [1, 1]] },
            { "kind": "console", "material": "eiken", "widthMm": 80, "heightMm": 160, "thicknessMm": 60, "x": 100, "y": 1500, "quantity": 2 } ]).to_string()).unwrap();
        k.set_carvings(&json!([{ "on": "trim", "index": 0, "technique": "relief", "depthMm": 6, "name": "Rank", "paths": [[[0, 0], [1, 1]]], "aspect": 2, "repeat": 3 }]).to_string()).unwrap();
        k.ornaments = from(json!([{ "kind": "iris", "x": 600, "y": 700, "size": 300, "rotation": 15 }]));
        k.studio = json!({ "cells": { "0": { "hinge": "left" } } });
        k.cells[0].change_panel_opening(PanelType::TurnTilt, Some(OpeningDirection::Inward), &k.frame);
        let c = &mut k.cells[0];
        (c.sash_profile, c.sash_top_profile, c.sash_bottom_profile) = (Some(named("raam")), Some(named("bovenregel")), Some(named("onderregel")));
        (c.sash_width, c.sash_depth, c.sash_profile_snapshot) = (Some(78.), Some(67.), Some(snapshot.clone()));
        k.cells[1].change_panel_opening(PanelType::Panel, None, &k.frame);
        k.cells[1].panel_filling = Some(from(json!({ "fillingType": "sandwich", "material": "eiken", "thicknessMm": 62, "uValue": 0.42, "edgeBanding": "pvc", "color": "RAL6009", "setbackMm": 12,
            "ventilation": { "mounting": "glass", "capacityDm3s": 14 }, "composition": { "relief": "raised", "horizontalDivisions": 2, "ornament": "rosette", "strokes": [[[0.1, 0.2], [0.3, 0.4]]] } })));
        p.add_kozijn(k);

        let mut k = Kozijn::new("Kunststof", "K2", 1000., 1200.);
        let f = &mut k.frame;
        (f.material, f.profile, f.profile_snapshot) = (Material::Pvc, named("systeem"), Some(snapshot));
        f.set_perimeter_stop(&json!({ "profileName": "Aanslag", "projectionMm": 20, "thicknessMm": 15 }).to_string()).unwrap();
        let mut own_set = crate::template::builtin_sjablonen().remove(1);
        (own_set.id, own_set.name) = ("eigen-set".into(), "Eigen set".into());
        f.profile_set = Some(own_set);
        p.add_kozijn(k);

        let mut k = Kozijn::new("Punt", "K3", 1200., 1800.);
        k.frame.shape.shape_type = ShapeType::Polygon;
        k.frame.shape.polygon_points = Some(vec![[0., 1800.], [0., 600.], [600., 0.], [1200., 600.], [1200., 1800.]]);
        k.frame.shape.free_corners = vec![from(json!({ "corner": 1, "kind": "finger_scarf" }))];
        p.add_kozijn(k);
        p
    }

    /// Saved and opened again, the way the screen does it.
    pub(crate) fn reopened(p: &Project, into: &mut Project) {
        let path = std::env::temp_dir().join(format!("ofs-ifcx-{}.ifcx", uuid::Uuid::new_v4()));
        crate::export::ifcx::generate_ifcx(p, path.to_str().unwrap()).unwrap();
        let found = crate::import::ifcx::read_files(&[path.to_str().unwrap().into()]);
        std::fs::remove_file(&path).unwrap();
        let found = found.unwrap();
        assert!(found.notes.is_empty(), "{:?}", found.notes);
        let measures: HashMap<_, _> = found.fits.iter().map(|(guid, fit)| {
            assert_eq!(fit.note, "");
            let depth = fit.depth.unwrap();
            let sent = json!(ifc_marks::Measure {
                width: fit.width, height: fit.height, depth, offset: [0., depth, 0.],
                shape: fit.shape.clone(), grid: fit.grid.clone(), face: fit.face, colors: fit.colors.clone(), profiles: fit.profiles.clone(), frame: fit.frame.clone(),
                panels: fit.cells.iter().map(|c| format!("{}:{}:{}", c.panel_type, c.hinge_side, c.opening_direction)).collect(),
                details: fit.cells.iter().map(|c| Some(c.detail.clone())).collect(),
                signature: guid.clone(),
                ..Default::default()
            });
            (guid.clone(), from(sent))
        }).collect();
        let chosen: Vec<_> = p.kozijnen.iter().map(|k| (crate::ifc_guid::uuid_to_ifc_guid(&k.id), 0)).collect();
        crate::import::ifcx::add_frames(into, &found, &chosen, &measures, "x").unwrap();
    }

    #[test]
    fn filling_ornaments_joints_and_connection_come_back() {
        let was = full();
        let mut back = Project::new("Terug", "2");
        reopened(&was, &mut back);
        assert_eq!(back.kozijnen.len(), was.kozijnen.len());
        for (a, b) in was.kozijnen.iter().zip(&back.kozijnen) {
            let mut frames = [json!(a.frame), json!(b.frame)];
            for f in &mut frames {
                // a contour starts anywhere
                if let Some(points) = f["shape"]["polygonPoints"].as_array_mut() {
                    points.sort_by_key(Value::to_string);
                }
            }
            for (key, v) in frames[0].as_object().unwrap() {
                assert_eq!(v, &frames[1][key], "{} {key}", a.mark);
            }
            assert_eq!(json!([a.cells, a.trim_parts, a.carvings, a.ornaments]), json!([b.cells, b.trim_parts, b.carvings, b.ornaments]), "{}", a.mark);
            assert_eq!(b.studio["ifcReview"], "", "{}", a.mark);
        }
        // the timber between the cells; the first of a row has none before it
        assert_eq!(json!(was.kozijnen[0].grid), json!(back.kozijnen[0].grid));
        // the profiles of its own that it uses, with all a supplier wrote about them
        assert_eq!(json!(back.custom_profiles), json!(was.custom_profiles[..2]));
    }
}
