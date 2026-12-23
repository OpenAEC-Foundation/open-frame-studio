//! The project as an IFCX file, beside the .ofs of the editor itself.
//! One editable project and its derived IFCX geometry in a single spatial tree.
use crate::export::{ifc, ifcx::{self, Shapeless}};
use crate::kozijn::Project;
use serde::Deserialize;
use serde_json::{json, value::RawValue, Value};
use std::collections::{BTreeMap, BTreeSet};

const KEY: &str = "openaec::frame::project";

const DESIGN: &str = "openaec::frame::design";
const COLLECTIONS: [&str; 7] = [
    "kozijnen",
    "vliesgevels",
    "combinations",
    "customProfiles",
    "customSjablonen",
    "bcfTopics",
    "quotations",
];

#[derive(Debug)]
pub struct Source {
    original: String,
    baseline: Value,
}

#[derive(Deserialize)]
struct Layer<'a> {
    #[serde(borrow)]
    data: Vec<Node<'a>>,
    header: Value,
    imports: Vec<Value>,
    schemas: serde_json::Map<String, Value>,
}

#[derive(Deserialize)]
struct Node<'a> {
    path: String,
    #[serde(borrow, default)]
    attributes: std::collections::BTreeMap<String, &'a RawValue>,
}

pub fn read(text: &str, legacy: bool) -> Result<Project, String> {
    let parse = |e: serde_json::Error| e.to_string();
    if legacy
        && serde_json::from_str::<Value>(text)
            .map_err(parse)?
            .get("header")
            .is_none()
    {
        return serde_json::from_str(text).map_err(parse);
    }
    let layer: Layer = serde_json::from_str(text).map_err(parse)?;
    if !layer.data.iter().any(|n| n.attributes.contains_key(KEY)) {
        return Err("Dit IFCX-bestand bevat geen bewerkbaar OFS-project. Open het via IFC-selectie.".into());
    }
    if layer.header["ifcxVersion"].as_str().is_none()
        || layer.imports.iter().any(|i| !i["uri"].is_string())
        || !layer.schemas.contains_key(KEY)
    {
        return Err("Ongeldig IFCX-project".into());
    }
    let records: Vec<_> = layer
        .data
        .iter()
        .filter_map(|n| n.attributes.get(KEY).map(|raw| (&n.path, *raw)))
        .collect();
    let [(path, raw)] = records.as_slice() else {
        return Err("Verwacht één bewerkbaar Frame-project".into());
    };
    let mut model: Value = serde_json::from_str(raw.get()).map_err(parse)?;
    let collections = model
        .as_object_mut()
        .ok_or("Projectgegevens ontbreken")?
        .remove("collections");
    if let Some(ref lists) = collections {
        let mut designs = BTreeMap::new();
        for n in &layer.data {
            if let Some(raw) = n.attributes.get(DESIGN) {
                if designs.insert(n.path.as_str(), raw).is_some() {
                    return Err(format!("Meerdere ontwerpen op {}", n.path));
                }
            }
        }
        for key in COLLECTIONS {
            let paths = lists[key]
                .as_array()
                .ok_or_else(|| format!("Ongeldige lijst {key}"))?;
            let mut items = Vec::new();
            for id in paths {
                let raw = designs
                    .remove(id.as_str().ok_or("Ongeldig ontwerppad")?)
                    .ok_or_else(|| format!("Ontwerp ontbreekt of dubbel gebruikt: {id}"))?;
                items.push(serde_json::from_str(raw.get()).map_err(parse)?);
            }
            model[key] = Value::Array(items);
        }
    }
    let mut project: Project = serde_json::from_value(model.clone()).map_err(parse)?;
    let (mut baseline, _) = document(&project, "")?;
    if collections.is_none() {
        // Earlier previews embedded the editable model on a single node.
        if **path != ifc::spatial_ids(&project.id)[0].to_string() {
            baseline["data"] = json!([{"path":path,"attributes":{(KEY):model}}]);
        } else {
            for n in baseline["data"].as_array_mut().unwrap() {
                n["attributes"].as_object_mut().map(|a| a.remove(DESIGN));
                if n["path"] == **path {
                    n["attributes"][KEY] = model.clone();
                }
            }
        }
        baseline["imports"] = Value::Array(
            layer
                .imports
                .into_iter()
                .filter(|i| {
                    i["uri"]
                        .as_str()
                        .unwrap()
                        .contains("/OpenAEC-Foundation/ifcx-schema/")
                })
                .collect(),
        );
        baseline["schemas"] = json!({(KEY):layer.schemas[KEY]});
    }
    project.source_ifcx = Some(std::sync::Arc::new(Source {
        original: text.into(),
        baseline,
    }));
    Ok(project)
}

