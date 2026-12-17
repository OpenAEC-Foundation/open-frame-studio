use ofs_core::{import::ifc_import::return_ifc_model, kozijn::Project};
fn main() -> Result<(), String> {
    let a: Vec<_> = std::env::args().collect();
    if a.len() != 4 {
        return Err("Gebruik: ifc_model_return bron.ifc project.ofs nieuw.ifc".into());
    }
    let p: Project =
        serde_json::from_str(&std::fs::read_to_string(&a[2]).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    return_ifc_model(&a[1], &a[3], &p.kozijnen)
}
