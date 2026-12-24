use crate::state::AppState;
use ofs_core::vliesgevel::edit::{self, FacadeEdit};
use ofs_core::vliesgevel::geometry::{compute_vliesgevel_2d, VliesgevelGeometry2D};
use ofs_core::vliesgevel::production::{compute_vliesgevel_production, VliesgevelProductionData};
use ofs_core::vliesgevel::Vliesgevel;
use tauri::State;

#[tauri::command]
pub fn create_vliesgevel_from_template(
    state: State<'_, AppState>,
    template: String,
    width: f64,
    height: f64,
) -> Result<Vliesgevel, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    edit::create(&mut project, &template, width, height)
}

#[tauri::command]
pub fn get_vliesgevel(state: State<'_, AppState>, id: String) -> Result<Vliesgevel, String> {
    let project = state.project.lock().map_err(|e| e.to_string())?;
    edit::find(&project, &id).cloned()
}

#[tauri::command]
pub fn get_all_vliesgevels(state: State<'_, AppState>) -> Result<Vec<Vliesgevel>, String> {
    let project = state.project.lock().map_err(|e| e.to_string())?;
    Ok(project.vliesgevels.clone())
}

#[tauri::command]
pub fn edit_vliesgevel(state: State<'_, AppState>, id: String, edit: FacadeEdit) -> Result<Vliesgevel, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    edit::edit(&mut project, &id, edit)
}

/// Put an earlier state back (undo and redo).
#[tauri::command]
pub fn restore_vliesgevel(state: State<'_, AppState>, json: String) -> Result<(), String> {
    let earlier = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    edit::restore(&mut project, earlier)
}

#[tauri::command]
pub fn get_vliesgevel_geometry(state: State<'_, AppState>, id: String) -> Result<VliesgevelGeometry2D, String> {
    let project = state.project.lock().map_err(|e| e.to_string())?;
    edit::find(&project, &id).map(compute_vliesgevel_2d)
}

#[tauri::command]
pub fn get_vliesgevel_production(state: State<'_, AppState>, id: String) -> Result<VliesgevelProductionData, String> {
    let project = state.project.lock().map_err(|e| e.to_string())?;
    edit::find(&project, &id).map(compute_vliesgevel_production)
}

#[tauri::command]
pub fn remove_vliesgevel(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    edit::remove(&mut project, &id)
}
