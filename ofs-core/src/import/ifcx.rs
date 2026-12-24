//! Openings, windows and doors out of IFCX files (the JSON form of IFC5, alpha).
//!
//! Three ways of writing them are read: as a tree (the opening under its wall,
//! as buildingSMART and Open BIM Suite do), by `openaec::opening` with its host
//! and fills (IFCX Explorer), and as a distance along the wall with a type
//! (Open BIM Studio). Files are layers: several together form one model.
//! Lengths in the files are metres, Z up; what comes out is in mm.
//!
//! A frame is drawn from the outside with X to the right, so with X along the
//! wall and Z up the outside lies at -Y.
use std::collections::{BTreeMap, HashMap, HashSet};

use serde::Serialize;
use serde_json::{Map, Value};
use uuid::Uuid;

use super::ifc_import::IfcCandidate;
use crate::export::ifcx::colours;
use crate::frame_detail::{self, FrameDetail};
use crate::ifc_marks::{CellDetail, FrameColours, FrameProfiles, Measure};
use crate::export::ifcx::from_mm;
use crate::profile::ProfileDefinition;
use crate::roeden::Roeden;
use crate::kozijn::{FrameShape, Glazing, Grid, GridDivision, Placement, ShapeType};

type P3 = [f64; 3];
type M4 = [[f64; 4]; 4];
const UNIT: M4 = [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.], [0., 0., 0., 1.]];
const MAX_BYTES: u64 = 300 << 20;
/// What the viewer gets at most: numbers in points.
const MAX_SCENE: usize = 3_000_000;
const STUDIO: &str = "openaec::open-bim-studio::";

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IfcxImport {
    /// The release of the shared OpenAEC schema the files refer to.
    pub schema_version: Option<String>,
    /// The placement is the lower left corner seen from the outside, on the
    /// outside face.
    pub candidates: Vec<IfcCandidate>,
    pub fits: BTreeMap<String, Fit>,
    pub parts: Vec<ScenePart>,
    pub notes: Vec<String>,
    /// Of our own files.
    pub curtain_walls: Vec<super::ifcx_facade::FoundWall>,
    #[serde(skip)]
    pub combinations: Vec<super::ifcx_facade::FoundCombination>,
    /// The sections of the user's own that the frames refer to.
    #[serde(skip)]
    pub library: Vec<ProfileDefinition>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Fit {
    pub width: f64,
    pub height: f64,
    /// Of the wall for an opening, of the element itself for a window or door.
    pub depth: Option<f64>,
    /// A hole without a frame in it: the new frame is made to fit.
    pub opening: bool,
    pub note: String,
    /// What the element consists of, to find its cells.
    pub parts: Vec<Component>,
    /// The cells the file itself names, in their order; empty when it names none.
    pub cells: Vec<Cell>,
    /// The way a leaf swings, "inward" or "outward", where its placement tells it.
    pub swing: Option<&'static str>,
    /// None for a rectangle, or when `shape_known` says it is something else.
    pub shape: Option<FrameShape>,
    pub shape_known: bool,
    /// The grid, where the file gives it.
    pub grid: Option<Grid>,
    pub profiles: Option<FrameProfiles>,
    /// The ornaments, joints and wall connection, where the file gives them.
    pub frame: Option<FrameDetail>,
    /// The width of the frame timber, where the file gives it.
    pub face: Option<f64>,
    /// The colours of the frame, where the file gives them.
    pub colors: Option<crate::ifc_marks::FrameColours>,
}

/// A loose body in a window or door. The box is in mm from the lower left corner
/// on the outside: along the wall, inwards and up.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Component {
    #[serde(rename = "box")]
    pub bounds: [f64; 6],
    pub class: String,
    pub name: String,
    pub glass: bool,
    /// Which of the cells of the element it belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cell: Option<usize>,
}

/// `openaec::frame::cell`
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cell {
    pub panel_type: String,
    pub opening_direction: String,
    pub hinge_side: String,
    pub is_double: bool,
    pub detail: crate::ifc_marks::CellDetail,
}

/// Triangles for the viewer: metres, Y up.
#[derive(Debug, Serialize)]
pub struct ScenePart {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guid: Option<String>,
    pub glass: bool,
    pub xyz: Vec<f32>,
    pub idx: Vec<u32>,
}

pub fn read_files(paths: &[String]) -> Result<IfcxImport, String> {
    let mut texts = vec![];
    let mut total = 0;
    for path in paths {
        total += std::fs::metadata(path).map_err(|e| format!("Bestand niet leesbaar: {e}"))?.len();
        if total > MAX_BYTES {
            return Err("De IFCX-bestanden zijn samen groter dan 300 MB".into());
        }
        texts.push(std::fs::read_to_string(path).map_err(|e| format!("Bestand niet leesbaar: {e}"))?);
    }
    read(&texts.iter().map(String::as_str).collect::<Vec<_>>())
}

/// Adds the chosen frames to the project, with the sections they are made of.
pub fn add_frames(p: &mut crate::kozijn::Project, found: &IfcxImport, selection: &[(String, i8)], measures: &HashMap<String, Measure>, path: &str) -> Result<Uuid, String> {
    let before = p.kozijnen.len();
    let first = crate::ifc_marks::import(p, &found.candidates, selection, measures, path)?;
    let added = before..p.kozijnen.len();
    crate::ifc_marks::adopt_profiles(p, added, &found.library);
    Ok(first)
}

#[derive(Default)]
struct Node {
    attributes: Map<String, Value>,
    children: Vec<(String, String)>,
    inherits: Vec<(String, String)>,
}

#[derive(Default)]
pub(super) struct Model {
    nodes: HashMap<String, Node>,
    /// In the order of the files, so that the outcome is always the same.
    order: Vec<String>,
}

/// One place of a node in the tree; a type gives its parts to every instance.
pub(super) struct Element {
    pub(super) path: String,
    name: String,
    class: String,
    pub(super) level: String,
    host: Option<usize>,
    pub(super) matrix: M4,
    points: Vec<P3>,
    idx: Vec<u32>,
    bodies: Vec<Body>,
    cells: Vec<Cell>,
    /// What is in the file but could not be read.
    lost: std::collections::BTreeSet<&'static str>,
}

/// One mesh of an element: where its triangles start, and what it is.
struct Body {
    from: usize,
    class: String,
    name: String,
    glass: bool,
    cell: Option<usize>,
}

/// Where the walk is: what lies above the node.
#[derive(Clone, Default)]
struct Above {
    owner: Option<usize>,
    level: String,
    class: String,
    cell: Option<usize>,
}

impl Model {
    pub(super) fn attr<'a>(&'a self, path: &str, key: &str) -> Option<&'a Value> {
        self.attr_at(path, key, 0)
    }
    fn attr_at<'a>(&'a self, path: &str, key: &str, depth: usize) -> Option<&'a Value> {
        let node = self.nodes.get(path).filter(|_| depth < 32)?;
        match node.attributes.get(key) {
            Some(Value::Null) => None,
            Some(v) => Some(v),
            None => node.inherits.iter().rev().find_map(|(_, t)| self.attr_at(t, key, depth + 1)),
        }
    }
    pub(super) fn children(&self, path: &str) -> Vec<(String, String)> {
        let mut all = vec![];
        self.children_at(path, 0, &mut all);
        all
    }
    fn children_at(&self, path: &str, depth: usize, all: &mut Vec<(String, String)>) {
        let Some(node) = self.nodes.get(path).filter(|_| depth < 32) else { return };
        for (_, t) in &node.inherits {
            self.children_at(t, depth + 1, all);
        }
        for (name, child) in &node.children {
            all.retain(|(n, _)| n != name);
            all.push((name.clone(), child.clone()));
        }
    }
    fn text(&self, path: &str, key: &str) -> String {
        self.attr(path, key).and_then(Value::as_str).unwrap_or_default().trim().to_string()
    }
    fn class(&self, path: &str) -> String {
        self.attr(path, "bsi::ifc::class").and_then(|c| c["code"].as_str()).unwrap_or_default().to_string()
    }
    pub(super) fn label(&self, path: &str) -> String {
        ["openaec::label", "bsi::ifc::prop::Name"].iter().map(|k| self.text(path, k)).find(|s| !s.is_empty()).unwrap_or_default()
    }

    /// All elements in the tree, each with the geometry of its parts.
    fn walk(&self, path: &str, name: &str, at: &M4, above: &Above, route: &mut Vec<String>, out: &mut Vec<Element>) -> Result<(), String> {
        if route.len() > 200 || route.iter().any(|p| p == path) {
            return Err("IFCX: de boomstructuur verwijst naar zichzelf".into());
        }
        if out.len() > 500_000 {
            return Err("IFCX: het model is te groot".into());
        }
        let owner = above.owner;
        let class = self.class(path);
        // definitions are used by their instances
        if class.ends_with("Type") || class.ends_with("Style") {
            return Ok(());
        }
        let matrix = match self.attr(path, "usd::xformop").and_then(|x| matrix(&x["transform"])) {
            Some(own) => multiply(&own, at),
            None => *at,
        };
        let level = if class == "IfcBuildingStorey" {
            Some(self.label(path)).filter(|l| !l.is_empty()).unwrap_or_else(|| name.to_string())
        } else {
            above.level.clone()
        };
        // the glass and timber of a window are parts of that window
        let inside_frame = owner.is_some_and(|o| is_frame(&out[o].class));
        let owner = if !class.is_empty() && !inside_frame {
            out.push(Element {
                path: path.into(),
                name: name.into(),
                class: class.clone(),
                level: level.clone(),
                // a combination holds frames, it is no wall
                host: owner.and_then(|o| if out[o].class == "IfcElementAssembly" { out[o].host } else { Some(o) }),
                matrix,
                points: vec![],
                idx: vec![],
                bodies: vec![],
                cells: vec![],
                lost: Default::default(),
            });
            Some(out.len() - 1)
        } else {
            owner
        };
        let mut cell = above.cell;
        if let (Some(owner), Some(c)) = (owner.filter(|_| inside_frame), self.attr(path, "openaec::frame::cell")) {
            let text = |key: &str| c[key].as_str().unwrap_or_default().to_string();
            let detail = self.detail(path, c, &mut out[owner].lost);
            let found = Cell {
                panel_type: text("panelType"),
                opening_direction: text("openingDirection"),
                hinge_side: text("hingeSide"),
                is_double: c["isDouble"] == true,
                detail,
            };
            cell = Some(out[owner].cells.len());
            out[owner].cells.push(found);
        }
        if let (Some(owner), Some(cell), Some(glass)) = (owner, cell, self.attr(path, "openaec::frame::glazing")) {
            let e = &mut out[owner];
            let sound = |g: &Glazing| g.thickness_mm > 0. && g.thickness_mm <= 200. && (0. ..=10.).contains(&g.ug_value) && g.panes.len() <= 20;
            e.cells[cell].detail.glazing = kept(glass, "Glas", &mut e.lost).filter(sound);
        }
        // of a part within the frame, or of the one it is a shape of
        let part = if inside_frame && !class.is_empty() { class.clone() } else { above.class.clone() };
        if let (Some(owner), Some(mesh)) = (owner, self.attr(path, "usd::usdgeom::mesh")) {
            let hidden = self.attr(path, "usd::usdgeom::visibility").is_some_and(|v| v["visibility"] == "invisible");
            // an opening is a hole: writers hide its volume
            if !hidden || out[owner].class == "IfcOpeningElement" {
                let from = out[owner].idx.len();
                add_mesh(mesh, &matrix, &mut out[owner]);
                let label = Some(self.label(path)).filter(|l| !l.is_empty()).unwrap_or_else(|| name.to_string());
                let glass = self.is_glass(path) || self.children(path).iter().any(|(_, c)| self.is_glass(c));
                out[owner].bodies.push(Body { from, class: part.clone(), name: label, glass, cell });
            }
        }
        route.push(path.into());
        let below = Above { owner, level, class: part, cell };
        for (name, child) in self.children(path) {
            self.walk(&child, &name, &matrix, &below, route, out)?;
        }
        route.pop();
        Ok(())
    }

    /// What a cell holds besides its kind and its glass.
    fn detail(&self, path: &str, c: &Value, lost: &mut std::collections::BTreeSet<&'static str>) -> CellDetail {
        let mut bead = c["bead"].clone();
        let bead_side = bead["position"].as_str().filter(|s| matches!(*s, "binnen" | "buiten")).map(str::to_string);
        // a free layout only knows the side
        if bead.get("material").is_none() {
            bead = Value::Null;
        }
        let bars: Option<Roeden> = kept(&c["bars"], "Roeden", lost).filter(|b: &Roeden| b.check().is_ok() || { lost.insert("Roeden"); false });
        let h = self.attr(path, "openaec::frame::hardware").unwrap_or(&Value::Null);
        CellDetail {
            glazing: None,
            bead: kept(&bead, "Glaslat", lost),
            bead_side,
            bars,
            hardware_set: h.get("securityClass").and_then(|_| kept(h, "Beslag", lost)),
            hardware: kept(&h["items"], "Beslag", lost).unwrap_or_default(),
            hardware_shown: h["shown"].as_bool(),
            colors: colours(&c["colors"]),
            is_escape: c["isEscape"] == true,
            filling: self.attr(path, frame_detail::FILLING).and_then(|v| kept(v, "Paneelvulling", lost)),
            sash: kept(&self.attr(path, "openaec::frame::sash").map(from_mm).unwrap_or_default(), "Vleugelprofiel", lost),
        }
    }

    fn is_glass(&self, path: &str) -> bool {
        let material = self.attr(path, "bsi::ifc::material").map(|m| if m["code"].is_string() { &m["code"] } else { m })
            .or_else(|| self.attr(path, "openaec::material").map(|m| &m["name"]))
            .and_then(Value::as_str).unwrap_or_default().to_lowercase();
        let opacity = self.attr(path, "bsi::ifc::presentation::opacity")
            .or_else(|| self.attr(path, "openaec::appearance").map(|a| &a["opacity"])).and_then(Value::as_f64);
        material.contains("glas") || (material.is_empty() && opacity.is_some_and(|o| o < 0.8))
    }

    /// The layers of a wall: name and thickness in mm.
    fn layers(&self, wall: &str) -> Vec<(String, f64)> {
        if let Some(list) = self.attr(wall, &format!("{STUDIO}walltype")).and_then(|t| t["layers"].as_array()) {
            return list.iter().filter_map(|l| Some((l[0].as_str()?.to_string(), l[1].as_f64()? * 1000.))).collect();
        }
        let set = self.text(wall, "openaec::materialLayerSet");
        let list = self.attr(&set, "openaec::materialLayers").and_then(|t| t["layers"].as_array());
        list.into_iter().flatten().filter_map(|l| {
            let material = l["material"].as_str()?;
            let name = self.attr(material, "openaec::material").and_then(|m| m["name"].as_str()).map(str::to_string);
            Some((name.unwrap_or_else(|| self.label(material)), l["thicknessM"].as_f64()? * 1000.))
        }).collect()
    }
}

