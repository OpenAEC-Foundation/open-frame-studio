use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn export_workshop_drawing(
    state: State<'_, AppState>,
    id: String,
    output_path: String,
    locale: Option<String>,
) -> Result<String, String> {
    let (kozijn, project) = {
        let project = state.project.lock().map_err(|e| e.to_string())?;
        let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
        let kozijn = project
            .kozijnen
            .iter()
            .find(|k| k.id == id)
            .ok_or("Kozijn niet gevonden")?
            .clone();
        (kozijn, project.clone())
    };

    let lang = ofs_core::connection_section::Lang::from_code(locale.as_deref());
    ofs_core::export::pdf::generate_workshop_pdf_in(&kozijn, &project, &output_path, lang)?;

    Ok(output_path)
}
