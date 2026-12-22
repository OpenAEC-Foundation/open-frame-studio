//! Editable IFCX project layer, independent of the optional geometry export.
use crate::kozijn::Project;
use serde::Deserialize;
use serde_json::{json, value::RawValue, Value};

const KEY: &str = "openaec::frame::project";

#[derive(Debug)]
pub struct Source {
    original: String,
    start: usize,
    end: usize,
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
        .filter_map(|n| n.attributes.get(KEY))
        .collect();
    let [raw] = records.as_slice() else {
        return Err("Verwacht één bewerkbaar Frame-project".into());
    };
    let body = raw.get();
    let start = body.as_ptr() as usize - text.as_ptr() as usize;
    let mut project: Project = serde_json::from_str(body).map_err(parse)?;
    project.source_ifcx = Some(std::sync::Arc::new(Source {
        original: text.into(),
        start,
        end: start + body.len(),
        baseline: serde_json::to_value(&project).map_err(parse)?,
    }));
    Ok(project)
}

pub fn write(project: &Project) -> Result<String, String> {
    let value = serde_json::to_value(project).map_err(|e| e.to_string())?;
    if let Some(source) = &project.source_ifcx {
        if source.baseline == value {
            return Ok(source.original.clone());
        }
        let mut result = source.original.clone();
        result.replace_range(source.start..source.end, &value.to_string());
        return Ok(result);
    }
    Ok(json!({
        "header":{"id":format!("urn:uuid:{}",project.id),"ifcxVersion":"ifcx_alpha","dataVersion":"1.0.0","author":"Open Frame Studio"},
        "imports":[{"uri":"https://github.com/OpenAEC-Foundation/ifcx-schema/releases/download/v2026.52.0/openaec.ifcx"}],
        "schemas":{(KEY):{"value":{"dataType":"Object"}}},
        "data":[{"path":project.id,"attributes":{(KEY):value}}]
    }).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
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