/// Nothing when the file has nothing; what cannot be read is remembered.
fn kept<T: serde::de::DeserializeOwned>(v: &Value, what: &'static str, lost: &mut std::collections::BTreeSet<&'static str>) -> Option<T> {
    if v.is_null() {
        return None;
    }
    T::deserialize(v).map_err(|_| lost.insert(what)).ok()
}

/// As `FrameProfiles` holds them.
fn profile_refs(given: &Value) -> Value {
    let mut v = from_mm(given);
    for side in ["top", "bottom", "left", "right"] {
        v[side] = v["members"][side].take();
    }
    if let Some(name) = given["set"]["material"].as_str() {
        v["set"]["material"] = serde_json::to_value(crate::ifc_marks::material_named(name)).unwrap_or_default();
    }
    v
}

fn is_frame(class: &str) -> bool {
    matches!(class, "IfcWindow" | "IfcDoor" | "IfcWindowStandardCase" | "IfcDoorStandardCase")
}

pub fn read(texts: &[&str]) -> Result<IfcxImport, String> {
    let mut model = Model::default();
    let mut out = IfcxImport::default();
    let mut partial = 0;
    for text in texts {
        let doc: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| format!("Geen leesbaar IFCX-bestand: {e}"))?;
        let header = &doc["header"];
        let kind = header["ifcxVersion"].as_str().or(header["version"].as_str()).unwrap_or_default();
        let Some(data) = doc["data"].as_array().filter(|_| kind.starts_with("ifcx")) else {
            return Err("Dit is geen IFCX-bestand: de IFCX-versie of de gegevens ontbreken".into());
        };
        schema_version(&doc, &mut out);
        for entry in data {
            let path = entry["path"].as_str().ok_or("IFCX: een onderdeel heeft geen pad")?;
            if !model.nodes.contains_key(path) {
                model.order.push(path.into());
            }
            let node = model.nodes.entry(path.into()).or_default();
            for (key, v) in entry["attributes"].as_object().into_iter().flatten() {
                node.attributes.insert(key.clone(), v.clone());
            }
            for (field, list) in [("children", &mut node.children), ("inherits", &mut node.inherits)] {
                for (name, target) in entry[field].as_object().into_iter().flatten() {
                    list.retain(|(n, _)| n != name);
                    if let Some(target) = target.as_str() {
                        list.push((name.clone(), target.into()));
                    }
                }
            }
        }
    }
    for path in &model.order {
        partial += usize::from(path.split_once('/').is_some_and(|(first, _)| model.nodes.contains_key(first)));
    }
    if partial > 0 {
        out.notes.push(format!("{partial} aanpassing(en) op onderdelen binnen een type zijn niet meegelezen."));
    }

    let used: HashSet<&str> = model.nodes.values().flat_map(|n| n.children.iter().chain(&n.inherits)).map(|(_, t)| t.as_str()).collect();
    let mut elements = vec![];
    for path in model.order.iter().filter(|p| !used.contains(p.as_str())) {
        model.walk(path, "", &UNIT, &Above::default(), &mut vec![], &mut elements)?;
    }

    let paths = find(&model, &elements, &mut out);
    super::ifcx_facade::find(&model, &elements, &mut out);
    scene(&elements, &paths, &mut out);
    let shelves = model.order.iter().filter_map(|path| model.nodes[path].attributes.get("openaec::frame::profileLibrary"));
    for given in shelves.filter_map(Value::as_array).flatten() {
        let mut plain = from_mm(given);
        let details = plain.as_object_mut().and_then(|p| p.remove("details"));
        match serde_json::from_value::<ProfileDefinition>(plain) {
            Ok(mut own) => {
                own.details = details.and_then(|d| d.as_object().cloned()).unwrap_or_default();
                out.library.push(own);
            }
            Err(_) => out.notes.push(format!("Profiel {} is niet overgenomen.", given["name"].as_str().unwrap_or("zonder naam"))),
        }
    }
    Ok(out)
}

fn schema_version(doc: &Value, out: &mut IfcxImport) {
    let imported = doc["imports"].as_array().into_iter().flatten().filter_map(|i| i["uri"].as_str()).find_map(|uri| {
        Some(uri.split_once("/ifcx-schema/releases/download/v")?.1.split('/').next()?.to_string())
    });
    let header = doc["header"]["openaecSchema"].as_str().map(str::to_string);
    if let (Some(a), Some(b)) = (&imported, &header) {
        if a != b {
            out.notes.push(format!("Het bestand noemt schemaversie {b}, maar gebruikt {a}."));
        }
    }
    let version = imported.or(header);
    match (&out.schema_version, &version) {
        (Some(a), Some(b)) if a != b => out.notes.push(format!("De bestanden gebruiken verschillende schemaversies: {a} en {b}.")),
        (None, _) => out.schema_version = version,
        _ => {}
    }
}

/// What an element measures along its wall. u along the wall, v towards the inside.
struct Box3 {
    angle: f64,
    lo: P3,
    hi: P3,
}
impl Box3 {
    /// The same place seen from the other side.
    fn turned(self) -> Self {
        let (lo, hi) = (self.lo, self.hi);
        Self { angle: self.angle + std::f64::consts::PI, lo: [-hi[0], -hi[1], lo[2]], hi: [-lo[0], -lo[1], hi[2]] }
    }
    fn of(points: &[P3], angle: f64) -> Option<Self> {
        let (s, c) = angle.sin_cos();
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for [x, y, z] in points {
            for (i, v) in [c * x + s * y, c * y - s * x, *z].into_iter().enumerate() {
                lo[i] = lo[i].min(v);
                hi[i] = hi[i].max(v);
            }
        }
        (!points.is_empty()).then_some(Self { angle, lo, hi })
    }
    fn world(&self, u: f64, v: f64) -> (f64, f64) {
        let (s, c) = self.angle.sin_cos();
        (c * u - s * v, s * u + c * v)
    }
}

/// Gives the path of each candidate.
fn find(model: &Model, elements: &[Element], out: &mut IfcxImport) -> Vec<String> {
    let mut paths = vec![];
    let by_path: HashMap<&str, usize> = elements.iter().enumerate().rev().map(|(i, e)| (e.path.as_str(), i)).collect();
    let mut places = HashMap::<&str, usize>::new();
    for e in elements {
        *places.entry(&e.path).or_default() += 1;
    }
    // An opening with a window or door in it is that window or door.
    let mut filled = HashSet::new();
    let mut hosts = HashMap::new();
    // the opening each window or door stands in
    let mut holes = HashMap::<usize, usize>::new();
    // the way to the outside, in the directions of the model
    let mut outward = HashMap::<usize, [f64; 2]>::new();
    for (i, e) in elements.iter().enumerate() {
        if is_frame(&e.class) {
            if let Some(o) = e.host.filter(|o| elements[*o].class == "IfcOpeningElement") {
                filled.insert(o);
                holes.insert(i, o);
                if let Some(wall) = elements[o].host {
                    hosts.insert(i, wall);
                }
            }
        }
        if let Some(link) = model.attr(&e.path, "openaec::opening") {
            let host = link["host"].as_str().and_then(|h| by_path.get(h)).copied();
            if let Some(host) = host {
                hosts.insert(i, host);
            }
            for fill in link["fills"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                filled.insert(i);
                let Some(&fill) = by_path.get(fill) else { continue };
                holes.insert(fill, i);
                if let Some(host) = host {
                    hosts.insert(fill, host);
                }
            }
            if let Some(out) = host.or(e.host).and_then(|h| outside(&link["exteriorDirection"], &elements[h].matrix)) {
                outward.insert(i, out);
                for fill in link["fills"].as_array().into_iter().flatten().filter_map(|f| by_path.get(f.as_str()?)) {
                    outward.insert(*fill, out);
                }
            }
        }
    }

    let (mut unsized_openings, mut unsized_frames) = (0, 0);
    let mut nth = HashMap::<&str, usize>::new();
    for (i, e) in elements.iter().enumerate() {
        let opening = e.class == "IfcOpeningElement";
        // a door of our own curtain wall is no frame of its own
        if e.host.is_some_and(|h| model.attr(&elements[h].path, super::ifcx_facade::WALL).is_some()) {
            continue;
        }
        if !(opening && !filled.contains(&i)) && !is_frame(&e.class) {
            continue;
        }
        let host = hosts.get(&i).copied().or(e.host).map(|h| &elements[h]).filter(|h| !matches!(h.class.as_str(), "IfcBuildingStorey" | "IfcBuilding" | "IfcSite" | "IfcProject"));
        let studio = along_wall(model, e, host, holes.get(&i).map(|h| &elements[*h]));
        // whether the outside is known; Open BIM Studio always draws from there
        let mut known = studio.is_some();
        // what it says itself is only the clear size
        let bare = e.points.is_empty() && model.attr(&e.path, &format!("{STUDIO}openingtype")).is_some();
        let Some((at, note)) = stated(model, e).or(studio).or_else(|| (!bare).then(|| measured(model, e, host, opening))?) else {
            *(if opening { &mut unsized_openings } else { &mut unsized_frames }) += 1;
            continue;
        };
        let own = model.attr(&e.path, "openaec::frame::frame");
        let (mut at, mut note) = (at, note);
        let mut operation = if own.is_some() { String::new() } else { operation(model, &e.path) };
        // our own frames are drawn from the outside already
        let faces = outward.get(&i).or_else(|| outward.get(&e.host.filter(|_| !opening)?)).filter(|_| own.is_none());
        let mut turned = false;
        if let Some([x, y]) = faces {
            let across = y * at.angle.cos() - x * at.angle.sin();
            known = across.abs() >= 0.7;
            if !known {
                note = [note.as_str(), "De buitenkant in het bestand past niet bij de wand: controleer de draairichting"].into_iter().filter(|n| !n.is_empty()).collect::<Vec<_>>().join(" · ");
            } else if across > 0. {
                at = at.turned();
                turned = true;
            }
        } else if opening && external_wall(model, host) != Some(false) {
            note = [note.as_str(), "Buitenkant niet vastgelegd: controleer de draairichting"].into_iter().filter(|n| !n.is_empty()).collect::<Vec<_>>().join(" · ");
        }
        // IFC swings a leaf to +Y of its own placement, and sees left and right that way;
        // we see them from the outside
        let inward = own_y(model, e).map(|[x, y]| y * at.angle.cos() - x * at.angle.sin()).filter(|v| v.abs() >= 0.7);
        let swing = inward.filter(|_| known && swings(&operation)).map(|v| if v > 0. { "inward" } else { "outward" });
        if inward.map_or(turned, |v| v < 0.) {
            operation = operation.replace("LEFT", "\0").replace("RIGHT", "LEFT").replace('\0', "RIGHT");
        }
        let number = nth.entry(&e.path).or_default();
        *number += 1;
        let mut id = uuid_of(&e.path);
        if places[e.path.as_str()] > 1 {
            id = Uuid::new_v5(&id, format!("plaats:{number}").as_bytes());
        }
        if opening {
            // the frame is a new element, not the hole itself
            id = Uuid::new_v5(&id, b"kozijn");
        }
        let guid = crate::ifc_guid::uuid_to_ifc_guid(&id);
        let mm = |v: f64| (v * 1000.).round();
        let fine = |v: f64| (v * 1e5).round() / 100. + 0.;
        let (x, y) = at.world(at.lo[0], at.lo[1]);
        let parts = if opening { vec![] } else { components(e, &at) };
        let (shape, shape_known) = match own {
            Some(f) => own_shape(f),
            None => seen_shape(e, &at),
        };
        let colors = own.map(|f| FrameColours {
            inside: f["colorInside"].as_str().map(str::to_string),
            outside: f["colorOutside"].as_str().map(str::to_string),
            parts: colours(&f["colors"]),
        });
        let mut lost = e.lost.clone();
        let profiles = own.and_then(|f| {
            let mut p: FrameProfiles = kept(&profile_refs(model.attr(&e.path, "openaec::frame::profiles")?), "Profielen", &mut lost)?;
            let size = |key: &str, max: f64| f[key].as_f64().filter(|v| *v >= 20. && *v <= max);
            (p.width, p.depth) = (size("frameWidthMm", 300.)?, size("frameDepthMm", 500.)?);
            Some(p)
        });
        let frame = own.map(|_| FrameDetail::read(|key| model.attr(&e.path, key), |what| { lost.insert(what); }));
        for what in &lost {
            note += &format!("{}{what} niet overgenomen", if note.is_empty() { "" } else { " · " });
        }
        let grid = own.and_then(|f| own_grid(&f["division"], e.cells.len()));
        // with its profiles a frame gives its size in fractions as well
        let size = |key: &str, seen: f64| own.filter(|_| profiles.is_some()).and_then(|f| f[key].as_f64()).filter(|v| (v - seen).abs() <= 0.6).unwrap_or(seen);
        let (width, height) = (size("outerWidthMm", mm(at.hi[0] - at.lo[0])), size("outerHeightMm", mm(at.hi[2] - at.lo[2])));
        let depth = Some(mm(at.hi[1] - at.lo[1])).filter(|d| *d > 0.);
        let external = |path: &str| model.attr(path, "bsi::ifc::prop::IsExternal").and_then(Value::as_bool);
        let type_name = Some(model.text(&e.path, "bsi::ifc::prop::TypeName")).filter(|t| !t.is_empty())
            .or_else(|| Some(model.attr(&e.path, &format!("{STUDIO}openingtype"))?["name"].as_str()?.to_string()))
            .unwrap_or_else(|| model.label(&model.text(&e.path, "openaec::elementType")));
        paths.push(e.path.clone());
        out.candidates.push(IfcCandidate {
            express_id: out.candidates.len() as u32 + 1,
            children: vec![],
            operation,
            interior: external(&e.path).or_else(|| external(&host?.path)) == Some(false),
            guid: guid.clone(),
            name: Some(model.label(&e.path)).filter(|n| !n.is_empty()).unwrap_or_else(|| e.name.clone()),
            tag: String::new(),
            kind: if opening { "Sparing" } else if e.class.starts_with("IfcDoor") { "Deur" } else { "Raam" }.into(),
            type_name,
            level: e.level.clone(),
            material: own.and_then(|_| model.attr(&e.path, "openaec::material")?["name"].as_str()).unwrap_or_default().into(),
            width: Some(width),
            height: Some(height),
            placement: Some(Placement {
                wall_id: host.map(|h| h.path.clone()),
                x: fine(x),
                y: fine(y),
                z: fine(at.lo[2]),
                orientation: ((at.angle.to_degrees() * 1e4).round() / 1e4).rem_euclid(360.),
            }),
            layers: host.map(|h| model.layers(&h.path)).unwrap_or_default(),
        });
        out.fits.insert(guid, Fit { width, height, depth, opening, note, parts, cells: e.cells.clone(), swing, shape, shape_known, grid, colors, profiles, frame, face: own.and_then(|f| f["frameWidthMm"].as_f64()) });
    }
    if unsized_openings > 0 {
        out.notes.push(format!("{unsized_openings} sparing(en) zonder maat of plaats in het bestand zijn overgeslagen."));
    }
    if unsized_frames > 0 {
        out.notes.push(format!("{unsized_frames} raam of deur zonder maat of plaats in het bestand is overgeslagen."));
    }
    paths
}

