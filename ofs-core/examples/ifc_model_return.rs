use ofs_core::{import::ifc_import::return_ifc_model, kozijn::Project};
fn main() -> Result<(), String> {
    let a: Vec<_> = std::env::args().collect();
    if a.len() != 4 {
        return Err("Gebruik: ifc_model_return bron.ifc project.ofs|project.ifcx nieuw.ifc".into());
    }
    let text = std::fs::read_to_string(&a[2]).map_err(|e| e.to_string())?;
    let p: Project = ofs_core::project_file::read(&text, a[2].to_lowercase().ends_with(".ofs"))?;
    return_ifc_model(&a[1], &a[3], &p.kozijnen)
}
