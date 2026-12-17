#[tauri::command]
pub fn import_ifc_file(file_path: String) -> Result<String, String> {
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
pub fn add_ifc_frames(
    state: tauri::State<'_, crate::state::AppState>,
    file_path: String,
    selection: Vec<(String, i8)>,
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
    let mut ids: std::collections::HashSet<_> = project.kozijnen.iter().map(|k| k.id).collect();
    let mut frames = Vec::new();
    for (guid, order) in selection {
        let k = by_id
            .get(guid.as_str())
            .ok_or("Selectie ontbreekt in IFC")?
            .to_kozijn(order)?;
        if !ids.insert(k.id) {
            return Err("Dubbel GlobalId. Deze selectie bevat een bestaand kozijn.".into());
        }
        frames.push(k);
    }
    let first = frames[0].id.to_string();
    for k in frames {
        project.add_new_kozijn(k);
    }
    Ok(first)
}