/// The shape `openaec::frame::frame` gives, and whether it could be read.
fn own_shape(f: &Value) -> (Option<FrameShape>, bool) {
    let Ok(shape_type) = serde_json::from_value::<ShapeType>(f["shape"].clone()) else { return (None, f["shape"].is_null()) };
    if shape_type == ShapeType::Rectangular {
        return (None, true);
    }
    let given = |key: &str| f["shapeParameters"][key].as_f64();
    let mut shape = FrameShape {
        shape_type,
        arch_height: f["archHeightMm"].as_f64(),
        left_angle: given("leftAngleDeg"),
        right_angle: given("rightAngleDeg"),
        ellipse_rx: given("ellipseRxMm"),
        ellipse_ry: given("ellipseRyMm"),
        apex_offset: given("apexOffsetMm"),
        ..Default::default()
    };
    if shape_type == ShapeType::Polygon {
        let height = f["outerHeightMm"].as_f64().unwrap_or(0.);
        let points: Option<Vec<[f64; 2]>> = f["outlineMm"].as_array()
            .and_then(|a| a.iter().map(|p| Some([p[0].as_f64()?, height - p[1].as_f64()?])).collect());
        match points.filter(|p| (3..=200).contains(&p.len())) {
            Some(points) => shape.polygon_points = Some(points),
            None => return (None, false),
        }
    }
    (Some(shape), true)
}

fn own_grid(v: &Value, cells: usize) -> Option<Grid> {
    let list = |key: &str| -> Option<Vec<GridDivision>> {
        let parts = v[key].as_array().filter(|a| (1..=21).contains(&a.len()))?;
        parts.iter().map(|p| {
            let size = |key: &str| p[key].as_f64().filter(|s| *s > 0. && *s <= 12000.);
            let path = p["path"].as_array().into_iter().flatten().map(|q| Some([q[0].as_f64()?, q[1].as_f64()?])).collect::<Option<Vec<_>>>()?;
            Some(GridDivision { size: size("sizeMm")?, divider_profile: serde_json::from_value(p["dividerProfile"].clone()).ok(), divider_width: size("dividerWidthMm"), divider_depth: size("dividerDepthMm"), path })
        }).collect()
    };
    let on = |key: &str| v[key] == true;
    let grid = Grid {
        columns: list("columns")?,
        rows: list("rows")?,
        rows_from_day: on("rowsFromDay"),
        inner_arch_offset: v["innerArchOffsetMm"].as_f64(),
        inner_arch_legs: on("innerArchLegs"),
        sub_arches: on("subArches"),
        whiplash: v["whiplashMm"].as_f64(),
    };
    (grid.columns.len() * grid.rows.len() == cells).then_some(grid)
}

/// The shape of a hole or frame from its silhouette, and whether that is certain.
/// Elevation in mm from the upper left corner, y down.
fn seen_shape(e: &Element, at: &Box3) -> (Option<FrameShape>, bool) {
    let (w, h) = ((at.hi[0] - at.lo[0]) * 1000., (at.hi[2] - at.lo[2]) * 1000.);
    let (s, c) = at.angle.sin_cos();
    let flat: Vec<[f64; 2]> = e.points.iter()
        .map(|[x, y, z]| [(c * x + s * y - at.lo[0]) * 1000., (at.hi[2] - z) * 1000.]).collect();
    let used: Vec<[f64; 2]> = e.idx.iter().map(|i| flat[*i as usize]).collect();
    let mut ring = hull(used);
    // the volume of a hole may stick out of the wall
    for (axis, end, sign) in [(0, 0., 1.), (0, w, -1.), (1, 0., 1.), (1, h, -1.)] {
        ring = cut(&ring, axis, end, sign);
    }
    let ring = corners(&ring);
    let far = |p: [f64; 2]| ring.iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::MAX, f64::min) > 5.;
    if ring.len() < 3 || ![[0., 0.], [w, 0.], [w, h], [0., h]].into_iter().any(far) {
        return (None, true);
    }
    // A slanted side that no edge of the shape follows is only a gap, as with a
    // side light on a parapet.
    let sides = || ring.iter().zip(ring.iter().cycle().skip(1));
    if sides().any(|(a, b)| (a[0] - b[0]).abs() > 5. && (a[1] - b[1]).abs() > 5. && !followed(*a, *b, &flat, &e.idx)) {
        return (None, false);
    }
    let shape = |shape_type| Some(FrameShape { shape_type, ..Default::default() });
    let round = |x: f64, y: f64| ((x - w / 2.) / (w / 2.)).hypot((y - h / 2.) / (h / 2.));
    if ring.len() >= 12 && ring.iter().all(|p| (round(p[0], p[1]) - 1.).abs() < 0.005) {
        if (w - h).abs() < 2. {
            return (shape(ShapeType::Round), true);
        }
        let mut oval = shape(ShapeType::Elliptical);
        if let Some(o) = &mut oval {
            (o.ellipse_rx, o.ellipse_ry) = (Some(w.round() / 2.), Some(h.round() / 2.));
        }
        return (oval, true);
    }
    // two upright sides on the floor, and one arc over them
    let top_of = |x: f64| {
        let on: Vec<f64> = ring.iter().filter(|p| (p[0] - x).abs() < 1.).map(|p| p[1]).collect();
        (on.iter().any(|y| (y - h).abs() < 1.)).then(|| on.iter().copied().fold(f64::MAX, f64::min))
    };
    if let (Some(left), Some(right)) = (top_of(0.), top_of(w)) {
        let rise = (left + right) / 2.;
        let arc: Vec<_> = ring.iter().filter(|p| p[1] < rise - 1.).collect();
        let radius = (w * w / 4. / rise + rise) / 2.;
        if arc.len() >= 4 && (left - right).abs() < 2. && rise > 5. && rise <= w / 2. + 2.
            && arc.iter().all(|p| ((p[0] - w / 2.).hypot(p[1] - radius) - radius).abs() < 2.) {
            let mut arch = shape(ShapeType::Arched);
            if let Some(a) = &mut arch {
                a.arch_height = Some((rise * 10.).round() / 10.);
            }
            return (arch, true);
        }
    }
    if ring.len() > 12 {
        return (None, false);
    }
    // the whole millimetres of the size
    let fit = |p: &[f64; 2]| [p[0] * w.round() / w, p[1] * h.round() / h].map(|v| (v * 10.).round() / 10. + 0.);
    let mut contour = shape(ShapeType::Polygon);
    if let Some(p) = &mut contour {
        p.polygon_points = Some(ring.iter().map(fit).collect());
    }
    (contour, true)
}

/// Convex hull, one way round.
fn hull(mut p: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    p.dedup();
    if p.len() < 3 {
        return p;
    }
    let mut out: Vec<[f64; 2]> = vec![];
    for back in [false, true] {
        let start = out.len();
        let order: Box<dyn Iterator<Item = &[f64; 2]>> = if back { Box::new(p.iter().rev()) } else { Box::new(p.iter()) };
        for q in order {
            while out.len() >= start + 2 {
                let (a, b) = (out[out.len() - 2], out[out.len() - 1]);
                if (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]) > 0. {
                    break;
                }
                out.pop();
            }
            out.push(*q);
        }
        out.pop();
    }
    out
}

/// What lies on the good side of an upright or level line.
fn cut(ring: &[[f64; 2]], axis: usize, end: f64, sign: f64) -> Vec<[f64; 2]> {
    let depth = |p: &[f64; 2]| (p[axis] - end) * sign;
    let mut out = vec![];
    for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        let (da, db) = (depth(a), depth(b));
        if da >= 0. {
            out.push(*a);
        }
        if (da > 0.) != (db > 0.) && da != db {
            let t = da / (da - db);
            if t > 0. && t < 1. {
                out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
            }
        }
    }
    out
}

/// Without points on top of each other or halfway a straight side.
fn corners(ring: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut p: Vec<[f64; 2]> = vec![];
    for q in ring {
        if p.iter().all(|r| (r[0] - q[0]).hypot(r[1] - q[1]) > 0.5) {
            p.push(*q);
        }
    }
    loop {
        let n = p.len();
        let straight = (0..n).find(|&i| {
            let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
            let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
            (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]).abs() < 0.002
        });
        match straight {
            Some(i) if n > 3 => drop(p.remove(i)),
            _ => return p,
        }
    }
}

/// Whether edges of the mesh run along most of this line.
fn followed(a: [f64; 2], b: [f64; 2], points: &[[f64; 2]], idx: &[u32]) -> bool {
    let len = (b[0] - a[0]).hypot(b[1] - a[1]);
    let unit = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
    let along = |p: [f64; 2]| {
        let d = [p[0] - a[0], p[1] - a[1]];
        ((d[0] * unit[1] - d[1] * unit[0]).abs() < 1.).then_some(d[0] * unit[0] + d[1] * unit[1])
    };
    let mut runs: Vec<[f64; 2]> = idx.chunks_exact(3).flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])])
        .filter_map(|(p, q)| {
            let (p, q) = (along(points[p as usize])?, along(points[q as usize])?);
            Some([p.min(q).max(0.), p.max(q).min(len)])
        }).filter(|r| r[1] > r[0]).collect();
    runs.sort_by(|p, q| p[0].total_cmp(&q[0]));
    let (mut done, mut sum) = (0f64, 0.);
    for [from, to] in runs {
        sum += (to - from.max(done)).max(0.);
        done = done.max(to);
    }
    sum > 0.9 * len
}

