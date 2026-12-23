use crate::state::AppState;
use ofs_core::kozijn::Project;
use std::io::Write;
use std::path::{Path, PathBuf};
use tauri::State;

/// Set by the container launcher, which validates and resolves OPENAEC_OPEN
/// inside its mounted workspace before starting the application.
#[tauri::command]
pub fn get_container_startup() -> Option<serde_json::Value> {
    (std::env::var("OPENAEC_FRAME_CONTAINER").as_deref() == Ok("1")).then(|| {
        serde_json::json!({
            "workspace": "/openaec",
            "project": std::env::var("OPENAEC_OPEN").ok().filter(|value| !value.is_empty()),
        })
    })
}

#[tauri::command]
pub async fn new_project(
    state: State<'_, AppState>,
    name: String,
    number: String,
) -> Result<Project, String> {
    let project = Project::new(&name, &number);
    let mut current = state.project.lock().map_err(|e| e.to_string())?;
    *current = project.clone();
    let mut path = state.project_path.lock().map_err(|e| e.to_string())?;
    *path = None;
    Ok(project)
}

#[tauri::command]
pub fn update_workshop(state: State<'_, AppState>, project_id: String, payload: String) -> Result<(), String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    project.update_workshop(&project_id, &payload)
}

#[tauri::command]
pub fn get_project(state: State<'_, AppState>) -> Result<Project, String> {
    let project = state.project.lock().map_err(|e| e.to_string())?;
    Ok(project.clone())
}

#[tauri::command]
pub fn open_project(state: State<'_, AppState>, file_path: String) -> Result<Project, String> {
    let contents = std::fs::read_to_string(&file_path).map_err(|e| e.to_string())?;
    let project: Project = ofs_core::project_file::read(&contents, file_path.to_lowercase().ends_with(".ofs"))?;
    let mut current = state.project.lock().map_err(|e| e.to_string())?;
    *current = project.clone();
    let mut path = state.project_path.lock().map_err(|e| e.to_string())?;
    *path = file_path.to_lowercase().ends_with(".ifcx").then_some(file_path);
    Ok(project)
}

#[tauri::command]
pub fn convert_project_ifcx(json: String) -> Result<String, String> {
    let project = ofs_core::project_file::read(&json, true)?;
    ofs_core::project_file::write(&project)
}

#[tauri::command]
pub fn save_project_ifcx(state: State<'_, AppState>) -> Result<String, String> {
    let project = state.project.lock().map_err(|e| e.to_string())?;
    ofs_core::project_file::write(&project)
}

#[tauri::command]
pub fn save_project(state: State<'_, AppState>, file_path: String) -> Result<ofs_core::project_file::Others, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    if !file_path.to_lowercase().ends_with(".ifcx") {
        return Err("Sla het project op als .ifcx".into());
    }
    let mut path = state.project_path.lock().map_err(|e| e.to_string())?;
    let latest = if same_file(path.as_deref(), &file_path) {
        match std::fs::read_to_string(&file_path) {
            Ok(text) => Some(text),
            // moved or removed since: then this is a new file again
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(format!("Project opnieuw lezen mislukt: {e}")),
        }
    } else {
        None
    };
    let saved = ofs_core::project_file::prepare_save(&project, latest.as_deref())?;
    write_project_file(Path::new(&file_path), saved.text.as_bytes())?;
    project.source_ifcx = Some(saved.source);
    *path = Some(file_path);
    Ok(saved.others)
}

/// What is in the project file without a shape, with the reason.
#[tauri::command]
pub fn get_shapeless(state: State<'_, AppState>) -> Result<Vec<ofs_core::export::ifcx::Shapeless>, String> {
    let project = state.project.lock().map_err(|e| e.to_string())?.clone();
    ofs_core::export::ifcx::shapeless(&project)
}

pub(super) fn same_file(open: Option<&str>, target: &str) -> bool {
    open.is_some_and(|path| path == target || matches!(
        (std::fs::canonicalize(path), std::fs::canonicalize(target)),
        (Ok(a), Ok(b)) if a == b
    ))
}

/// Write beside the target, then replace it. A failed write leaves the
/// previously saved .ifcx file intact instead of truncating it first.
pub(crate) fn write_project_file(path: &Path, contents: &[u8]) -> Result<(), String> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    if path.file_name().is_none() || !parent.is_dir() {
        return Err("Kies een geldig projectpad in een bestaande map".into());
    }
    let staging: PathBuf = parent.join(format!(".ofs-save-{}.tmp", uuid::Uuid::new_v4()));
    let result = (|| -> std::io::Result<()> {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&staging)?;
        file.write_all(contents)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&staging, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&staging);
    }
    result.map_err(|e| format!("Project opslaan mislukt: {e}"))
}

#[cfg(test)]
mod tests {
    use super::write_project_file;

    #[test]
    fn replaces_existing_project_and_cleans_failed_staging() {
        let dir = std::env::temp_dir().join(format!("ofs-save-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        let project = dir.join("project.ofs");
        std::fs::write(&project, b"old").unwrap();

        write_project_file(&project, b"new").unwrap();
        assert_eq!(std::fs::read(&project).unwrap(), b"new");

        let occupied_target = dir.join("occupied.ofs");
        std::fs::create_dir(&occupied_target).unwrap();
        assert!(write_project_file(&occupied_target, b"should fail").is_err());
        assert!(occupied_target.is_dir());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);

        std::fs::remove_file(&project).unwrap();
        std::fs::remove_dir(&occupied_target).unwrap();
        std::fs::remove_dir(&dir).unwrap();
    }
}
