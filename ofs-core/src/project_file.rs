//! One editable project and its derived IFCX geometry in a single spatial tree.
use crate::export::{ifc, ifcx};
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
        return Err("Verwacht Ã©Ã©n bewerkbaar Frame-project".into());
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
    let mut baseline = document(&project, "")?;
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

pub(crate) fn document(project: &Project, timestamp: &str) -> Result<Value, String> {
    let mut doc = ifcx::document(project, timestamp)?;
    let mut model = serde_json::to_value(project).map_err(|e| e.to_string())?;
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
                .filter(|_| matches!(key, "kozijnen" | "vliesgevels" | "combinations"))
            {
                j
            } else {
                path = uuid::Uuid::new_v5(&project.id, format!("frame/{key}/{id}").as_bytes())
                    .to_string();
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
    Ok(doc)
}

pub fn write(project: &Project) -> Result<String, String> {
    prepare_save(project, None).map(|(text, _)| text)
}

/// Keep our own view as baseline. Concurrent edits on disk must remain external
/// on the next save too. Install this source only after a successful write.
pub fn prepare_save(
    project: &Project,
    current: Option<&str>,
) -> Result<(String, std::sync::Arc<Source>), String> {
    let mut ours = document(project, "")?;
    let local;
    let mut merged = None;
    if let Some(s) = &project.source_ifcx {
        if let Some(latest) = current.filter(|t| *t != s.original) {
            merged = Some(
                ifcx_save::save_onto(latest, &s.original, &s.baseline, &ours, &[KEY])
                    .map_err(|e| e.to_string())?,
            );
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
    Ok((
        merged.unwrap_or_else(|| local.clone()),
        std::sync::Arc::new(Source {
            original: local,
            baseline: ours,
        }),
    ))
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
        let fresh = document(&reopened, "").unwrap();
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
        let (both, _) = prepare_save(&p, Some(&disk)).unwrap();
        let result = read(&both, false).unwrap();
        assert_eq!(result.kozijnen.len(), 1);
        assert_eq!(result.project_info.name, "Local");

        let disk = text.replacen(
            "\"data\":[",
            r#""data":[{"path":"wall","attributes":{"a":1}},{"path":"wall","attributes":{"b":2}},"#,
            1,
        );
        p.project_info.name = "Local".into();
        let (saved, next) = prepare_save(&p, Some(&disk)).unwrap();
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
        assert!(conflict.contains(KEY), "{conflict}");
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