/// `exteriorDirection` of `openaec::opening`, which counts in the axes of the wall.
fn outside(v: &Value, wall: &M4) -> Option<[f64; 2]> {
    let [x, y, z] = [v[0].as_f64()?, v[1].as_f64()?, v[2].as_f64()?];
    let out = [0, 1].map(|c| x * wall[0][c] + y * wall[1][c] + z * wall[2][c]);
    let len = out[0].hypot(out[1]);
    (len > 0.5).then(|| out.map(|v| v / len))
}

fn external_wall(model: &Model, wall: Option<&Element>) -> Option<bool> {
    model.attr(&wall?.path, "bsi::ifc::prop::IsExternal")?.as_bool()
}

/// The way a door or window opens, where the file says so.
fn operation(model: &Model, path: &str) -> String {
    let kind = model.text(path, "openaec::elementType");
    let found = [path, &kind].into_iter().find_map(|p: &str| {
        let own = model.text(p, "bsi::ifc::prop::OperationType");
        let given = model.attr(p, "openaec::parameters").and_then(|v| v["OperationType"].as_str()).unwrap_or_default().to_string();
        [own, given].into_iter().find(|t| !t.is_empty())
    });
    found.unwrap_or_default().to_uppercase()
}

/// Whether it says that all leaves swing to one side.
fn swings(operation: &str) -> bool {
    let word = operation.replace('_', "");
    word.contains("HUNG") || word.contains("TILTANDTURN") || (word.contains("SWING") && !word.contains("DOUBLESWING") && !word.contains("OPPOSITE"))
}

/// The Y axis of the placement the element has itself, seen from above.
fn own_y(model: &Model, e: &Element) -> Option<[f64; 2]> {
    if let Some(m) = model.attr(&e.path, "openaec::sourcePlacement") {
        // columns: the axes and the origin
        return Some([m[0][1].as_f64()?, m[1][1].as_f64()?]);
    }
    model.attr(&e.path, "usd::xformop").map(|_| [e.matrix[1][0], e.matrix[1][1]])
}

/// The loose bodies of a window or door. Some files hold the frame, the leaf and
/// the glass as one mesh: what shares no corner is another body.
fn components(e: &Element, at: &Box3) -> Vec<Component> {
    let mut all = vec![];
    for (n, body) in e.bodies.iter().enumerate() {
        let idx = &e.idx[body.from..e.bodies.get(n + 1).map_or(e.idx.len(), |b| b.from)];
        for points in loose(&e.points, idx, !body.class.is_empty() || body.cell.is_some()) {
            let Some(b) = Box3::of(&points, at.angle) else { continue };
            let mm = |v: f64| (v * 1e4).round() / 10. + 0.;
            all.push(Component {
                bounds: std::array::from_fn(|i| if i < 3 { mm(b.lo[i] - at.lo[i]) } else { mm(b.hi[i - 3] - at.lo[i - 3]) }),
                class: body.class.clone(),
                name: body.name.clone(),
                glass: body.glass,
                cell: body.cell,
            });
        }
        if all.len() > 2000 {
            return vec![];
        }
    }
    all
}

fn loose(points: &[P3], idx: &[u32], whole: bool) -> Vec<Vec<P3>> {
    if whole {
        return vec![idx.iter().map(|i| points[*i as usize]).collect()];
    }
    fn root(up: &mut [usize], mut i: usize) -> usize {
        while up[i] != i {
            up[i] = up[up[i]];
            i = up[i];
        }
        i
    }
    let mut corners = HashMap::<[i64; 3], usize>::new();
    let mut up = vec![];
    // to a tenth of a millimetre
    let at: Vec<usize> = idx.iter().map(|i| {
        let key = points[*i as usize].map(|v| (v * 1e4).round() as i64);
        *corners.entry(key).or_insert_with(|| { up.push(up.len()); up.len() - 1 })
    }).collect();
    for t in at.chunks_exact(3) {
        for other in &t[1..] {
            let (a, b) = (root(&mut up, t[0]), root(&mut up, *other));
            up[b] = a;
        }
    }
    let mut groups = BTreeMap::<usize, Vec<P3>>::new();
    for (i, corner) in idx.iter().zip(&at) {
        groups.entry(root(&mut up, *corner)).or_default().push(points[*i as usize]);
    }
    groups.into_values().collect()
}

/// `openaec::frame::frame` gives the size of the frame itself; its ornaments may
/// stick out. The frame starts at the lower left corner of its inside face.
fn stated(model: &Model, e: &Element) -> Option<(Box3, String)> {
    let frame = model.attr(&e.path, "openaec::frame::frame")?;
    let metres = |key: &str| frame[key].as_f64().filter(|v| *v > 0.).map(|v| v / 1000.);
    let (width, height, depth) = (metres("outerWidthMm")?, metres("outerHeightMm")?, metres("frameDepthMm")?);
    let [x, y, z, _] = e.matrix[3];
    let angle = e.matrix[0][1].atan2(e.matrix[0][0]);
    let [u, v, z] = Box3::of(&[[x, y, z]], angle)?.lo;
    Some((Box3 { angle, lo: [u, v - depth, z], hi: [u + width, v, z + height] }, String::new()))
}

/// Open BIM Studio: the hole is the clear size plus the frame on both sides and
/// at the head. Newer files write the opening it fills, a box along the axes of
/// its placement; before that only its middle, `offset` along the centreline of
/// the wall. The outside is on the right of that line, and the sill counts from
/// the storey, wherever the foot of the wall is.
fn along_wall(model: &Model, e: &Element, host: Option<&Element>, hole: Option<&Element>) -> Option<(Box3, String)> {
    let number = |v: &Value| v.as_f64().filter(|n| n.is_finite());
    let kind = model.attr(&e.path, &format!("{STUDIO}openingtype"))?;
    let offset = number(&model.attr(&e.path, &format!("{STUDIO}opening"))?["offset"])?;
    let host = host?;
    let wall = model.attr(&host.path, &format!("{STUDIO}wall")).unwrap_or(&Value::Null);
    let zero = |key: &str| number(&wall[key]).unwrap_or(0.).abs() < 1e-9;
    // a leaning wall has no upright opening
    if !zero("lean") || !zero("rise") {
        return None;
    }
    let size = |key: &str| model.attr(&hole?.path, &format!("bsi::ifc::prop::{key}")).and_then(number).filter(|v| *v > 0.);
    if let (Some(hole), Some(width), Some(height), Some(depth)) = (hole, size("Width"), size("Height"), size("Depth")) {
        let [along, _, up, origin] = hole.matrix;
        let angle = along[1].atan2(along[0]);
        let lo = Box3::of(&[[origin[0], origin[1], origin[2]]], angle)?.lo;
        return (up[2] > 0.9999).then_some((Box3 { angle, lo, hi: [lo[0] + width, lo[1] + depth, lo[2] + height] }, String::new()));
    }
    let point = |key: &str| Some([number(&wall[key][0])?, number(&wall[key][1])?]);
    let ([x0, y0], [x1, y1]) = (point("start")?, point("finish")?);
    if !zero("bulge") || (x1 - x0).hypot(y1 - y0) < 1e-6 {
        return None;
    }
    let storey = model.order.iter().filter_map(|p| model.attr(p, &format!("{STUDIO}level"))).find(|l| l["id"] == wall["level"])?;
    let base = number(&storey["elevation"])? + number(&kind["sill"])?;
    let frame = number(&kind["frame"])?;
    let (width, height) = (number(&kind["width"])? + 2. * frame, number(&kind["height"])? + frame);
    let half = model.layers(&host.path).iter().map(|l| l.1).sum::<f64>() / 2000.;
    let angle = (y1 - y0).atan2(x1 - x0);
    let start = Box3::of(&[[x0, y0, 0.]], angle)?.lo;
    let u = start[0] + offset - width / 2.;
    let at = Box3 { angle, lo: [u, start[1] - half, base], hi: [u + width, start[1] + half, base + height] };
    (width > 0. && height > 0.).then_some((at, String::new()))
}

/// The size out of the shape, or out of the overall size that is given.
fn measured(model: &Model, e: &Element, host: Option<&Element>, opening: bool) -> Option<(Box3, String)> {
    let source = model.attr(&e.path, "openaec::sourcePlacement").and_then(|m| {
        // columns: the axes and the origin
        let n = |r: usize, c: usize| m[r][c].as_f64();
        Some(([n(0, 0)?, n(1, 0)?], [n(0, 3)?, n(1, 3)?, n(2, 3)?]))
    });
    let placed = e.matrix != UNIT || model.attr(&e.path, "usd::xformop").is_some();
    let axis = source.map(|s| s.0).or(placed.then_some([e.matrix[0][0], e.matrix[0][1]])).filter(|a| a[0].hypot(a[1]) > 0.9);
    let own = axis.map(|[x, y]| y.atan2(x));
    let wall = host.and_then(|h| direction(&h.points, &h.idx));
    let mut notes = vec![];
    let angle = match (wall, own) {
        // along the wall, and the way round of the element where it runs along
        (Some(w), Some(o)) if (o - w).cos() < -0.7 => w + std::f64::consts::PI,
        (Some(w), _) => w,
        (None, Some(o)) => o,
        (None, None) => {
            let d = direction(&e.points, &e.idx)?;
            let b = Box3::of(&e.points, d)?;
            notes.push("Wandrichting onbekend: controleer de breedte");
            if b.hi[0] - b.lo[0] < b.hi[1] - b.lo[1] { d + std::f64::consts::FRAC_PI_2 } else { d }
        }
    };
    if let (Some(a), Some(b)) = (wall, direction(&e.points, &e.idx)) {
        if ((a - b) * 2.).sin().abs() > 0.035 {
            notes.push("Loopt niet evenwijdig aan de wand: controleer de maat");
        }
    }
    let mut at = match Box3::of(&e.points, angle) {
        Some(b) => b,
        None => {
            let metres = |key: &str| model.attr(&e.path, &format!("bsi::ifc::prop::{key}")).and_then(Value::as_f64).filter(|v| *v > 0.);
            let given = model.attr(&e.path, "openaec::parameters");
            let of = |key: &str, ifc: &str| given.and_then(|g| g[key].as_f64()).or_else(|| metres(ifc));
            let (w, h) = (of("OverallWidthM", "Width")?, of("OverallHeightM", "Height")?);
            // the place of its wall is not that of a hole
            let own_place = if opening { model.attr(&e.path, "usd::xformop").is_some() } else { placed };
            let origin = source.map(|s| s.1).or(own_place.then_some([e.matrix[3][0], e.matrix[3][1], e.matrix[3][2]]))?;
            let lo = Box3::of(&[origin], angle)?.lo;
            let mut at = Box3 { angle, lo, hi: [lo[0] + w, lo[1], lo[2] + h] };
            if opening {
                // a box along the axes of its own placement; without a depth right through the wall
                let depth = metres("Depth");
                at.hi[1] += depth.unwrap_or(0.);
                let wall = host.and_then(|h| Box3::of(&h.points, angle));
                let within = wall.as_ref().is_none_or(|w| at.hi[1].min(w.hi[1]) - at.lo[1].max(w.lo[1]) > 1e-3);
                if let Some(wall) = wall.filter(|_| depth.is_none() || !within) {
                    (at.lo[1], at.hi[1]) = (wall.lo[1], wall.hi[1]);
                }
                if !own_place || (depth.is_some() && !within) {
                    notes.push("Plaats gerekend vanaf de hoek linksonder: controleer de ligging");
                }
            }
            at
        }
    };
    if opening {
        // The volume that cuts the hole often sticks out of the wall.
        if let Some(wall) = host.and_then(|h| Box3::of(&h.points, angle)) {
            for i in 0..3 {
                at.lo[i] = at.lo[i].max(wall.lo[i]);
                at.hi[i] = at.hi[i].min(wall.hi[i]);
            }
        }
    }
    ((0..3).all(|i| at.hi[i] - at.lo[i] >= if i == 1 { 0. } else { 1e-3 })).then(|| (at, notes.join(" · ")))
}

/// The horizontal direction most of the edges run in, between 0 and 180 degrees.
fn direction(points: &[P3], idx: &[u32]) -> Option<f64> {
    let mut lengths = HashMap::<i64, (f64, f64, f64)>::new();
    for t in idx.chunks_exact(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (a, b) = (points[a as usize], points[b as usize]);
            let (mut dx, mut dy) = (b[0] - a[0], b[1] - a[1]);
            let len = dx.hypot(dy);
            if len < 0.01 || (b[2] - a[2]).abs() > 1e-4 {
                continue;
            }
            if dy < -1e-6 * len || (dy.abs() <= 1e-6 * len && dx < 0.) {
                (dx, dy) = (-dx, -dy);
            }
            // tenths of a degree; 180 is 0
            let key = (dy.atan2(dx).to_degrees() * 10.).round() as i64 % 1800;
            let sum = lengths.entry(key).or_default();
            sum.0 += len;
            // around the seam the directions are opposite
            let sign = if key == 0 && dx < 0. { -1. } else { 1. };
            sum.1 += sign * dx;
            sum.2 += sign * dy;
        }
    }
    let best = lengths.into_iter().max_by(|a, b| a.1 .0.total_cmp(&b.1 .0).then(b.0.cmp(&a.0)))?;
    Some(best.1 .2.atan2(best.1 .1))
}

pub(super) fn uuid_of(path: &str) -> Uuid {
    let last = path.rsplit('/').next().unwrap_or(path);
    Uuid::parse_str(last).unwrap_or_else(|_| Uuid::new_v5(&Uuid::NAMESPACE_URL, format!("ifcx:{path}").as_bytes()))
}