pub(crate) fn document(project: &Project, timestamp: &str) -> Result<(Value, Vec<Shapeless>), String> {
    let (mut doc, shapeless) = ifcx::tree(project, timestamp)?;
    let mut model = serde_json::to_value(project).map_err(|e| e.to_string())?;
    // A size that is no number is written as null, and then the file never opens again.
    Project::deserialize(&model).map_err(|e| format!("Het project bevat een ongeldige waarde: {e}"))?;
    let nodes = doc["data"].as_array_mut().ok_or("IFCX-data ontbreekt")?;
    let indices: BTreeMap<String, usize> = nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n["path"].as_str().unwrap().to_owned(), i))
        .collect();
    let root = *indices
        .get(&ifc::spatial_ids(&project.id)[0].to_string())
        .ok_or("IFCX-project ontbreekt")?;
    let mut used = BTreeSet::new();
    for key in COLLECTIONS {
        let mut paths = Vec::new();
        let items = model
            .as_object_mut()
            .unwrap()
            .remove(key)
            .unwrap_or(json!([]));
        for (i, item) in items
            .as_array()
            .ok_or_else(|| format!("Geen lijst: {key}"))?
            .iter()
            .enumerate()
        {
            let id = item["id"]
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| i.to_string());
            let mut path = id.clone();
            let index = if let Some(&j) = indices
                .get(&id)
                .filter(|_| matches!(key, "kozijnen" | "vliesgevels" | "combinations") && !used.contains(&id))
            {
                j
            } else {
                let own = |name: String| uuid::Uuid::new_v5(&project.id, name.as_bytes()).to_string();
                path = own(format!("frame/{key}/{id}"));
                // two with one ID are kept both
                if used.contains(&path) || indices.contains_key(&path) {
                    path = own(format!("frame/{key}/{id}/{i}"));
                }
                nodes[root]["children"][format!("{key}-{path}")] = json!(path);
                nodes.push(json!({"path":path}));
                nodes.len() - 1
            };
            if !used.insert(path.clone()) {
                return Err(format!("Dubbel ontwerp: {path}"));
            }
            nodes[index]["attributes"][DESIGN] = item.clone();
            paths.push(path);
        }
        model["collections"][key] = json!(paths);
    }
    nodes[root]["attributes"][KEY] = model;
    for key in [KEY, DESIGN] {
        doc["schemas"][key] = json!({"value":{"dataType":"Object"}});
    }
    Ok((doc, shapeless))
}

pub fn write(project: &Project) -> Result<String, String> {
    prepare_save(project, None).map(|s| s.text)
}

/// What others did in the file since it was opened.
#[derive(Debug, Default, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Others {
    pub changed: Vec<String>,
    /// Marks that both gave out.
    pub double_marks: Vec<String>,
}

#[derive(Debug)]
pub struct Saved {
    pub text: String,
    pub source: std::sync::Arc<Source>,
    pub others: Others,
}

