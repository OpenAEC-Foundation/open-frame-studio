//! One editable project and its derived IFCX geometry in a single spatial tree.
use crate::export::{ifc, ifcx};
use crate::kozijn::Project;
use serde::Deserialize;
use serde_json::{json, value::RawValue, Value};
use std::collections::{BTreeMap, BTreeSet};

const KEY: &str = "openaec::frame::project";

#[derive(Debug)]
pub struct Source {
    original: String,
    prototype_path: Option<String>,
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
        return Err("Verwacht één bewerkbaar Frame-project".into());
    };
    let mut project: Project = serde_json::from_str(raw.get()).map_err(parse)?;
    let root = ifc::spatial_ids(&project.id)[0].to_string();
    let prototype_path = (*path != &root).then(|| (*path).clone());
    project.source_ifcx = Some(std::sync::Arc::new(Source {
        original: text.into(),
        prototype_path,
        baseline: serde_json::to_value(&project).map_err(parse)?,
    }));
    Ok(project)
}

pub(crate) fn document(project: &Project, timestamp: &str) -> Result<Value, String> {
    let mut doc = ifcx::document(project, timestamp)?;
    let id = ifc::spatial_ids(&project.id)[0].to_string();
    let root = doc["data"]
        .as_array_mut()
        .and_then(|nodes| nodes.iter_mut().find(|n| n["path"] == id))
        .ok_or("IFCX-project ontbreekt")?;
    root["attributes"][KEY] = serde_json::to_value(project).map_err(|e| e.to_string())?;
    doc["schemas"][KEY] = json!({"value":{"dataType":"Object"}});
    Ok(doc)
}

type Fields<'a> = BTreeMap<String, &'a RawValue>;

/// Keep untouched values as slices of the input, including foreign decimals.
fn patch(raw: &RawValue, before: &Value, after: &Value) -> Result<String, String> {
    if before == after {
        return Ok(raw.get().to_owned());
    }
    if let (Some(old), Some(new)) = (before.as_object(), after.as_object()) {
        let fields: Fields = serde_json::from_str(raw.get()).map_err(|e| e.to_string())?;
        let mut out = BTreeMap::new();
        for (key, saved) in fields {
            let text = match (old.get(&key), new.get(&key)) {
                (Some(a), Some(b)) => patch(saved, a, b)?,
                (Some(_), None) => continue,
                (None, None) => saved.get().to_owned(),
                (None, Some(_)) => {
                    return Err(format!("Onbekend veld zou worden overschreven: {key}"))
                }
            };
            out.insert(key, text);
        }
        for (key, value) in new {
            if !out.contains_key(key) && old.get(key) != Some(value) {
                out.insert(key.clone(), value.to_string());
            }
        }
        return Ok(object_text(out));
    }
    // Match editable objects (e.g. frames) by stable ID, including after reordering.
    // Numeric buffers such as mesh points are regenerated as a whole.
    if let (Some(old), Some(new)) = (before.as_array(), after.as_array()) {
        if old.iter().chain(new).any(Value::is_object) {
            let saved: Vec<&RawValue> =
                serde_json::from_str(raw.get()).map_err(|e| e.to_string())?;
            if saved.len() != old.len() {
                return Err("De oorspronkelijke lijst wijkt af van het project".into());
            }
            let mut rows = Vec::new();
            for (index, item) in new.iter().enumerate() {
                let prior = match item.get("id") {
                    Some(id) => old.iter().position(|v| v.get("id") == Some(id)),
                    None => old
                        .get(index)
                        .filter(|v| v.get("id").is_none())
                        .map(|_| index),
                };
                rows.push(match prior {
                    Some(i) => patch(saved[i], &old[i], item)?,
                    None => item.to_string(),
                });
            }
            return Ok(format!("[{}]", rows.join(",")));
        }
    }
    Ok(after.to_string())
}