fn matrix(v: &Value) -> Option<M4> {
    let mut m = UNIT;
    for (r, row) in m.iter_mut().enumerate() {
        for (c, n) in row.iter_mut().enumerate() {
            *n = v[r][c].as_f64().filter(|n| n.is_finite())?;
        }
    }
    Some(m)
}
/// Row vectors: first `a`, then `b`.
fn multiply(a: &M4, b: &M4) -> M4 {
    std::array::from_fn(|r| std::array::from_fn(|c| (0..4).map(|k| a[r][k] * b[k][c]).sum()))
}

fn add_mesh(mesh: &Value, m: &M4, to: &mut Element) {
    let Some(list) = mesh["points"].as_array() else { return };
    let number = |v: &Value| v.as_f64().filter(|n| n.is_finite());
    // triplets, or all numbers in a row
    let points: Option<Vec<P3>> = if list.first().is_some_and(Value::is_number) {
        list.chunks_exact(3).map(|p| Some([number(&p[0])?, number(&p[1])?, number(&p[2])?])).collect()
    } else {
        list.iter().map(|p| Some([number(&p[0])?, number(&p[1])?, number(&p[2])?])).collect()
    };
    let indices: Option<Vec<u32>> = mesh["faceVertexIndices"].as_array()
        .and_then(|a| a.iter().map(|i| i.as_u64().and_then(|i| u32::try_from(i).ok())).collect());
    let (Some(points), Some(indices)) = (points, indices) else { return };
    if indices.iter().any(|i| *i as usize >= points.len()) {
        return;
    }
    let base = to.points.len() as u32;
    to.points.extend(points.iter().map(|p| std::array::from_fn(|c| (0..3).map(|r| p[r] * m[r][c]).sum::<f64>() + m[3][c])));
    let counts: Vec<usize> = match mesh["faceVertexCounts"].as_array() {
        Some(counts) => counts.iter().map(|c| c.as_u64().unwrap_or(0) as usize).collect(),
        None => vec![3; indices.len() / 3],
    };
    let mut at = 0usize;
    for n in counts {
        let Some(face) = indices.get(at..at.saturating_add(n)) else { break };
        for i in 2..n {
            to.idx.extend([face[0], face[i - 1], face[i]].map(|i| i + base));
        }
        at += n;
    }
}