/// Keep our own view as baseline. Concurrent edits on disk must remain external
/// on the next save too. Install this source only after a successful write.
pub fn prepare_save(
    project: &Project,
    current: Option<&str>,
) -> Result<Saved, String> {
    let (mut ours, _) = document(project, "")?;
    let local;
    let mut merged = None;
    if let Some(s) = &project.source_ifcx {
        if let Some(latest) = current.filter(|t| *t != s.original) {
            merged = Some(onto(project, &s.original, latest)?);
        }
        local = ifcx_save::save(&s.original, &s.baseline, &ours).map_err(|e| e.to_string())?;
    } else {
        ours["header"]["timestamp"] =
            json!(chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string());
        local = format!(
            "{{{}}}",
            ["header", "imports", "schemas", "data"]
                .map(|key| format!("\"{key}\":{}", ours[key]))
                .join(",")
        );
        ours["header"]["timestamp"] = json!("");
    }
    let (text, others) = merged.unwrap_or_else(|| (local.clone(), Others::default()));
    Ok(Saved {
        text,
        source: std::sync::Arc::new(Source {
            original: local,
            baseline: ours,
        }),
        others,
    })
}

fn clash(what: &str) -> String {
    format!("Niet opgeslagen: {what} is intussen ook door iemand anders gewijzigd. Bewaar uw versie met Opslaan als.")
}

/// Our changes on the file as others left it. Frames, walls and settings are put
/// together one by one, and all shapes follow from the result: the shapes of a
/// combination that both worked on would otherwise be of two projects.
fn onto(project: &Project, opened: &str, latest: &str) -> Result<(String, Others), String> {
    let unreadable = |e| format!("Niet opgeslagen: het bestand is door iemand anders gewijzigd en nu niet te lezen ({e}). Bewaar uw versie met Opslaan als.");
    let theirs = read(latest, false).map_err(unreadable)?;
    let base = read(opened, false)?;
    if theirs.id != base.id {
        return Err("Niet opgeslagen: in dit bestand staat nu een ander project. Bewaar uw versie met Opslaan als.".into());
    }
    let value = |p: &Project| serde_json::to_value(p).map_err(|e| e.to_string());
    let (b, o, t) = (value(&base)?, value(project)?, value(&theirs)?);
    let mut others = Others::default();
    let mut both = serde_json::Map::new();
    let empty = json!([]);
    for key in COLLECTIONS {
        let lists = [&b, &o, &t].map(|v| v.get(key).unwrap_or(&empty));
        both.insert(key.into(), merge_list(key, lists, &mut others.changed)?);
    }
    let rest = |v: &Value| {
        let mut v = v.clone();
        if let Some(o) = v.as_object_mut() {
            COLLECTIONS.iter().for_each(|key| {
                o.remove(*key);
            });
        }
        v
    };
    let (b, o, t) = (rest(&b), rest(&o), rest(&t));
    if t != b {
        others.changed.push("projectgegevens".into());
    }
    if let Some(Value::Object(fields)) = merge("projectgegevens", Some(&b), Some(&o), Some(&t))? {
        both.extend(fields);
    }
    let mut seen = BTreeSet::new();
    let marks = |p: &Project, mark: &str| p.kozijnen.iter().filter(|k| k.mark.trim().to_lowercase() == mark).count();
    for k in both["kozijnen"].as_array().into_iter().flatten() {
        let mark = k["mark"].as_str().unwrap_or_default().trim();
        let lower = mark.to_lowercase();
        if !seen.insert(lower.clone()) && marks(project, &lower) < 2 && marks(&theirs, &lower) < 2 {
            others.double_marks.push(mark.into());
        }
    }
    let both: Project = serde_json::from_value(Value::Object(both)).map_err(|e| e.to_string())?;
    let (now, _) = document(&both, "")?;
    let before = &theirs.source_ifcx.as_ref().ok_or("Bron ontbreekt")?.baseline;
    foreign_clash(opened, latest, before, &now)?;
    let text = ifcx_save::save(latest, before, &now).map_err(|e| format!("Niet opgeslagen. Bewaar uw versie met Opslaan als. ({e})"))?;
    Ok((text, others))
}

