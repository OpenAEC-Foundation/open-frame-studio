use tauri::State;
use crate::state::AppState;
use ofs_core::dop::{generate_dop, DeclarationOfPerformance};

#[tauri::command]
pub fn generate_dop_for_kozijn(
    state: State<'_, AppState>,
    id: String,
) -> Result<DeclarationOfPerformance, String> {
    let project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    let profiles = &project.custom_profiles;
    Ok(generate_dop(kozijn, profiles, project.declaration.as_ref()))
}

/// What the maker declares for the project; without it the DoP says NPD.
#[tauri::command]
pub fn set_project_declaration(state: State<'_, AppState>, json: Option<String>) -> Result<(), String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    project.set_declaration(json.as_deref())
}

#[tauri::command]
pub fn get_project_declaration(state: State<'_, AppState>) -> Result<Option<ofs_core::dop::Declaration>, String> {
    Ok(state.project.lock().map_err(|e| e.to_string())?.declaration.clone())
}
