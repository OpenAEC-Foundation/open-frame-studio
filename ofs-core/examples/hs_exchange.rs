//! Export coordination geometry and HS review properties, without machining solids.
#[cfg(feature = "export")]
fn main() -> Result<(), String> {
    use ofs_core::{
        export::ifc::{generate_project_ifc_with_lod, LodLevel},
        kozijn::Project,
    };
    let mut args = std::env::args().skip(1);
    let path = args.next().ok_or("Geef een OFS-project op.")?;
    let out = args.next().ok_or("Geef een IFC-uitvoerpad op.")?;
    if std::path::Path::new(&out).exists() {
        return Err("Uitvoer bestaat al.".into());
    }
    let project: Project = serde_json::from_slice(&std::fs::read(path).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    generate_project_ifc_with_lod(&project, &out, LodLevel::Lod200)
}
#[cfg(not(feature = "export"))]
fn main() {
    panic!("export feature required")
}