fn object_text(fields: BTreeMap<String, String>) -> String {
    format!(
        "{{{}}}",
        fields
            .into_iter()
            .map(|(key, value)| format!("{}:{value}", json!(key)))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn by_path(doc: &Value) -> BTreeMap<&str, &Value> {
    doc["data"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|n| (n["path"].as_str().unwrap(), n))
        .collect()
}

fn merge(source: &Source, current: &Value) -> Result<String, String> {
    let err = |e: serde_json::Error| e.to_string();
    let saved: Fields = serde_json::from_str(&source.original).map_err(err)?;
    let original: Vec<&RawValue> = serde_json::from_str(saved["data"].get()).map_err(err)?;
    let prior: Project = serde_json::from_value(source.baseline.clone()).map_err(err)?;
    let base = if source.prototype_path.is_none() {
        document(&prior, "")?
    } else {
        // The prototype wrote one project node without spatial or geometry nodes.
        json!({"data":[{"path":source.prototype_path,"attributes":{(KEY):source.baseline}}],"schemas":{(KEY):{"value":{"dataType":"Object"}}}})
    };
    let old = by_path(&base);
    let mut pending = by_path(current);
    let mut nodes = Vec::new();
    let mut seen = BTreeSet::new();
    for raw in original {
        let node: Node = serde_json::from_str(raw.get()).map_err(err)?;
        let path = node.path.as_str();
        if !seen.insert(node.path.clone()) {
            return Err(format!("Dubbel IFCX-pad: {path}"));
        }
        match (old.get(path), pending.remove(path)) {
            (Some(a), Some(b)) => nodes.push(patch(raw, a, b)?),
            (None, None) => nodes.push(raw.get().to_owned()),
            (None, Some(_)) => return Err(format!("IFCX-pad al bezet: {path}")),
            (Some(a), None) => {
                if node
                    .attributes
                    .keys()
                    .any(|k| a["attributes"].get(k).is_none())
                {
                    return Err(format!("Verwijderen zou externe gegevens wissen: {path}"));
                }
            }
        }
    }
    nodes.extend(pending.values().map(|v| v.to_string()));
    let mut extra = BTreeMap::new();
    for (name, raw) in &saved {
        if !matches!(name.as_str(), "header" | "imports" | "schemas" | "data") {
            extra.insert(name.clone(), raw.get().to_string());
        }
    }
    let imports: Vec<&RawValue> = serde_json::from_str(saved["imports"].get()).map_err(err)?;
    let mut refs = vec![current["imports"][0].to_string()];
    for item in imports {
        let value: Value = serde_json::from_str(item.get()).map_err(err)?;
        let uri = value["uri"].as_str().unwrap_or_default();
        if uri.starts_with("https://github.com/OpenAEC-Foundation/ifcx-schema/releases/download/")
            && uri.ends_with("/openaec.ifcx")
        {
            if value["uri"] == current["imports"][0]["uri"] {
                refs[0] = item.get().to_owned();
            }
        } else {
            refs.push(item.get().to_owned());
        }
    }
    let schemas = patch(saved["schemas"], &base["schemas"], &current["schemas"])?;
    let mut parts = vec![
        format!("\"header\":{}", saved["header"].get()),
        format!("\"imports\":[{}]", refs.join(",")),
        format!("\"schemas\":{schemas}"),
        format!("\"data\":[{}]", nodes.join(",")),
    ];
    parts.extend(extra.into_iter().map(|(k, v)| format!("{}:{v}", json!(k))));
    Ok(format!("{{{}}}", parts.join(",")))
}

pub fn write(project: &Project) -> Result<String, String> {
    if let Some(source) = &project.source_ifcx {
        if source.prototype_path.is_none()
            && serde_json::to_value(project).map_err(|e| e.to_string())? == source.baseline
        {
            return Ok(source.original.clone());
        }
        return merge(source, &document(project, "")?);
    }
    let doc = document(
        project,
        &chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
    )?;
    Ok(format!(
        "{{{}}}",
        ["header", "imports", "schemas", "data"]
            .map(|key| format!("\"{key}\":{}", doc[key]))
            .join(",")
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
