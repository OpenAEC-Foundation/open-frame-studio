#[tauri::command]
pub async fn import_ifc_file(file_path: String) -> Result<String, String> {
    let result = ofs_core::import::ifc_import::parse_ifc_file(&file_path)?;
    serde_json::to_string(&result).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn restore_own_ifc_project(
    state: tauri::State<'_, crate::state::AppState>,
    file_path: String,
) -> Result<ofs_core::kozijn::Project, String> {
    let restored = ofs_core::import::ifc_import::reconstruct_own_parts_project_file(&file_path)?;
    let mut current = state.project.lock().map_err(|e| e.to_string())?;
    let mut path = state.project_path.lock().map_err(|e| e.to_string())?;
    if !current.kozijnen.is_empty()
        || !current.vliesgevels.is_empty()
        || !current.combinations.is_empty()
        || !current.custom_profiles.is_empty()
        || !current.custom_sjablonen.is_empty()
        || path.is_some()
    {
        return Err(
            "Maak eerst een nieuw leeg project om een IFC-basisproject te herstellen".into(),
        );
    }
    *current = restored.clone();
    *path = None;
    Ok(restored)
}

#[tauri::command]
pub async fn add_ifc_frames(
    state: tauri::State<'_, crate::state::AppState>,
    file_path: String,
    selection: Vec<(String, i8)>,
    measures: Option<std::collections::HashMap<String, ofs_core::ifc_marks::Measure>>,
) -> Result<String, String> {
    if selection.is_empty() || selection.len() > 2000 {
        return Err("Selecteer 1 tot 2000 kozijnen".into());
    }
    let parsed = ofs_core::import::ifc_import::parse_ifc_file(&file_path)?;
    let by_id: std::collections::HashMap<_, _> = parsed
        .candidates
        .iter()
        .map(|c| (c.guid.as_str(), c))
        .collect();
    if by_id.len() != parsed.candidates.len() {
        return Err("Dubbele GlobalId in IFC-bron".into());
    }
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    ofs_core::ifc_marks::import(
        &mut project,
        &parsed.candidates,
        &selection,
        &measures.unwrap_or_default(),
        &file_path,
    )
    .map(|id| id.to_string())
}

/// The openings, windows and doors in IFCX files that together form one model.
#[tauri::command]
pub async fn import_ifcx_files(file_paths: Vec<String>) -> Result<ofs_core::import::ifcx::IfcxImport, String> {
    ofs_core::import::ifcx::read_files(&file_paths)
}

#[tauri::command]
pub async fn add_ifcx_frames(
    state: tauri::State<'_, crate::state::AppState>,
    file_paths: Vec<String>,
    selection: Vec<(String, i8)>,
    measures: std::collections::HashMap<String, ofs_core::ifc_marks::Measure>,
    curtain_walls: Option<Vec<String>>,
) -> Result<ofs_core::import::ifcx_facade::Added, String> {
    let walls = curtain_walls.unwrap_or_default();
    if !(1..=2000).contains(&(selection.len() + walls.len())) {
        return Err("Selecteer 1 tot 2000 kozijnen of vliesgevels".into());
    }
    if selection.iter().any(|(guid, _)| !measures.contains_key(guid)) {
        return Err("Een maat ontbreekt; open het bestand opnieuw".into());
    }
    let found = ofs_core::import::ifcx::read_files(&file_paths)?;
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    ofs_core::import::ifcx_facade::add(&mut project, &found, &selection, &measures, &walls, &file_paths.join("; "))
}

#[tauri::command]
pub fn detach_ifc_frame(
    state: tauri::State<'_, crate::state::AppState>,
    id: uuid::Uuid,
    which: uuid::Uuid,
    mark: String,
) -> Result<String, String> {
    let mut p = state.project.lock().map_err(|e| e.to_string())?;
    ofs_core::ifc_marks::detach(&mut p, id, which, &mark).map(|id| id.to_string())
}