/// The model for the viewer: what can be chosen first, then what is around it.
fn scene(elements: &[Element], paths: &[String], out: &mut IfcxImport) {
    // to a tenth of a millimetre
    let up = |p: &P3| [p[0], p[2], -p[1]].map(|v| ((v * 1e4).round() / 1e4) as f32);
    let mut size = 0;
    let own: HashMap<&str, &Element> = elements.iter().filter(|e| is_frame(&e.class) && !e.idx.is_empty()).map(|e| (e.path.as_str(), e)).collect();
    for (c, path) in out.candidates.iter().zip(paths) {
        // A window or door with a shape of its own, its glass apart.
        if let Some(e) = own.get(path.as_str()) {
            for glass in [false, true] {
                let mut xyz = vec![];
                let mut at = HashMap::new();
                let mut idx = vec![];
                for (n, body) in e.bodies.iter().enumerate().filter(|(_, b)| b.glass == glass) {
                    for i in &e.idx[body.from..e.bodies.get(n + 1).map_or(e.idx.len(), |b| b.from)] {
                        idx.push(*at.entry(*i).or_insert_with(|| {
                            xyz.extend(up(&e.points[*i as usize]));
                            xyz.len() as u32 / 3 - 1
                        }));
                    }
                }
                size += xyz.len();
                if !idx.is_empty() {
                    out.parts.push(ScenePart { guid: Some(c.guid.clone()), glass, xyz, idx });
                }
            }
            continue;
        }
        // The block between the faces of the wall, also where the file has no shape.
        let (Some(p), fit) = (&c.placement, &out.fits[&c.guid]) else { continue };
        let (s, co) = p.orientation.to_radians().sin_cos();
        let depth = fit.depth.unwrap_or(114.);
        let xyz: Vec<f32> = (0..8).flat_map(|i| {
            let (u, v, z) = (if i & 1 > 0 { fit.width } else { 0. }, if i & 2 > 0 { depth } else { 0. }, if i & 4 > 0 { fit.height } else { 0. });
            up(&[(p.x + co * u - s * v) / 1000., (p.y + s * u + co * v) / 1000., (p.z + z) / 1000.])
        }).collect();
        let idx = vec![0, 1, 5, 0, 5, 4, 3, 2, 6, 3, 6, 7, 2, 0, 4, 2, 4, 6, 1, 3, 7, 1, 7, 5, 4, 5, 7, 4, 7, 6, 2, 3, 1, 2, 1, 0];
        size += xyz.len();
        out.parts.push(ScenePart { guid: Some(c.guid.clone()), glass: false, xyz, idx });
    }
    let near: HashSet<&str> = out.candidates.iter().filter_map(|c| c.placement.as_ref()?.wall_id.as_deref()).collect();
    // the door of a curtain wall is no choice of its own, but part of that wall
    let chosen: HashSet<&str> = paths.iter().map(String::as_str).collect();
    let around = |e: &&Element| !e.points.is_empty() && !e.idx.is_empty() && !(is_frame(&e.class) && chosen.contains(e.path.as_str()))
        && !matches!(e.class.as_str(), "IfcOpeningElement" | "IfcSpace" | "IfcSpatialZone" | "IfcVirtualElement");
    let (hosts, rest): (Vec<_>, Vec<_>) = elements.iter().filter(around).partition(|e| near.contains(e.path.as_str()));
    let mut left_out = 0;
    for e in hosts.into_iter().chain(rest) {
        if size + e.points.len() * 3 > MAX_SCENE {
            left_out += 1;
            continue;
        }
        size += e.points.len() * 3;
        let wall = e.host.map(|h| uuid_of(&elements[h].path)).and_then(|id| out.curtain_walls.iter().find(|w| w.wall.id == id)).map(|w| w.guid.clone());
        let glass = wall.is_some() && e.bodies.iter().any(|b| b.glass);
        out.parts.push(ScenePart { guid: wall, glass, xyz: e.points.iter().flat_map(up).collect(), idx: e.idx.clone() });
    }
    if left_out > 0 {
        out.notes.push(format!("{left_out} onderdeel of onderdelen van de omgeving zijn niet in beeld: het model is te groot."));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A box as IFCX writes it: corner, size.
    fn cuboid(lo: P3, size: P3) -> Value {
        let points: Vec<_> = (0..8).map(|i| [0, 1, 2].map(|a| lo[a] + if i >> a & 1 > 0 { size[a] } else { 0. })).collect();
        json!({ "points": points, "faceVertexIndices": [0,1,5,0,5,4,3,2,6,3,6,7,2,0,4,2,4,6,1,3,7,1,7,5,4,5,7,4,7,6,2,3,1,2,1,0] })
    }
    fn file(data: Value) -> String {
        json!({ "header": { "ifcxVersion": "ifcx_alpha" }, "imports": [
            { "uri": "https://github.com/OpenAEC-Foundation/ifcx-schema/releases/download/v2026.52.0/openaec.ifcx" }
        ], "data": data }).to_string()
    }
    fn class(code: &str) -> Value {
        json!({ "code": code })
    }

    /// A wall of 5 x 0.3 x 3 m turned 30 degrees, with a hole that sticks out
    /// on both sides and below, and one with a door in it.
    fn tree() -> Value {
        let (s, c) = 30f64.to_radians().sin_cos();
        json!([
            { "path": "storey", "children": { "Wand": "wall" }, "attributes": { "bsi::ifc::class": class("IfcBuildingStorey"), "openaec::label": "Begane grond" } },
            { "path": "wall", "children": { "Body": "body", "Gat": "hole", "Deurgat": "doorway" }, "attributes": {
                "bsi::ifc::class": class("IfcWall"),
                "usd::xformop": { "transform": [[c, s, 0, 0], [-s, c, 0, 0], [0, 0, 1, 0], [10, 20, 1, 1]] } } },
            { "path": "body", "attributes": { "usd::usdgeom::mesh": cuboid([0., 0., 0.], [5., 0.3, 3.]) } },
            { "path": "hole", "attributes": { "bsi::ifc::class": class("IfcOpeningElement"),
                "usd::usdgeom::visibility": { "visibility": "invisible" },
                "usd::usdgeom::mesh": cuboid([1., -0.5, -0.2], [1.2, 1.5, 2.6]) } },
            { "path": "doorway", "children": { "Deur": "door" }, "attributes": { "bsi::ifc::class": class("IfcOpeningElement"),
                "usd::usdgeom::mesh": cuboid([3., -0.5, 0.], [1., 1.5, 2.3]) } },
            { "path": "door", "children": { "Blad": "leaf" }, "attributes": { "bsi::ifc::class": class("IfcDoor") } },
            { "path": "leaf", "attributes": { "bsi::ifc::class": class("IfcPlate"), "usd::usdgeom::mesh": cuboid([3.01, 0.1, 0.], [0.98, 0.09, 2.29]) } },
        ])
    }

    #[test]
    fn a_hole_is_measured_within_its_wall() {
        let found = read(&[&file(tree())]).unwrap();
        assert_eq!(found.schema_version.as_deref(), Some("2026.52.0"));
        assert!(found.notes.is_empty(), "{:?}", found.notes);
        let [door, hole] = found.candidates.as_slice() else { panic!("{:?}", found.candidates) };
        assert_eq!((hole.kind.as_str(), hole.width, hole.height, hole.level.as_str()), ("Sparing", Some(1200.), Some(2400.), "Begane grond"));
        let p = hole.placement.as_ref().unwrap();
        // one metre along the wall, on its outside face, at its foot
        assert_eq!((p.x, p.y, p.z, p.orientation), (10866.03, 20500., 1000., 30.));
        assert_eq!(p.wall_id.as_deref(), Some("wall"));
        assert_eq!(found.fits[&hole.guid].depth, Some(300.));
        assert_eq!((door.kind.as_str(), door.width, door.height, found.fits[&door.guid].depth), ("Deur", Some(980.), Some(2290.), Some(90.)));
        // the frame is another element than the hole
        assert_ne!(hole.guid, crate::ifc_guid::uuid_to_ifc_guid(&uuid_of("hole")));
        assert_eq!(door.guid, crate::ifc_guid::uuid_to_ifc_guid(&uuid_of("door")));
    }

    #[test]
    fn a_relation_reaches_across_the_files() {
        let mut wall = json!([{ "path": "/elements/w", "attributes": { "bsi::ifc::class": class("IfcWall"), "bsi::ifc::prop::IsExternal": false,
            "usd::usdgeom::mesh": cuboid([0., 0., 0.], [0.2, 4., 3.]) } },
            { "path": "/elements/d", "attributes": { "bsi::ifc::class": class("IfcDoor"),
              "openaec::sourcePlacement": [[0, 1, 0, 0.2], [-1, 0, 0, 3], [0, 0, 1, 0], [0, 0, 0, 1]],
              "openaec::parameters": { "OverallWidthM": 0.9, "OverallHeightM": 2.1 } } }]);
        let links = json!([
            { "path": "/openings/a", "attributes": { "bsi::ifc::class": class("IfcOpeningElement"), "openaec::opening": { "host": "/elements/w", "fills": ["/elements/d"] } } },
            { "path": "/openings/b", "attributes": { "bsi::ifc::class": class("IfcOpeningElement"), "openaec::opening": { "host": "/elements/w", "fills": [] } } },
        ]);
        let found = read(&[&file(links.clone()), &file(wall.clone())]).unwrap();
        let [door] = found.candidates.as_slice() else { panic!("{:?}", found.candidates) };
        let p = door.placement.as_ref().unwrap();
        // turned the way the door itself is
        assert_eq!((door.width, door.height, p.x, p.y, p.orientation), (Some(900.), Some(2100.), 200., 3000., 270.));
        // it says nothing about inside itself; its wall is an inner wall
        assert!(door.interior && found.notes[0].contains("1 sparing(en) zonder maat"), "{:?}", found.notes);
        // a later file adds to what an earlier one says
        wall[1]["attributes"] = json!({ "bsi::ifc::prop::IsExternal": false });
        assert!(read(&[&file(links), &file(json!([])), &file(wall)]).unwrap().candidates.is_empty());
    }

    #[test]
    fn a_hole_with_only_a_size_and_an_outside() {
        // the wall is turned a quarter and runs from (5, 0) along +Y
        let turned = json!({ "transform": [[0, 1, 0, 0], [-1, 0, 0, 0], [0, 0, 1, 0], [5, 0, 0, 1]] });
        let model = |out: Value, external: Value, across: [f64; 2]| file(json!([
            { "path": "w", "children": { "Gat": "o", "Los": "n", "Deurgat": "p" }, "attributes": { "bsi::ifc::class": class("IfcWall"), "usd::xformop": turned,
                "bsi::ifc::prop::IsExternal": external, "usd::usdgeom::mesh": cuboid([0., 0., 0.], [6., 0.3, 3.]) } },
            { "path": "o", "attributes": { "bsi::ifc::class": class("IfcOpeningElement"), "bsi::ifc::prop::Width": 1.2, "bsi::ifc::prop::Height": 1.5, "bsi::ifc::prop::Depth": across[1],
                "usd::xformop": { "transform": [[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [2, across[0], 0.9, 1]] },
                "openaec::opening": { "host": "w", "fills": [], "exteriorDirection": out } } },
            // a size without a place
            { "path": "n", "attributes": { "bsi::ifc::class": class("IfcOpeningElement"), "bsi::ifc::prop::Width": 1, "bsi::ifc::prop::Height": 1 } },
            { "path": "p", "children": { "Deur": "d" }, "attributes": { "bsi::ifc::class": class("IfcOpeningElement"), "usd::usdgeom::mesh": cuboid([4., -0.1, 0.], [1., 0.5, 2.3]),
                "openaec::opening": { "host": "w", "fills": ["d"], "exteriorDirection": out } } },
            { "path": "d", "attributes": { "bsi::ifc::class": class("IfcDoor"), "bsi::ifc::prop::OperationType": "SINGLE_SWING_LEFT", "usd::usdgeom::mesh": cuboid([4., 0., 0.], [1., 0.1, 2.3]) } },
        ]));
        let at = |out: Value, external: Value, across: [f64; 2]| {
            let found = read(&[&model(out, external, across)]).unwrap();
            assert!(found.notes[0].contains("1 sparing(en) zonder maat of plaats"), "{:?}", found.notes);
            let one = |kind: &str| {
                let c = found.candidates.iter().find(|c| c.kind == kind).unwrap();
                let p = c.placement.as_ref().unwrap();
                (c.width.unwrap(), c.height.unwrap(), p.x, p.y, p.z, p.orientation, found.fits[&c.guid].depth, c.operation.clone(), found.fits[&c.guid].note.clone())
            };
            (one("Sparing"), one("Deur"))
        };
        let get = |out: Value, external: Value| at(out, external, [0., 0.3]);
        let place = "Plaats gerekend vanaf de hoek linksonder: controleer de ligging";
        // outside at -Y of the wall: as it is drawn already
        let (hole, door) = get(json!([0, -1, 0]), json!(true));
        assert_eq!(hole, (1200., 1500., 5000., 2000., 900., 90., Some(300.), String::new(), String::new()));
        assert_eq!((door.2, door.3, door.5, door.7.as_str()), (5000., 4000., 90., "SINGLE_SWING_LEFT"));
        // outside on the other face: seen from there, and left becomes right
        let (hole, door) = get(json!([0, 1, 0]), json!(true));
        assert_eq!(hole, (1200., 1500., 4700., 3200., 900., 270., Some(300.), String::new(), String::new()));
        assert_eq!((door.2, door.3, door.5, door.7.as_str()), (4900., 5000., 270., "SINGLE_SWING_RIGHT"));
        // not told, impossible, and an inner wall that has none
        assert!(get(Value::Null, json!(true)).0 .8.contains("Buitenkant niet vastgelegd"));
        assert!(get(json!([1, 0, 0]), json!(true)).0 .8.contains("past niet bij de wand"));
        assert_eq!(get(Value::Null, json!(false)).0 .8, "");
        // a box from its own origin along Y, that need not go through the wall
        let (hole, _) = at(json!([0, -1, 0]), json!(true), [0.1, 0.12]);
        assert_eq!((hole.2, hole.3, hole.6, hole.8.as_str()), (4900., 2000., Some(120.), ""));
        // beside the wall it cannot be: then right through, and that is said
        let (hole, _) = at(json!([0, -1, 0]), json!(true), [0.3, 0.3]);
        assert_eq!((hole.2, hole.3, hole.6, hole.8.as_str()), (5000., 2000., Some(300.), place));
    }

    /// IFC: a leaf swings to +Y of its own placement, left and right are seen that way.
    #[test]
    fn the_placement_tells_the_way_a_leaf_swings() {
        let get = |class_: &str, operation: &str, inwards: bool, out: Value| {
            // the same place in the wall, drawn from either side
            let own = if inwards { json!([[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [2, 0, 0, 1]]) } else { json!([[-1, 0, 0, 0], [0, -1, 0, 0], [0, 0, 1, 0], [3, 0.1, 0, 1]]) };
            let found = read(&[&file(json!([
                { "path": "w", "children": { "Gat": "o", "Deur": "d" }, "attributes": { "bsi::ifc::class": class("IfcWall"), "usd::usdgeom::mesh": cuboid([0., 0., 0.], [6., 0.3, 3.]) } },
                { "path": "o", "attributes": { "bsi::ifc::class": class("IfcOpeningElement"), "openaec::opening": { "host": "w", "fills": ["d"], "exteriorDirection": out } } },
                { "path": "d", "attributes": { "bsi::ifc::class": class(class_), "bsi::ifc::prop::OperationType": operation,
                    "usd::xformop": { "transform": own }, "usd::usdgeom::mesh": cuboid([0., 0., 0.], [1., 0.1, 2.3]) } },
            ]))]).unwrap();
            let [door] = found.candidates.as_slice() else { panic!("{:?}", found.candidates) };
            let p = door.placement.as_ref().unwrap();
            (door.operation.clone(), found.fits[&door.guid].swing, p.x, p.y, p.orientation)
        };
        let out = json!([0, -1, 0]);
        for (class, left, right) in [("IfcDoor", "SINGLE_SWING_LEFT", "SINGLE_SWING_RIGHT"), ("IfcWindow", "SIDEHUNGLEFTHAND", "SIDEHUNGRIGHTHAND"), ("IfcWindow", "TILTANDTURNLEFTHAND", "TILTANDTURNRIGHTHAND")] {
            for (given, other) in [(left, right), (right, left)] {
                assert_eq!(get(class, given, true, out.clone()), (given.into(), Some("inward"), 2000., 0., 0.));
                // outwards: the hand it names is the other one from the outside
                assert_eq!(get(class, given, false, out.clone()), (other.into(), Some("outward"), 2000., 0., 0.));
                // the outside is not known: as the element itself is drawn
                assert_eq!(get(class, given, false, Value::Null), (given.into(), None, 3000., 100., 180.));
            }
        }
        // the outside on the other face of the wall
        assert_eq!(get("IfcDoor", "SINGLE_SWING_LEFT", true, json!([0, 1, 0])), ("SINGLE_SWING_RIGHT".into(), Some("outward"), 3000., 100., 180.));
        let swing = |operation: &str| get("IfcDoor", operation, false, out.clone()).1;
        assert_eq!(["DOUBLE_DOOR_SINGLE_SWING", "TOPHUNG", "SLIDING_TO_LEFT", "DOUBLE_SWING_LEFT", "DOUBLE_DOOR_SINGLE_SWING_OPPOSITE_LEFT", ""].map(swing), [Some("outward"), Some("outward"), None, None, None, None]);
    }

    /// As Open BIM Studio writes it: the outside on the right of start to finish.
    #[test]
    fn a_distance_along_the_wall_gives_the_place() {
        let studio = |bulge: f64| file(json!([
            { "path": "l", "children": { "Wall_1": "w" }, "attributes": { "bsi::ifc::class": class("IfcBuildingStorey"), "bsi::ifc::prop::Name": "Verdieping",
                "openaec::open-bim-studio::level": { "id": 7, "elevation": 3.0 } } },
            { "path": "wt", "attributes": { "bsi::ifc::class": class("IfcWallType"),
                "openaec::open-bim-studio::walltype": { "layers": [["Metselwerk", 0.1], ["Isolatie", 0.14], ["Kalkzandsteen", 0.1]] } } },
            { "path": "w", "inherits": { "type": "wt" }, "children": { "Opening_9": "o" }, "attributes": { "bsi::ifc::class": class("IfcWall"),
                "openaec::open-bim-studio::wall": { "level": 7, "start": [0, 0], "finish": [0, 6], "bulge": bulge, "baseOffset": 0.1 } } },
            { "path": "ot", "attributes": { "bsi::ifc::class": class("IfcWindowType"),
                "openaec::open-bim-studio::openingtype": { "name": "Raam A", "width": 1.0, "height": 1.2, "sill": 0.8, "frame": 0.05 } } },
            { "path": "o", "inherits": { "type": "ot" }, "attributes": { "bsi::ifc::class": class("IfcWindow"), "openaec::open-bim-studio::opening": { "offset": 2.0 } } },
        ]));
        let found = read(&[&studio(0.)]).unwrap();
        let [window] = found.candidates.as_slice() else { panic!("{:?}", found.candidates) };
        let p = window.placement.as_ref().unwrap();
        // the wall runs along +Y, so its outside is at +X
        assert_eq!((p.x, p.y, p.z, p.orientation), (170., 1450., 3800., 90.));
        assert_eq!((window.width, window.height, window.type_name.as_str(), window.level.as_str()), (Some(1100.), Some(1250.), "Raam A", "Verdieping"));
        assert_eq!(window.layers.iter().map(|l| l.1).collect::<Vec<_>>(), [100., 140., 100.]);
        // a bent wall is left out, and that is said
        let bent = read(&[&studio(0.4)]).unwrap();
        assert!(bent.candidates.is_empty() && bent.notes[0].contains("overgeslagen"));
    }

    /// Part of a file Open BIM Studio really wrote (its pull request 183): a bent wall with a window
    /// and a door, a wall the other way round with a window, and an inner wall with a door.
    #[test]
    fn a_file_of_open_bim_studio_gives_every_opening_its_place() {
        let doc: Value = serde_json::from_str(include_str!("testdata/open-bim-studio.ifcx")).unwrap();
        type Place = (f64, f64, f64, f64, f64, f64, Option<f64>);
        type Leaf = (String, Option<&'static str>);
        let get = |doc: &Value| -> Vec<(Place, Leaf)> {
            let found = read(&[&doc.to_string()]).unwrap();
            assert!(found.notes.is_empty(), "{:?}", found.notes);
            found.candidates.iter().map(|c| {
                let (p, fit) = (c.placement.as_ref().unwrap(), &found.fits[&c.guid]);
                ((p.x, p.y, p.z, p.orientation, fit.width, fit.height, fit.depth), (c.operation.clone(), fit.swing))
            }).collect()
        };
        // the hole in the wall, not the clear size, from the outside
        let window = |x, y, angle| (x, y, 900., angle, 1300., 1550., Some(360.));
        let door = |x, y, angle| (x, y, 0., angle, 1000., 2150., Some(360.));
        let places = [window(-234.57, -2136., 351.3437), door(3435.39, -2431.75, 3.1111), window(6150., 5680., 180.), door(3180., 0., 90.)];
        let found = get(&doc);
        assert_eq!(found.iter().map(|f| f.0).collect::<Vec<_>>(), places);
        assert_eq!(found[0].1, (String::new(), None));

        // each hand and swing, as Studio writes them: a door that opens outwards has its axes turned
        for (given, outwards, seen) in [("RIGHT", false, "RIGHT"), ("LEFT", false, "LEFT"), ("RIGHT", true, "LEFT"), ("LEFT", true, "RIGHT")] {
            let mut doc = doc.clone();
            for a in doc["data"].as_array_mut().unwrap().iter_mut().map(|n| &mut n["attributes"]) {
                // the foot of a wall does not move what stands in it
                if a.get("openaec::open-bim-studio::wall").is_some() {
                    a["openaec::open-bim-studio::wall"]["baseOffset"] = json!(0.25);
                }
                if a["bsi::ifc::class"]["code"] != "IfcDoor" {
                    continue;
                }
                a["bsi::ifc::prop::OperationType"] = json!(format!("SINGLE_SWING_{given}"));
                if outwards {
                    let m = &mut a["usd::xformop"]["transform"];
                    for i in 0..3 {
                        let [along, through, at] = [0, 1, 3].map(|r| m[r][i].as_f64().unwrap());
                        (m[0][i], m[1][i], m[3][i]) = (json!(-along), json!(-through), json!(at + along));
                    }
                }
            }
            let found = get(&doc);
            assert_eq!(found.iter().map(|f| f.0).collect::<Vec<_>>(), places);
            for i in [1, 3] {
                assert_eq!(found[i].1, (format!("SINGLE_SWING_{seen}"), Some(if outwards { "outward" } else { "inward" })));
            }
        }

        // a leaning wall is left out, and that is said
        let mut leaning = doc.clone();
        leaning["data"].as_array_mut().unwrap().iter_mut().filter_map(|n| n["attributes"].get_mut("openaec::open-bim-studio::wall")).for_each(|w| w["lean"] = json!(0.3));
        let found = read(&[&leaning.to_string()]).unwrap();
        assert!(found.candidates.is_empty() && found.notes[0].contains("overgeslagen"), "{:?}", found.notes);
    }

    #[test]
    fn a_chosen_hole_becomes_a_frame_in_the_wall() {
        let found = read(&[&file(tree())]).unwrap();
        let hole = found.candidates.iter().find(|c| c.kind == "Sparing").unwrap();
        let measure = crate::ifc_marks::Measure { width: 1180., height: 2380., depth: 114., offset: [10., 114., 10.], signature: "ifcx".into(), ..Default::default() };
        let mut project = crate::kozijn::Project::new("Test", "1");
        let id = crate::ifc_marks::import(&mut project, &found.candidates, &[(hole.guid.clone(), 0)], &HashMap::from([(hole.guid.clone(), measure)]), "bron.ifcx").unwrap();
        let k = &project.kozijnen[0];
        assert_eq!((k.id, k.frame.outer_width, k.frame.outer_height, k.placement.z), (id, 1180., 2380., 1010.));
        assert_eq!(k.placement.wall_id.as_deref(), Some("wall"));
        // from the outside face 10 along the wall and the depth inwards
        let (s, c) = 30f64.to_radians().sin_cos();
        assert!((k.placement.x - (10866.03 + 10. * c - 114. * s)).abs() < 0.01 && (k.placement.y - (20500. + 10. * s + 114. * c)).abs() < 0.01);
        // the same hole a second time is refused
        assert!(crate::ifc_marks::import(&mut project, &found.candidates, &[(hole.guid.clone(), 0)], &HashMap::new(), "bron.ifcx").is_err());
    }

    #[test]
    fn a_leaf_in_the_same_mesh_is_a_part_of_its_own() {
        let mut both = cuboid([0., 0., 0.], [1., 0.114, 2.4]);
        let leaf = cuboid([0.05, 0.06, 0.], [0.9, 0.04, 2.35]);
        both["points"].as_array_mut().unwrap().extend(leaf["points"].as_array().unwrap().clone());
        let idx: Vec<_> = leaf["faceVertexIndices"].as_array().unwrap().iter().map(|i| json!(i.as_u64().unwrap() + 8)).collect();
        both["faceVertexIndices"].as_array_mut().unwrap().extend(idx);
        let found = read(&[&file(json!([
            { "path": "d", "children": { "Glas": "g" }, "attributes": { "bsi::ifc::class": class("IfcDoor"), "usd::usdgeom::mesh": both,
                "usd::xformop": { "transform": [[0, 1, 0, 0], [-1, 0, 0, 0], [0, 0, 1, 0], [5, 6, 0, 1]] }, "bsi::ifc::prop::OperationType": "single_swing_left" } },
            { "path": "g", "children": { "Materiaal": "m" }, "attributes": { "usd::usdgeom::mesh": cuboid([0.2, 0.07, 1.], [0.6, 0.02, 1.]) } },
            { "path": "m", "attributes": { "bsi::ifc::material": { "code": "GLASS" } } },
        ]))]).unwrap();
        let door = &found.candidates[0];
        assert_eq!(door.operation, "SINGLE_SWING_LEFT");
        let parts = &found.fits[&door.guid].parts;
        assert_eq!(parts.iter().map(|p| (p.bounds, p.glass)).collect::<Vec<_>>(), [
            ([0., 0., 0., 1000., 114., 2400.], false),
            ([50., 60., 0., 950., 100., 2350.], false),
            ([200., 70., 1000., 800., 90., 2000.], true),
        ]);
        assert_eq!(found.parts.iter().map(|p| p.glass).collect::<Vec<_>>(), [false, true]);
    }

    /// A ring with an outline and a day in it, 0.1 deep: points from below, y up.
    fn plate(outline: &[[f64; 2]]) -> Value {
        let n = outline.len();
        let points: Vec<_> = [0., 0.1].iter().flat_map(|y| outline.iter().map(move |p| [p[0], *y, p[1]])).collect();
        let mut idx = vec![];
        for i in 0..n {
            let j = (i + 1) % n;
            idx.extend([i, j, j + n, i, j + n, i + n]);
        }
        json!({ "points": points, "faceVertexIndices": idx })
    }
    fn shape_of(outline: &[[f64; 2]]) -> (Option<FrameShape>, bool) {
        let found = read(&[&file(json!([{ "path": "w", "attributes": { "bsi::ifc::class": class("IfcWindow"),
            "usd::xformop": { "transform": UNIT }, "usd::usdgeom::mesh": plate(outline) } }]))]).unwrap();
        let fit = found.fits.values().next().unwrap();
        (fit.shape.clone(), fit.shape_known)
    }

    #[test]
    fn a_shape_is_read_from_its_silhouette() {
        // 1.2 wide, the arch springs at 1.4 and rises 0.3
        let arc = |half: f64, rise: f64, foot: f64, n: usize| -> Vec<[f64; 2]> {
            let r = (half * half / rise + rise) / 2.;
            let end = (half / r).asin();
            let mut p = vec![[0., 0.], [2. * half, 0.]];
            p.extend((0..=n).map(|i| {
                let a = end - 2. * end * i as f64 / n as f64;
                [half + r * a.sin(), foot + rise - r + r * a.cos()]
            }));
            p
        };
        for n in [8, 24, 200] {
            let (shape, _) = shape_of(&arc(0.6, 0.3, 1.4, n));
            let shape = shape.unwrap_or_else(|| panic!("{n}"));
            assert_eq!((shape.shape_type, shape.arch_height), (ShapeType::Arched, Some(300.)), "{n}");
        }
        assert_eq!(shape_of(&arc(0.6, 0.6, 1.4, 48)).0.unwrap().arch_height, Some(600.));
        let ring = |rx: f64, ry: f64| -> Vec<[f64; 2]> {
            (0..64).map(|i| (i as f64 / 32. * std::f64::consts::PI).sin_cos()).map(|(s, c)| [rx + rx * c, ry + ry * s]).collect()
        };
        assert_eq!(shape_of(&ring(0.5, 0.5)).0.unwrap().shape_type, ShapeType::Round);
        let oval = shape_of(&ring(0.7, 0.5)).0.unwrap();
        assert_eq!((oval.shape_type, oval.ellipse_rx, oval.ellipse_ry), (ShapeType::Elliptical, Some(700.), Some(500.)));
        let gable = shape_of(&[[0., 0.], [1.2, 0.], [1.2, 1.2], [0.6, 1.8], [0., 1.2]]).0.unwrap();
        let mut points = gable.polygon_points.unwrap();
        points.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(points, [[0., 600.], [0., 1800.], [600., 0.], [1200., 600.], [1200., 1800.]]);
        // straight, and one with a step in it: no slanted side
        assert!(shape_of(&[[0., 0.], [1., 0.], [1., 1.], [0., 1.]]) .0.is_none());
        let (step, known) = shape_of(&[[0., 0.], [1., 0.], [1., 1.], [2., 1.], [2., 2.], [0., 2.]]);
        assert!(step.is_none() && !known);
        // a pointed arch is none of ours
        let pointed: Vec<_> = [[0., 0.], [1., 0.]].into_iter().chain((0..=20).map(|i| { let a = i as f64 / 20. * 60f64.to_radians(); [a.cos(), 1. + a.sin()] }))
            .chain((0..20).rev().map(|i| { let a = i as f64 / 20. * 60f64.to_radians(); [1. - a.cos(), 1. + a.sin()] })).collect();
        assert!(!shape_of(&pointed).1);
    }

    #[test]
    fn our_own_shapes_come_back() {
        let mut p = crate::kozijn::Project::new("Test", "1");
        for (i, shape_type) in [ShapeType::Arched, ShapeType::Round, ShapeType::Elliptical, ShapeType::Trapezoid, ShapeType::ArchedTrapezoid, ShapeType::Triangle, ShapeType::Polygon].into_iter().enumerate() {
            let mut k = crate::kozijn::Kozijn::new("Vorm", &format!("V{i}"), 1400., 1400.);
            k.frame.shape = FrameShape { shape_type, ..Default::default() };
            let s = &mut k.frame.shape;
            match shape_type {
                ShapeType::Arched => s.arch_height = Some(260.),
                ShapeType::Elliptical => s.ellipse_ry = Some(500.),
                ShapeType::Trapezoid => s.left_angle = Some(82.),
                ShapeType::ArchedTrapezoid => (s.left_angle, s.right_angle, s.arch_height) = (Some(82.), Some(85.), Some(260.)),
                ShapeType::Triangle => s.apex_offset = Some(120.),
                ShapeType::Polygon => s.polygon_points = Some(vec![[0., 1400.], [0., 410.], [980., 0.], [1400., 300.], [1400., 1400.]]),
                _ => {}
            }
            p.kozijnen.push(k);
        }
        p.kozijnen[0].add_column(610.);
        let path = std::env::temp_dir().join(format!("ofs-ifcx-{}.ifcx", Uuid::new_v4()));
        crate::export::ifcx::generate_ifcx(&p, path.to_str().unwrap()).unwrap();
        let found = read_files(&[path.to_str().unwrap().into()]);
        std::fs::remove_file(&path).unwrap();
        let found = found.unwrap();
        for k in &p.kozijnen {
            let fit = &found.fits[&crate::ifc_guid::uuid_to_ifc_guid(&k.id)];
            let mut back = fit.shape.clone().unwrap();
            let mut was = k.frame.shape.clone();
            // a contour starts anywhere
            for s in [&mut back, &mut was] {
                if let Some(points) = &mut s.polygon_points {
                    points.sort_by(|a, b| a.partial_cmp(b).unwrap());
                }
            }
            assert_eq!(json!(back), json!(was));
            assert!(fit.shape_known);
            let sizes = |g: &Grid| g.columns.iter().chain(&g.rows).map(|d| d.size).collect::<Vec<_>>();
            assert_eq!(sizes(fit.grid.as_ref().unwrap()), sizes(&k.grid));
        }
    }

    #[test]
    fn our_own_cells_come_back() {
        let mut p = crate::kozijn::Project::new("Test", "1");
        let mut k = crate::kozijn::Kozijn::new("Raam", "K1", 2400., 1500.);
        k.add_column(1100.);
        k.cells[0].change_panel_opening(crate::kozijn::PanelType::TurnTilt, Some(crate::kozijn::OpeningDirection::Inward), &k.frame);
        k.studio = json!({ "cells": { "0": { "hinge": "right" } } });
        p.kozijnen.push(k);
        let path = std::env::temp_dir().join(format!("ofs-ifcx-{}.ifcx", Uuid::new_v4()));
        crate::export::ifcx::generate_ifcx(&p, path.to_str().unwrap()).unwrap();
        let found = read_files(&[path.to_str().unwrap().into()]);
        std::fs::remove_file(&path).unwrap();
        let found = found.unwrap();
        let fit = &found.fits[&crate::ifc_guid::uuid_to_ifc_guid(&p.kozijnen[0].id)];
        assert_eq!((fit.cells.len(), fit.note.as_str(), fit.face), (2, "", Some(67.)));
        assert_eq!((fit.width, fit.height, fit.depth), (2400., 1500., Some(114.)));
        let at = found.candidates[0].placement.as_ref().unwrap();
        assert_eq!((at.x, at.y, at.z, at.orientation), (0., -114., p.kozijnen[0].placement.z, 0.));
        let first = &fit.cells[fit.parts.iter().find_map(|p| p.cell.filter(|c| *c == 0)).unwrap()];
        assert_eq!((first.panel_type.as_str(), first.opening_direction.as_str(), first.hinge_side.as_str()), ("turn_tilt", "inward", "right"));
    }

    /// A window and a door as version 2026.52.0 of the schema can hold them.
    fn design() -> crate::kozijn::Project {
        use crate::kozijn::{Kozijn, Material, OpeningDirection, PanelType, Project, WoodType};
        let mut p = Project::new("Test", "1");
        p.id = Uuid::from_u128(0x11111111_11111111_11111111_11111111);
        let mut k = Kozijn::new("Raam", "K1", 2400., 1500.);
        k.id = Uuid::from_u128(0x22222222_22222222_22222222_22222222);
        k.add_column(1100.);
        k.frame.material = Material::Wood(WoodType::Accoya);
        (k.frame.color_inside, k.frame.color_outside) = ("RAL9016".into(), "RAL7016".into());
        k.cells[0].change_panel_opening(PanelType::TurnTilt, Some(OpeningDirection::Inward), &k.frame);
        k.studio = json!({ "colors": { "sash": { "outside": "RAL3005" } }, "cells": { "0": { "hinge": "right", "colors": { "sash": { "inside": "#123456" } } } } });
        let c = &mut k.cells[0];
        c.hardware_set = crate::hardware::default_hardware_set(c.panel_type, Some(OpeningDirection::Right), 1000., 1300., 24., &k.frame.material, crate::hardware::SecurityClass::RC2);
        c.glazing = serde_json::from_value(json!({ "glassType": "HR+++", "thicknessMm": 44.2, "ugValue": 0.53, "spacerType": "alu",
            "panes": [{ "thicknessMm": 6, "paneType": "gehard" }, { "thicknessMm": 4, "paneType": "float" }, { "thicknessMm": 8.8, "paneType": "gelamineerd" }] })).unwrap();
        c.is_escape = true;
        let c = &mut k.cells[1];
        c.glaslat = Some(serde_json::from_value(json!({ "position": "buiten", "material": "accoya", "widthMm": 18.5, "heightMm": 20, "mitered": false })).unwrap());
        c.roeden = Some(serde_json::from_value(json!({ "pattern": "grid", "kind": "in_cavity", "widthMm": 26, "vertical": 1, "horizontal": 2 })).unwrap());
        p.kozijnen.push(k);
        // a door beside a light on a parapet
        let mut k = Kozijn::new("Deur", "K2", 2000., 2300.);
        k.id = Uuid::from_u128(0x33333333_33333333_33333333_33333333);
        k.layout = Some(serde_json::from_value(json!({ "kind": "split", "direction": "row", "children": [
            { "size": 900, "node": { "kind": "leaf", "vulling": { "type": "deur", "doorKind": "enkel", "hingeSide": "links", "opensOutward": true, "glaslat": "buiten", "hardware": true } } },
            { "size": 1000, "node": { "kind": "leaf", "vulling": { "type": "glas" } } } ] })).unwrap());
        k.cells = vec![Default::default(), Default::default()];
        k.cells[1].glazing.glass_type = "Mat".into();
        k.studio = json!({ "cells": { "1": { "colors": { "bead": { "inside": "RAL1015" } } } } });
        p.kozijnen.push(k);
        p
    }

    /// The file is one that 2026.52.0 really wrote, of the same design.
    #[test]
    fn a_file_of_the_former_schema_loses_nothing() {
        let old = include_str!("testdata/schema-2026.52.0.ifcx");
        assert!(old.contains(r#""openaecSchema":"2026.52.0""#));
        let path = std::env::temp_dir().join(format!("ofs-ifcx-{}.ifcx", Uuid::new_v4()));
        // it was drawn with a sill of timber all through
        let mut made = design();
        made.kozijnen.iter_mut().for_each(|k| k.frame.aansluiting.dorpel = crate::edge::DorpelMake::Hout);
        crate::export::ifcx::generate_ifcx(&made, path.to_str().unwrap()).unwrap();
        let new = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        let (old, new) = (read(&[old]).unwrap(), read(&[&new]).unwrap());
        assert_eq!((old.schema_version.as_deref(), new.schema_version.as_deref()), (Some("2026.52.0"), Some("2026.52.1")));
        assert!(old.notes.is_empty() && old.fits.len() == 2);
        // what the old file does not know is absent, all the rest is the same
        fn within(old: &Value, new: &Value, at: &str) {
            match (old, new) {
                (Value::Null, _) => {}
                (Value::Object(a), Value::Object(b)) => a.iter().for_each(|(k, v)| within(v, b.get(k).unwrap_or(&Value::Null), &format!("{at}.{k}"))),
                (Value::Array(a), Value::Array(b)) if a.len() == b.len() => a.iter().zip(b).for_each(|(a, b)| within(a, b, at)),
                _ => assert_eq!(old, new, "{at}"),
            }
        }
        within(&json!(old.fits), &json!(new.fits), "fits");
        assert_eq!(json!(old.candidates), json!(new.candidates));
        for fit in old.fits.values() {
            assert!(fit.cells.iter().all(|c| c.detail.sash.is_none()) && fit.profiles.is_none());
        }
    }

    #[test]
    fn the_version_comes_from_the_imports_and_else_from_the_header() {
        let file = |header: Option<&str>, import: Option<&str>| {
            let mut doc = json!({ "header": { "ifcxVersion": "ifcx_alpha" }, "imports": [], "data": [] });
            if let Some(v) = header { doc["header"]["openaecSchema"] = json!(v); }
            if let Some(v) = import { doc["imports"] = json!([{ "uri": format!("https://github.com/OpenAEC-Foundation/ifcx-schema/releases/download/v{v}/openaec.ifcx") }]); }
            let found = read(&[&doc.to_string()]).unwrap();
            (found.schema_version, found.notes.len())
        };
        let v = |v: &str| Some(v.to_string());
        assert_eq!(file(None, Some("2026.52.1")), (v("2026.52.1"), 0));
        assert_eq!(file(Some("2026.52.0"), None), (v("2026.52.0"), 0));
        assert_eq!(file(Some("2026.52.0"), Some("2026.52.0")), (v("2026.52.0"), 0));
        assert_eq!(file(Some("2026.52.0"), Some("2026.52.1")), (v("2026.52.1"), 1));
    }

    #[test]
    fn our_own_colours_glass_and_hardware_come_back() {
        use crate::{ifc_marks, kozijn::Project, layout::{VakNode, Vakvulling}};
        let p = design();
        let path = std::env::temp_dir().join(format!("ofs-ifcx-{}.ifcx", Uuid::new_v4()));
        crate::export::ifcx::generate_ifcx(&p, path.to_str().unwrap()).unwrap();
        let found = read_files(&[path.to_str().unwrap().into()]);
        std::fs::remove_file(&path).unwrap();
        let found = found.unwrap();
        let ids: Vec<_> = p.kozijnen.iter().map(|k| crate::ifc_guid::uuid_to_ifc_guid(&k.id)).collect();
        let measures = ids.iter().zip(&p.kozijnen).map(|(id, k)| {
            let fit = &found.fits[id];
            assert_eq!(fit.note, "");
            (id.clone(), ifc_marks::Measure {
                grid: fit.grid.clone(),
                layout: k.layout.clone().map(|mut tree| { // as the screen builds it: only kinds and sides
                    if let VakNode::Split { children, .. } = &mut tree {
                        if let VakNode::Leaf { vulling: Vakvulling::Deur { glaslat, hardware, .. }, .. } = &mut children[0].node { (*glaslat, *hardware) = (None, None); }
                    }
                    tree
                }),
                panels: if fit.grid.is_some() { vec!["turn_tilt:right:inward".into(), "fixed:".into()] } else { vec![] },
                details: fit.cells.iter().map(|c| Some(c.detail.clone())).collect(),
                colors: fit.colors.clone(),
                ..Default::default()
            })
        }).collect();
        let mut q = Project::new("Terug", "2");
        ifc_marks::import(&mut q, &found.candidates, &ids.iter().map(|id| (id.clone(), 0)).collect::<Vec<_>>(), &measures, "x").unwrap();
        for (was, k) in p.kozijnen.iter().zip(&q.kozijnen) {
            assert_eq!((&k.frame.material, &k.frame.color_inside, &k.frame.color_outside), (&was.frame.material, &was.frame.color_inside, &was.frame.color_outside));
            assert_eq!((&k.studio["colors"], &k.studio["cells"]), (&was.studio["colors"], &was.studio["cells"]));
            assert_eq!(json!(k.layout), json!(was.layout));
            for ((_, a), (_, b)) in was.vakken().iter().zip(k.vakken()) {
                assert_eq!(json!([a.panel_type, a.glazing, a.glaslat, a.roeden, a.hardware_set, a.hardware, a.is_escape]),
                    json!([b.panel_type, b.glazing, b.glaslat, b.roeden, b.hardware_set, b.hardware, b.is_escape]));
            }
        }
    }

    #[test]
    fn our_own_profiles_and_material_come_back() {
        use crate::kozijn::{Kozijn, Material, OpeningDirection, PanelType, Project, WoodType};
        let there_and_back = |p: &Project, q: &mut Project| {
            let path = std::env::temp_dir().join(format!("ofs-ifcx-{}.ifcx", Uuid::new_v4()));
            crate::export::ifcx::generate_ifcx(p, path.to_str().unwrap()).unwrap();
            let found = read_files(&[path.to_str().unwrap().into()]);
            std::fs::remove_file(&path).unwrap();
            let found = found.unwrap();
            assert!(found.notes.is_empty(), "{:?}", found.notes);
            let ids: Vec<_> = p.kozijnen.iter().map(|k| crate::ifc_guid::uuid_to_ifc_guid(&k.id)).collect();
            let measures = ids.iter().map(|id| {
                let fit = &found.fits[id];
                let kind = |c: &Cell| format!("{}:{}:{}", if c.panel_type == "fixed_glass" { "fixed" } else { &c.panel_type }, c.hinge_side, c.opening_direction);
                (id.clone(), Measure { grid: fit.grid.clone(), panels: fit.cells.iter().map(kind).collect(), details: fit.cells.iter().map(|c| Some(c.detail.clone())).collect(),
                    colors: fit.colors.clone(), profiles: fit.profiles.clone(), frame: fit.frame.clone(), face: fit.face, width: fit.width, height: fit.height, depth: fit.depth.unwrap(), ..Default::default() })
            }).collect();
            let from = q.kozijnen.len();
            add_frames(q, &found, &ids.iter().map(|id| (id.clone(), 0)).collect::<Vec<_>>(), &measures, "x").unwrap();
            from
        };
        let mut p = Project::new("Test", "1");
        for (i, set) in crate::template::builtin_sjablonen().iter().enumerate() {
            let mut k = Kozijn::new_with_sjabloon(&set.name, &format!("K{i}"), 2400., 1500., set);
            k.add_column(1100.);
            k.cells[0].change_panel_opening(PanelType::TurnTilt, Some(OpeningDirection::Left), &k.frame);
            p.kozijnen.push(k);
        }
        // a section of the user's own, and another timber for one member
        let own: ProfileDefinition = serde_json::from_value(json!({ "id": "eigen-1", "name": "Eigen stijl", "material": "wood", "materialSubtype": null, "width": 71, "depth": 121.5, "sightline": 54,
            "glazingRebate": 17, "crossSection": [[0, 0], [71, 0], [71, 100], [54, 100], [54, 121.5], [0, 121.5]], "ufValue": 1.6, "applicableAs": ["frame"], "chambers": [[1, 2]], "width_note": { "width": 3 },
            "sponning": { "sponningType": "draaikiep", "width": 12, "depth": 17, "position": "binnen", "rubberCount": 2, "kernhout": 20 },
            "grooveFigures": [{ "points": [[0, 0], [12, 0]], "category": "vaksponning", "label": "Raam" }], "glaslatWidth": 14, "jointPlanes": [20, 40] })).unwrap();
        let mut k = Kozijn::new("Eigen", "E1", 1200.4, 1500.);
        k.frame.profile = crate::profile::ProfileRef { id: own.id.clone(), name: own.name.clone() };
        (k.frame.frame_width, k.frame.frame_depth) = (71., 121.5);
        (k.grid.columns[0].size, k.grid.rows[0].size) = (1200.4 - 142., 1500. - 142.);
        k.frame.bottom_material = Some(Material::Wood(WoodType::Eiken));
        k.frame.perimeter_stop = Some(serde_json::from_value(json!({ "profileName": "Aanslag", "projectionMm": 12, "thicknessMm": 20 })).unwrap());
        // a set of the user's own comes along as a whole
        let mut set = crate::template::builtin_sjablonen().remove(0);
        set.id = "eigen-set".into();
        k.frame.profile_set = Some(set);
        p.kozijnen.push(k);
        p.set_custom_profile(own.clone());

        let mut q = Project::new("Terug", "2");
        there_and_back(&p, &mut q);
        for (was, k) in p.kozijnen.iter().zip(&q.kozijnen) {
            assert_eq!(json!(k.frame), json!(was.frame), "{}", was.name);
            assert_eq!(json!([k.grid.columns, k.grid.rows]), json!([was.grid.columns, was.grid.rows]), "{}", was.name);
            for (a, b) in was.cells.iter().zip(&k.cells) {
                let sash = |c: &crate::kozijn::Cell| json!([c.sash_profile, c.sash_top_profile, c.sash_bottom_profile, c.sash_width, c.sash_depth, c.sash_profile_snapshot]);
                assert_eq!(sash(b), sash(a), "{}", was.name);
            }
            assert!(!k.studio["ifcReview"].as_str().unwrap_or_default().contains("rofiel"), "{}", k.studio["ifcReview"]);
        }
        assert_eq!(json!(q.custom_profiles), json!([own]));
        // the section the project already has stays, and that is said
        let mut other = own.clone();
        other.width = 80.;
        let mut q = Project::new("Eigen versie", "3");
        q.set_custom_profile(other.clone());
        there_and_back(&p, &mut q);
        assert_eq!(json!(q.custom_profiles), json!([other]));
        assert!(q.kozijnen.last().unwrap().studio["ifcReview"].as_str().unwrap().contains("andere doorsnede"));
    }

    #[test]
    fn what_cannot_be_read_of_a_cell_is_told() {
        let cell = json!({ "panelType": "turn", "widthMm": 1, "heightMm": 1, "bars": { "pattern": "grid", "widthMm": 900 }, "colors": { "sash": { "inside": 3 } } });
        let found = read(&[&file(json!([
            { "path": "w", "children": { "c": "c" }, "attributes": { "bsi::ifc::class": class("IfcWindow"), "usd::usdgeom::mesh": plate(&[[0., 0.], [1., 0.], [1., 1.], [0., 1.]]) } },
            { "path": "c", "children": { "g": "g" }, "attributes": { "openaec::frame::cell": cell, "openaec::frame::hardware": { "securityClass": "rc9" } } },
            { "path": "g", "attributes": { "bsi::ifc::class": class("IfcPlate"), "openaec::frame::glazing": { "glassType": "HR++" } } }]))]).unwrap();
        let fit = found.fits.values().next().unwrap();
        assert_eq!(fit.note.split_once(" · ").unwrap().1, "Beslag niet overgenomen · Glas niet overgenomen · Roeden niet overgenomen");
        let d = &fit.cells[0].detail;
        assert!(d.glazing.is_none() && d.hardware_set.is_none() && d.bars.is_none() && d.colors.is_none());
    }

    #[test]
    fn what_is_no_model_is_refused() {
        assert!(read(&["ISO-10303-21;"]).unwrap_err().contains("Geen leesbaar IFCX"));
        assert!(read(&["{}"]).unwrap_err().contains("geen IFCX"));
        let loops = json!([{ "path": "r", "children": { "a": "a" } }, { "path": "a", "children": { "b": "b" } }, { "path": "b", "children": { "a": "a" } }]);
        assert!(read(&[&file(loops)]).unwrap_err().contains("zichzelf"));
    }
}