/// Three versions of one value: what only one of them changed is taken from that one.
fn merge(what: &str, base: Option<&Value>, ours: Option<&Value>, theirs: Option<&Value>) -> Result<Option<Value>, String> {
    if ours == theirs || theirs == base {
        return Ok(ours.cloned());
    }
    if ours == base {
        return Ok(theirs.cloned());
    }
    let (Some(Value::Object(o)), Some(Value::Object(t))) = (ours, theirs) else {
        return Err(clash(what));
    };
    let mut out = serde_json::Map::new();
    for key in o.keys().chain(t.keys().filter(|key| !o.contains_key(*key))) {
        let at = format!("{what}/{key}");
        if let Some(v) = merge(&at, base.and_then(|b| b.get(key)), o.get(key), t.get(key))? {
            out.insert(key.clone(), v);
        }
    }
    Ok(Some(Value::Object(out)))
}

fn merge_list(key: &str, [base, ours, theirs]: [&Value; 3], changed: &mut Vec<String>) -> Result<Value, String> {
    let kind = match key {
        "kozijnen" => "kozijn",
        "vliesgevels" => "vliesgevel",
        "combinations" => "kozijncombinatie",
        "customProfiles" => "profiel",
        "customSjablonen" => "sjabloon",
        "bcfTopics" => "BCF-melding",
        _ => "offerte",
    };
    let ids = |list: &Value| -> Option<Vec<String>> {
        let all: Vec<String> = list.as_array()?.iter().map(|v| v["id"].as_str().map(str::to_owned)).collect::<Option<_>>()?;
        (all.iter().collect::<BTreeSet<_>>().len() == all.len()).then_some(all)
    };
    let (Some(b), Some(o), Some(t)) = (ids(base), ids(ours), ids(theirs)) else {
        // without an ID of its own for each the list is one whole
        if theirs != base {
            changed.push(key.into());
        }
        return Ok(merge(key, Some(base), Some(ours), Some(theirs))?.unwrap_or(json!([])));
    };
    let get = |list: &'_ Value, id: &String| list.as_array().and_then(|a| a.iter().find(|v| v["id"].as_str() == Some(id))).cloned();
    // Who changed the order of what was there gives the order; what the other added comes after it.
    let kept = |list: &[String]| list.iter().filter(|id| b.contains(id)).cloned().collect::<Vec<_>>();
    let still = |list: &[String]| b.iter().filter(|id| list.contains(id)).cloned().collect::<Vec<_>>();
    let (first, second) = if kept(&t) == still(&t) && kept(&o) != still(&o) { (&o, &t) } else { (&t, &o) };
    let mut out = vec![];
    for id in first.iter().chain(second.iter().filter(|id| !first.contains(id))) {
        let versions = [get(base, id), get(ours, id), get(theirs, id)];
        let name = versions.iter().flatten().next_back().map(|v| ["mark", "name", "title", "number"].iter()
            .find_map(|f| v[*f].as_str().filter(|s| !s.trim().is_empty())).unwrap_or(id).to_string()).unwrap_or_default();
        let what = format!("{kind} {name}");
        let [b, o, t] = &versions;
        if t != b && t != o {
            changed.push(what.clone());
        }
        out.extend(if o == t || t == b { o.clone() } else if o == b { t.clone() } else { return Err(clash(&what)) });
    }
    Ok(json!(out))
}

type Places<'a> = BTreeMap<&'a str, BTreeMap<(&'static str, &'a str), &'a Value>>;

/// Every value in the nodes of a file; of a name that occurs again the last one counts.
fn places(doc: &Value) -> Places<'_> {
    let mut out = Places::new();
    for n in doc["data"].as_array().into_iter().flatten() {
        let Some(path) = n["path"].as_str() else { continue };
        let node = out.entry(path).or_default();
        for section in ["children", "inherits", "attributes"] {
            node.extend(n[section].as_object().into_iter().flatten().map(|(name, v)| ((section, name.as_str()), v)));
        }
    }
    out
}

