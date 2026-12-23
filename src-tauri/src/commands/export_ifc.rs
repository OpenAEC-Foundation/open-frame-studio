use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn export_ifc(
    state: State<'_, AppState>,
    id: String,
    output_path: String,
    lod: Option<String>,
) -> Result<String, String> {
    let kozijn = {
        let project = state.project.lock().map_err(|e| e.to_string())?;
        let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
        project
            .kozijnen
            .iter()
            .find(|k| k.id == id)
            .ok_or("Kozijn niet gevonden")?
            .clone()
    };

    let lod_level = parse_lod(lod.as_deref());

    ofs_core::export::ifc::generate_ifc_with_lod(&kozijn, &output_path, lod_level)?;

    Ok(output_path)
}

#[tauri::command]
pub async fn export_ifc_project(
    ids: Option<Vec<String>>,
    state: State<'_, AppState>,
    output_path: String,
    lod: Option<String>,
) -> Result<String, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?.clone();
    if let Some(selected) = ids {
        project
            .kozijnen
            .retain(|k| selected.contains(&k.id.to_string()));
        if project.kozijnen.is_empty() || project.kozijnen.len() != selected.len() {
            return Err("IFC-selectie is gewijzigd".into());
        }
        project.combinations.clear();
    }
    ofs_core::export::ifc::generate_project_ifc_with_lod(
        &project,
        &output_path,
        parse_lod(lod.as_deref()),
    )?;
    Ok(output_path)
}

#[tauri::command]
pub async fn export_ifc_library(
    state: State<'_, AppState>,
    output_path: String,
) -> Result<String, String> {
    let project = state.project.lock().map_err(|e| e.to_string())?.clone();
    ofs_core::export::ifc::generate_ifc_type_library(&project, &output_path)?;
    Ok(output_path)
}

#[tauri::command]
pub async fn export_ifc_parts_project(
    ids: Option<Vec<String>>,
    state: State<'_, AppState>,
    output_path: String,
) -> Result<String, String> {
    let project = state.project.lock().map_err(|e| e.to_string())?.clone();
    let mut project=project;
    if let Some(selected)=ids {
        project.kozijnen.retain(|k|selected.contains(&k.id.to_string()));
        if project.kozijnen.len()!=selected.len(){return Err("IFC-selectie is gewijzigd".into())}
        project.combinations.clear();project.vliesgevels.clear();
    }
    if project.kozijnen.iter().any(|k|k.studio["ifcSource"].as_str().is_some_and(|s|s.eq_ignore_ascii_case(&output_path))){return Err("Kies een nieuw bestand voor het kozijnmodel".into())}
    ofs_core::export::ifc::generate_ifc_parts_project(&project, &output_path)?;
    Ok(output_path)
}

/// The project as IFCX. Returns the version of the shared schema in the file.
#[tauri::command]
pub async fn export_ifcx(state: State<'_, AppState>, output_path: String) -> Result<String, String> {
    let project = state.project.lock().map_err(|e| e.to_string())?.clone();
    let current = state.project_path.lock().map_err(|e| e.to_string())?.clone();
    if super::project::same_file(current.as_deref(), &output_path) {
        if let Some(s) = ofs_core::export::ifcx::shapeless(&project)?.first() {
            return Err(s.to_string());
        }
        super::project::save_project(state, output_path)?;
    } else {
        ofs_core::export::ifcx::generate_ifcx(&project, &output_path)?;
    }
    Ok(ofs_core::export::ifcx::SCHEMA_VERSION.into())
}

#[tauri::command]
pub async fn export_manufacturer_handoff(
    state: State<'_, AppState>,
    output_dir: String,
) -> Result<String, String> {
    let project = state.project.lock().map_err(|e| e.to_string())?.clone();
    let path = ofs_core::export::manufacturer_handoff::generate_manufacturer_handoff(
        &project,
        std::path::Path::new(&output_dir),
    )?;
    Ok(path.to_string_lossy().into_owned())
}

fn parse_lod(lod: Option<&str>) -> ofs_core::export::ifc::LodLevel {
    match lod {
        Some("200") => ofs_core::export::ifc::LodLevel::Lod200,
        Some("300") => ofs_core::export::ifc::LodLevel::Lod300,
        Some("400") => ofs_core::export::ifc::LodLevel::Lod400,
        // Unknown or absent LOD: fall back to the default level.
        _ => ofs_core::export::ifc::LodLevel::Lod300,
    }
}

#[tauri::command]
pub async fn return_ifc_model(
    state: State<'_, AppState>,
    ids: Vec<String>,
    source_path: String,
    output_path: String,
) -> Result<usize, String> {
    let frames: Vec<_> = state.project.lock().map_err(|e| e.to_string())?
        .kozijnen.iter().filter(|k| ids.contains(&k.id.to_string())).cloned().collect();
    if frames.is_empty() || frames.len() != ids.len() {
        return Err("IFC-selectie is gewijzigd".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        ofs_core::import::ifc_import::return_ifc_model(&source_path, &output_path, &frames)?;
        Ok(frames.len())
    }).await.map_err(|e| e.to_string())?
}
