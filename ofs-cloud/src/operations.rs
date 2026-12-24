//! The calculations of the app as service operations: the same ofs-core functions as the desktop app and the
//! browser build (ofs-wasm), on a saved project or on frames made from templates.

use ofs_core::kozijn::{Kozijn, Project};
use ofs_core::template::{default_sjabloon, get_sjabloon};
use serde::Deserialize;
use serde_json::{json, Value};

pub const MAX_FRAMES: usize = 200;

pub const TEMPLATES: [(&str, &str); 9] = [
    ("single_turn_tilt", "Draaikiepraam"),
    ("double_turn_tilt", "Dubbel draaikiepraam"),
    ("sliding_door", "Schuifpui"),
    ("front_door", "Voordeur"),
    ("klapraam", "Klapraam"),
    ("hefschuif", "Hefschuifpui"),
    ("pivot", "Taatsraam"),
    ("stolp", "Stolpraam"),
    ("fixed", "Vast kozijn"),
];

/// (name, description, extra input field and its description)
pub const OPERATIONS: [(&str, &str, Option<(&str, &str)>); 11] = [
    ("frames", "The frames of the project with mark, name, sizes, material and number of cells.", None),
    ("project", "The whole project as a .ofs document.", None),
    ("thermal", "The thermal transmittance Uw per frame (EN ISO 10077-1).", None),
    ("energy", "The energy check of the project against a maximum Uw.", Some(("maxUw", "W/m²K, default 1.65"))),
    ("production", "Production data per frame: members, profiles, glass and hardware.", None),
    ("cut_list", "The optimised cut list for the frame members on stock lengths.", Some(("stockLengthMm", "mm, default 5800"))),
    ("plausibility", "An indicative deflection check of the project for a wind pressure.", Some(("windPressurePa", "Pa, default 800"))),
    ("certification", "The CE, SKH/KOMO checks and performance class per frame.", None),
    ("dop", "The declaration of performance per frame.", None),
    ("circularity", "Circularity of the project: materials, recyclability and detachability.", None),
    ("purchase_orders", "Purchase orders per supplier for profiles, glass and hardware.", None),
];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Frame {
    #[serde(default)]
    template: Option<String>,
    width: f64,
    height: f64,
    #[serde(default)]
    mark: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    sjabloon: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Input {
    #[serde(default)]
    project: Option<Value>,
    #[serde(default)]
    kozijnen: Option<Vec<Frame>>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    number: Option<String>,
    #[serde(default)]
    max_uw: Option<f64>,
    #[serde(default)]
    stock_length_mm: Option<f64>,
    #[serde(default)]
    wind_pressure_pa: Option<f64>,
}

/// An error in the input (422) or an unknown operation (404).
#[derive(Debug, PartialEq)]
pub enum Error {
    Input(String),
    Unknown(String),
}

fn frame_from(index: usize, f: &Frame) -> Result<Kozijn, Error> {
    if !(200.0..=12000.0).contains(&f.width) || !(200.0..=6000.0).contains(&f.height) {
        return Err(Error::Input(format!("Frame {}: width 200–12000 mm and height 200–6000 mm.", index + 1)));
    }
    let sj = f.sjabloon.as_deref().map(get_sjabloon).unwrap_or_else(default_sjabloon);
    let (w, h) = (f.width, f.height);
    let mut k = match f.template.as_deref().unwrap_or("fixed") {
        "single_turn_tilt" => ofs_core::grid::template_single_turn_tilt_sj(w, h, &sj),
        "double_turn_tilt" => ofs_core::grid::template_double_turn_tilt_sj(w, h, &sj),
        "sliding_door" => ofs_core::grid::template_sliding_door_sj(w, h, &sj),
        "front_door" => ofs_core::grid::template_front_door_sj(w, h, &sj),
        "klapraam" => ofs_core::grid::template_top_hung_sj(w, h, &sj),
        "hefschuif" => ofs_core::grid::template_lift_slide_sj(w, h, &sj),
        "pivot" => ofs_core::grid::template_pivot_sj(w, h, &sj),
        "stolp" => ofs_core::grid::template_stolp_sj(w, h, &sj),
        "fixed" => Kozijn::new_with_sjabloon("Kozijn", "K01", w, h, &sj),
        other => return Err(Error::Input(format!("Frame {}: unknown template {other}.", index + 1))),
    };
    if let Some(mark) = &f.mark {
        k.mark = mark.chars().take(40).collect();
    }
    if let Some(name) = &f.name {
        k.name = name.chars().take(140).collect();
    }
    Ok(k)
}

/// The project of the input: a saved project, or a new one with the given frames.
pub fn project_from(input: &Input) -> Result<Project, Error> {
    if let Some(project) = &input.project {
        return serde_json::from_value(project.clone()).map_err(|e| Error::Input(format!("Invalid project: {e}")));
    }
    let frames = input
        .kozijnen
        .as_ref()
        .filter(|f| !f.is_empty())
        .ok_or_else(|| Error::Input("Give a saved project in \"project\" or frames in \"kozijnen\".".into()))?;
    if frames.len() > MAX_FRAMES {
        return Err(Error::Input(format!("At most {MAX_FRAMES} frames.")));
    }
    let mut project = Project::new(input.name.as_deref().unwrap_or("API"), input.number.as_deref().unwrap_or(""));
    for (i, f) in frames.iter().enumerate() {
        project.add_kozijn(frame_from(i, f)?);
    }
    Ok(project)
}

fn per_frame(project: &Project, f: impl Fn(&Kozijn) -> Value) -> Value {
    Value::Array(
        project
            .kozijnen
            .iter()
            .map(|k| json!({"id": k.id, "mark": k.mark, "name": k.name, "result": f(k)}))
            .collect(),
    )
}

pub fn list() -> Value {
    let frame_input = json!({
        "type": "object",
        "description": "A saved project (\"project\", the content of a .ofs file) or frames for a new project (\"kozijnen\").",
        "properties": {
            "project": {"type": "object"},
            "kozijnen": {"type": "array", "maxItems": MAX_FRAMES, "items": {"type": "object", "required": ["width", "height"], "properties": {
                "template": {"type": "string", "enum": TEMPLATES.iter().map(|t| t.0).collect::<Vec<_>>()},
                "width": {"type": "number", "description": "mm, 200–12000"},
                "height": {"type": "number", "description": "mm, 200–6000"},
                "mark": {"type": "string"},
                "name": {"type": "string"}
            }}}
        }
    });
    let mut ops = vec![json!({
        "name": "templates",
        "description": "The frame templates for \"kozijnen\".",
        "inputSchema": {"type": "object", "properties": {}}
    })];
    for (name, description, extra) in OPERATIONS {
        let mut schema = frame_input.clone();
        if let Some((field, text)) = extra {
            schema["properties"][field] = json!({"type": "number", "description": text});
        }
        ops.push(json!({"name": name, "description": description, "inputSchema": schema}));
    }
    Value::Array(ops)
}

pub fn run(name: &str, input: &Input) -> Result<Value, Error> {
    if name == "templates" {
        return Ok(json!(TEMPLATES.iter().map(|(id, label)| json!({"id": id, "label": label})).collect::<Vec<_>>()));
    }
    if !OPERATIONS.iter().any(|op| op.0 == name) {
        return Err(Error::Unknown(name.into()));
    }
    let p = project_from(input)?;
    let profiles = &p.custom_profiles;
    Ok(match name {
        "frames" => json!(p
            .kozijnen
            .iter()
            .map(|k| json!({"id": k.id, "mark": k.mark, "name": k.name, "widthMm": k.frame.outer_width, "heightMm": k.frame.outer_height, "material": k.frame.material, "cells": k.cells.len()}))
            .collect::<Vec<_>>()),
        "project" => json!(p),
        "thermal" => per_frame(&p, |k| json!(ofs_core::thermal::calculate_uw(k, &p.custom_profiles))),
        "energy" => json!(ofs_core::energy::calculate_project_energy(&p, profiles, input.max_uw.unwrap_or(1.65))),
        "production" => per_frame(&p, |k| json!(ofs_core::production::compute_production_data(k))),
        "cut_list" => json!(ofs_core::optimization::optimize_frame_cuts(&p.kozijnen, input.stock_length_mm.unwrap_or(5800.0))),
        "plausibility" => json!(ofs_core::plausibility::calculate_project_plausibility(&p, input.wind_pressure_pa.unwrap_or(800.0))),
        "certification" => per_frame(&p, |k| {
            json!({
                "ceMarking": ofs_core::certification::check_ce_marking(k, profiles),
                "skhKomo": ofs_core::certification::check_skh_komo(k),
                "performanceClass": ofs_core::performance_class::classify_performance(k, profiles),
            })
        }),
        "dop" => per_frame(&p, |k| json!(ofs_core::dop::generate_dop(k, profiles, p.declaration.as_ref()))),
        "circularity" => json!(ofs_core::circularity::calculate_project_circularity(&p)),
        "purchase_orders" => json!(ofs_core::purchase_order::generate_purchase_orders(&p)),
        _ => unreachable!(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frames(json: Value) -> Input {
        serde_json::from_value(json).unwrap()
    }

    #[test]
    fn thermal_for_frames_from_templates() {
        let input = frames(json!({"kozijnen": [{"template": "double_turn_tilt", "width": 1800, "height": 1400, "mark": "K01"}]}));
        let result = run("thermal", &input).unwrap();
        assert_eq!(result[0]["mark"], "K01");
        assert!(result[0]["result"]["uwValue"].as_f64().unwrap() > 0.0);
    }

    #[test]
    fn a_saved_project_round_trips() {
        let saved = run("project", &frames(json!({"kozijnen": [{"width": 1200, "height": 1500}, {"template": "front_door", "width": 1100, "height": 2400}]}))).unwrap();
        let again = run("frames", &frames(json!({"project": saved}))).unwrap();
        assert_eq!(again.as_array().unwrap().len(), 2);
    }

    #[test]
    fn every_operation_runs() {
        let input = frames(json!({"kozijnen": [{"template": "single_turn_tilt", "width": 900, "height": 1400}]}));
        for (name, _, _) in OPERATIONS {
            assert!(run(name, &input).is_ok(), "{name}");
        }
        assert_eq!(list().as_array().unwrap().len(), OPERATIONS.len() + 1);
    }

    #[test]
    fn rejects_bad_input() {
        assert!(matches!(run("frames", &frames(json!({"kozijnen": [{"width": 10, "height": 1500}]}))), Err(Error::Input(_))));
        assert!(matches!(run("frames", &frames(json!({"kozijnen": [{"template": "x", "width": 900, "height": 900}]}))), Err(Error::Input(_))));
        assert!(matches!(run("frames", &Input::default()), Err(Error::Input(_))));
        assert_eq!(run("nope", &Input::default()), Err(Error::Unknown("nope".into())));
    }
}