fn same(a: Option<&&Value>, b: Option<&&Value>) -> bool {
    fn equal(a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::Number(a), Value::Number(b)) => a == b || a.as_f64() == b.as_f64(),
            (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| equal(a, b)),
            (Value::Object(a), Value::Object(b)) => a.len() == b.len() && a.iter().all(|(k, a)| b.get(k).is_some_and(|b| equal(a, b))),
            _ => a == b,
        }
    }
    match (a, b) {
        (Some(a), Some(b)) => equal(a, b),
        (a, b) => a.is_none() && b.is_none(),
    }
}

/// Another program may have changed a value that OFS derives, such as the place
/// of a frame. That does not show in the project, and may not get lost unseen.
fn foreign_clash(opened: &str, latest: &str, before: &Value, now: &Value) -> Result<(), String> {
    let parse = |text: &str| serde_json::from_str::<Value>(text.trim_start_matches('\u{feff}')).map_err(|e| e.to_string());
    let (opened, latest) = (parse(opened)?, parse(latest)?);
    let [opened, latest, before, now] = [&opened, &latest, before, now].map(places);
    for (path, node) in &latest {
        for (place, value) in node {
            if [KEY, DESIGN].contains(&place.1) {
                continue;
            }
            let [was, ours_before, ours_now] = [&opened, &before, &now].map(|all| all.get(path).and_then(|n| n.get(place)).copied());
            let theirs = !same(was.as_ref(), Some(value)) && !same(ours_before.as_ref(), Some(value));
            let gone = before.contains_key(path) && !now.contains_key(path);
            if theirs && (gone || !same(ours_before.as_ref(), ours_now.as_ref()) && !same(ours_now.as_ref(), Some(value))) {
                return Err(clash(&format!("{path}/{}", place.1)));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_file_carries_editable_data_geometry_and_host_links() {
        let mut p = Project::new("Test", "P1");
        let empty = write(&p).unwrap();
        assert!(read(&empty, false).unwrap().kozijnen.is_empty());
        let mut k = crate::kozijn::Kozijn::new("Frame", "K1", 1200., 1600.);
        k.placement.wall_id = Some("/walls/1".into());
        let id = k.id.to_string();
        p.add_new_kozijn(k);
        let text = write(&p).unwrap();
        assert!(text.find("imports").unwrap() < text.find("\"data\"").unwrap());
        let mut doc: Value = serde_json::from_str(&text).unwrap();
        assert!(doc["imports"][0]["uri"]
            .as_str()
            .unwrap()
            .contains(ifcx::SCHEMA_VERSION));
        let data = doc["data"].as_array_mut().unwrap();
        assert_eq!(
            data.iter()
                .filter(|n| n["attributes"].get(KEY).is_some())
                .count(),
            1
        );
        assert!(data
            .iter()
            .any(|n| n["attributes"]["usd::usdgeom::mesh"]["points"].is_array()));
        assert!(data.iter().any(|n| n["path"] == "/walls/1"));
        assert!(data.iter().any(
            |n| n["attributes"]["openaec::opening"] == json!({"host":"/walls/1","fills":[id]})
        ));
        let node = data.iter_mut().find(|n| n["path"] == id).unwrap();
        assert_eq!(node["attributes"][DESIGN]["id"], id);
        node["attributes"]["other::label"] = json!("retained");
        data.push(json!({"path":"other","attributes":{"other::number":123}}));
        let text = doc.to_string().replace(
            "other::number\":123",
            "other::number\":1.234567890123456789",
        );
        let mut reopened = read(&text, false).unwrap();
        assert_eq!(write(&reopened).unwrap(), text);
        reopened.kozijnen[0].resize(1800., 1600.);
        let changed = write(&reopened).unwrap();
        assert!(changed.contains("1.234567890123456789"));
        let doc: Value = serde_json::from_str(&changed).unwrap();
        let data = doc["data"].as_array().unwrap();
        let attrs = &data.iter().find(|n| n["path"] == id).unwrap()["attributes"];
        assert_eq!(attrs["other::label"], "retained");
        assert_eq!(attrs["openaec::frame::frame"]["outerWidthMm"], 1800.);
        let (fresh, _) = document(&reopened, "").unwrap();
        for n in fresh["data"].as_array().unwrap() {
            let existing = data.iter().find(|x| x["path"] == n["path"]).unwrap();
            assert_eq!(
                existing["attributes"]["usd::usdgeom::mesh"],
                n["attributes"]["usd::usdgeom::mesh"]
            );
        }
        assert_eq!(
            read(&changed, false).unwrap().kozijnen[0].frame.outer_width,
            1800.
        );
    }

    #[test]
    fn concurrent_edits_and_repeated_contributions() {
        let text = write(&Project::new("Opened", "01")).unwrap();
        let mut p = read(&text, false).unwrap();
        // A colleague adds a frame while we edit the project name.
        let mut colleague = read(&text, false).unwrap();
        colleague.add_new_kozijn(crate::kozijn::Kozijn::new("Other", "K1", 900., 1600.));
        let disk = write(&colleague).unwrap();
        p.project_info.name = "Local".into();
        let both = prepare_save(&p, Some(&disk)).unwrap();
        assert_eq!(both.others.changed, ["kozijn K1"]);
        let result = read(&both.text, false).unwrap();
        assert_eq!(result.kozijnen.len(), 1);
        assert_eq!(result.project_info.name, "Local");

        let disk = text.replacen(
            "\"data\":[",
            r#""data":[{"path":"wall","attributes":{"a":1}},{"path":"wall","attributes":{"b":2}},"#,
            1,
        );
        p.project_info.name = "Local".into();
        let Saved { text: saved, source: next, others } = prepare_save(&p, Some(&disk)).unwrap();
        assert!(others.changed.is_empty());
        let doc: Value = serde_json::from_str(&saved).unwrap();
        assert_eq!(
            doc["data"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|n| n["path"] == "wall")
                .count(),
            2
        );
        assert_eq!(read(&saved, false).unwrap().project_info.name, "Local");
        p.source_ifcx = Some(next);
        p.project_info.name = "Next".into();
        let conflict = prepare_save(&p, Some(&saved.replace("Local", "Remote"))).unwrap_err();
        assert!(conflict.contains("projectInfo/name") && conflict.contains("Opslaan als"), "{conflict}");
    }

    fn frame(mark: &str) -> crate::kozijn::Kozijn {
        crate::kozijn::Kozijn::new(mark, mark, 1200., 1600.)
    }
    fn marks(p: &Project) -> Vec<&str> {
        p.kozijnen.iter().map(|k| k.mark.as_str()).collect()
    }

    #[test]
    fn two_people_add_frames_at_once() {
        let mut p = Project::new("Pui", "1");
        for mark in ["A", "B", "C"] {
            p.kozijnen.push(frame(mark));
        }
        let mut combo = crate::combination::CombinationKozijn::new("Pui", "PUI1");
        combo.add_member(p.kozijnen[0].id, 0., 0.);
        combo.add_member(p.kozijnen[1].id, 1200., 0.);
        p.combinations.push(combo);
        let text = write(&p).unwrap();
        let (mut ours, mut colleague) = (read(&text, false).unwrap(), read(&text, false).unwrap());
        // both call the new one K1; the colleague also takes one away, and we change one of the combination
        colleague.kozijnen.push(frame("K1"));
        colleague.kozijnen.retain(|k| k.mark != "C");
        colleague.project_info.client = "Ander".into();
        ours.kozijnen.push(frame("K1"));
        ours.kozijnen[0].resize(1500., 1600.);
        ours.project_info.name = "Wij".into();
        let disk = write(&colleague).unwrap();
        let saved = prepare_save(&ours, Some(&disk)).unwrap();
        assert_eq!(saved.others.double_marks, ["K1"]);
        assert!(saved.others.changed.contains(&"kozijn C".to_string()) && !saved.others.changed.contains(&"kozijn A".to_string()), "{:?}", saved.others);
        let both = read(&saved.text, false).unwrap();
        assert_eq!(marks(&both), ["A", "B", "K1", "K1"]);
        assert_eq!((both.project_info.name.as_str(), both.project_info.client.as_str()), ("Wij", "Ander"));
        // the shapes are those of the project that came out of it
        let mut fresh: Value = serde_json::from_str(&write(&{ let mut q = both.clone(); q.source_ifcx = None; q }).unwrap()).unwrap();
        let mut file: Value = serde_json::from_str(&saved.text).unwrap();
        for d in [&mut fresh, &mut file] {
            d["header"]["timestamp"] = Value::Null;
            d["data"].as_array_mut().unwrap().sort_by_key(|n| n["path"].to_string());
        }
        assert_eq!(fresh, file);
        // the next save keeps what the colleague did, though it is not on our screen
        ours.source_ifcx = Some(saved.source);
        ours.kozijnen.push(frame("K9"));
        let again = prepare_save(&ours, Some(&saved.text)).unwrap();
        assert_eq!(marks(&read(&again.text, false).unwrap()), ["A", "B", "K1", "K1", "K9"]);
        ours.source_ifcx = Some(again.source);
        assert_eq!(prepare_save(&ours, Some(&again.text)).unwrap().text, again.text);
        // the same frame by both is for a person to solve
        let mut colleague = read(&again.text, false).unwrap();
        colleague.kozijnen[1].resize(900., 1600.);
        ours.kozijnen[1].resize(1000., 1600.);
        let e = prepare_save(&ours, Some(&write(&colleague).unwrap())).unwrap_err();
        assert!(e.contains("kozijn B") && e.contains("Opslaan als"), "{e}");
        // and so is a frame that is changed here and gone there
        colleague.kozijnen.remove(1);
        assert!(prepare_save(&ours, Some(&write(&colleague).unwrap())).unwrap_err().contains("kozijn B"));
        assert!(prepare_save(&ours, Some(&write(&Project::new("X", "2")).unwrap())).unwrap_err().contains("ander project"));
        assert!(prepare_save(&ours, Some("{")).unwrap_err().contains("Opslaan als"));
    }

    #[test]
    fn a_change_of_another_program_is_not_overwritten() {
        let mut p = Project::new("Test", "1");
        p.kozijnen.push(frame("A"));
        let id = p.kozijnen[0].id.to_string();
        let text = write(&p).unwrap();
        let mut ours = read(&text, false).unwrap();
        let mut doc: Value = serde_json::from_str(&text).unwrap();
        let node = doc["data"].as_array_mut().unwrap().iter_mut().find(|n| n["path"] == id).unwrap();
        node["attributes"]["usd::xformop"]["transform"][3][0] = json!(7.);
        node["attributes"]["other::note"] = json!("x");
        let disk = doc.to_string();
        ours.kozijnen[0].name = "Nieuw".into();
        let saved = prepare_save(&ours, Some(&disk)).unwrap().text;
        assert!(saved.contains("other::note") && saved.contains("Nieuw"));
        ours.kozijnen[0].placement.x = 500.;
        let e = prepare_save(&ours, Some(&disk)).unwrap_err();
        assert!(e.contains("usd::xformop"), "{e}");
    }

    #[test]
    fn what_has_no_shape_is_saved_all_the_same() {
        let mut p = Project::new("Half", "1");
        for mark in ["A", "GLAS", "MAAT", "WAND"] {
            p.kozijnen.push(frame(mark));
        }
        p.kozijnen[1].cells[0].glazing.thickness_mm = 0.;
        p.kozijnen[2].grid.columns[0].size -= 5.;
        p.kozijnen[3].placement.wall_id = Some(p.kozijnen[0].id.to_string());
        // twice the same ID, and a mark with a broken link to an IFC
        p.kozijnen.push(p.kozijnen[0].clone());
        let mut broken = frame("LINK");
        broken.studio["ifcInstances"] = json!([]);
        p.kozijnen.push(broken);
        let mut vg = crate::vliesgevel::grid::template_unitized(3000., 3000.);
        vg.mullion_width = 2000.;
        p.vliesgevels.push(vg);
        let mut combo = crate::combination::CombinationKozijn::new("Pui", "PUI1");
        combo.add_member(p.kozijnen[0].id, 0., 0.);
        combo.add_member(p.kozijnen[1].id, 1200., 0.);
        p.combinations.push(combo.clone());
        p.combinations.push(combo);
        let without = ifcx::shapeless(&p).unwrap();
        assert_eq!(without.len(), 7, "{without:?}");
        let text = write(&p).unwrap();
        let mut back = read(&text, false).unwrap();
        assert_eq!(json!(back), json!(p));
        assert_eq!(write(&back).unwrap(), text);
        assert!(ifcx::generate_ifcx(&p, "half.ifcx").unwrap_err().contains("Kozijn GLAS"));
        // once it is right the shape is there, and it goes again
        let id = p.kozijnen[1].id.to_string();
        let shape = |text: &str| {
            let doc: Value = serde_json::from_str(text).unwrap();
            let n = doc["data"].as_array().unwrap().iter().find(|n| n["path"] == id).unwrap().clone();
            assert_eq!(n["attributes"][DESIGN]["id"], json!(id));
            n["children"].as_object().is_some_and(|c| !c.is_empty())
        };
        assert!(!shape(&text));
        back.kozijnen[1].cells[0].glazing.thickness_mm = 24.;
        let right = write(&back).unwrap();
        assert!(shape(&right));
        let mut back = read(&right, false).unwrap();
        back.kozijnen[1].cells[0].glazing.thickness_mm = 0.;
        assert!(!shape(&write(&back).unwrap()));
    }

    #[test]
    fn an_export_for_others_is_no_project() {
        let mut p = Project::new("Test", "1");
        p.kozijnen.push(frame("A"));
        let path = std::env::temp_dir().join(format!("{}.ifcx", p.id));
        ifcx::generate_ifcx(&p, path.to_str().unwrap()).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert!(!text.contains(KEY) && !text.contains(DESIGN));
        assert!(read(&text, false).unwrap_err().contains("IFC-selectie"));
    }

    #[test]
    fn a_file_that_would_not_open_again_is_not_written() {
        let mut p = Project::new("Test", "1");
        p.kozijnen.push(frame("A"));
        p.kozijnen[0].frame.outer_width = f64::NAN;
        assert!(write(&p).unwrap_err().contains("ongeldige waarde"));
    }

    #[test]
    fn upgrade_snapshot_and_keep_one_project() {
        let mut p = Project::new("Legacy", "01");
        p.add_new_kozijn(crate::kozijn::Kozijn::new("Frame", "K1", 1200., 1600.));
        let old = json!({"header":{"ifcxVersion":"ifcx_alpha"},
            "imports":[{"uri":"https://github.com/OpenAEC-Foundation/ifcx-schema/releases/download/v2026.52.0/openaec.ifcx"}],
            "schemas":{(KEY):{"value":{"dataType":"Object"}}},
            "data":[{"path":"legacy","attributes":{(KEY):p}}]});
        let text = write(&read(&old.to_string(), false).unwrap()).unwrap();
        assert!(text.contains("usd::usdgeom::mesh"));
        assert!(!text.contains("v2026.52.0/"));
        assert_eq!(read(&text, false).unwrap().id, p.id);
    }

    #[test]
    fn migrate_and_preserve_foreign_data() {
        let project = read(include_str!("../../docs/Beslag/Beslag.ofs"), true).unwrap();
        let text = write(&project)
            .unwrap()
            .replacen('{', "{\"other\":1.234567890123456789,", 1);
        let mut back = read(&text, false).unwrap();
        assert_eq!(project.id, back.id);
        assert_eq!(project.kozijnen.len(), back.kozijnen.len());
        assert_eq!(write(&back).unwrap(), text);
        back.project_info.name = "Changed".into();
        let edited = write(&back).unwrap();
        assert!(edited.contains("1.234567890123456789"));
        assert_eq!(read(&edited, false).unwrap().project_info.name, "Changed");
        assert!(read("{}", false).is_err());
    }
}
