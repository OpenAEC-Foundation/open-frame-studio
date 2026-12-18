//! Offline roundtrip acceptance. First run writes metadata, second consumes the viewer measurements.
use ofs_core::{
    export::ifc::generate_ifc_parts_project, ifc_marks::*, import::ifc_import::parse_ifc_file,
    kozijn::Project,
};
use std::path::Path;
fn main() -> Result<(), String> {
    let args = std::env::args().collect::<Vec<_>>();
    if args.len() < 3 {
        return Err("ifc_marks bron.ifc werkmap [metingen.json projectnummer [tags...]]".into());
    }
    let dir = Path::new(&args[2]);
    let rows = parse_ifc_file(&args[1])?.candidates;
    let save = |name: &str, s: String| std::fs::write(dir.join(name), s).map_err(|e| e.to_string());
    save("candidates.json", serde_json::to_string(&rows).unwrap())?;
    if args.len() < 4 {
        return Ok(());
    }
    let measures: std::collections::HashMap<String, Measure> =
        serde_json::from_slice(&std::fs::read(&args[3]).map_err(|e| e.to_string())?)
            .map_err(|e| format!("{e}"))?;
    let mut p = Project::new("IFC-retourcontrole", args.get(4).map_or("", String::as_str));
    let sel = rows
        .iter()
        .filter(|c| {
            measures.contains_key(&c.guid) && (args.len() <= 5 || args[5..].contains(&c.tag))
        })
        .map(|c| (c.guid.clone(), 0))
        .collect::<Vec<_>>();
    import(&mut p, &rows, &sel, &measures, &args[1])?;
    for k in &p.kozijnen {
        println!(
            "{} {} x {} rastervakken {} aantal {}",
            k.mark,
            k.frame.outer_width,
            k.frame.outer_height,
            k.cells.len(),
            count(k)
        )
    }
    assert_eq!(expand(&p.kozijnen)?.len(), sel.len());
    save("merken.ofs", serde_json::to_string_pretty(&p).unwrap())?;
    let initial = p.kozijnen.len();
    if let Some(shared) = p.kozijnen.iter_mut().find(|k| count(k) == 3) {
        shared.frame.color_outside = "RAL6009".into();
        assert_eq!(
            expand(&p.kozijnen)?
                .iter()
                .filter(|k| k.frame.color_outside == "RAL6009")
                .count(),
            3
        );
    }
    if let Some(k) = p.kozijnen.iter().find(|k| count(k) > 1) {
        let id = k.id;
        let which = instances(k)?[1].id;
        detach(&mut p, id, which, "Los-01")?;
        p.kozijnen.last_mut().unwrap().frame.color_outside = "RAL3005".into();
        assert_eq!(p.kozijnen.len(), initial + 1);
    }
    assert_eq!(expand(&p.kozijnen)?.len(), sel.len());
    save("gesplitst.ofs", serde_json::to_string_pretty(&p).unwrap())?;
    generate_ifc_parts_project(&p, &dir.join("kozijnen.ifc").to_string_lossy())
}
