use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn export_kozijnstaat(
    state: State<'_, AppState>,
    output_path: String,
    format: String,
) -> Result<String, String> {
    let project = {
        let project = state.project.lock().map_err(|e| e.to_string())?;
        project.clone()
    };

    match format.as_str() {
        "xlsx" => {
            ofs_core::export::xlsx::generate_kozijnstaat_xlsx(&project, &output_path)?;
        }
        _ => {
            ofs_core::export::pdf::generate_kozijnstaat_pdf(&project, &output_path)?;
        }
    }

    Ok(output_path)
}

#[tauri::command]
pub async fn export_quotation_pdf(
    state: State<'_, AppState>,
    output_path: String,
    price_table_json: Option<String>,
) -> Result<String, String> {
    let project = {
        let project = state.project.lock().map_err(|e| e.to_string())?;
        project.clone()
    };

    // Every mark with its quantity, at the rates that apply: those handed
    // along, else the project's own, else the standard ones.
    let price_table =
        ofs_core::calculation::PriceTable::for_project(&project, price_table_json.as_deref())?;
    let lines = ofs_core::export::pdf_quotation::quotation_lines(&project, &price_table);
    let quotation_price = ofs_core::export::pdf_quotation::quotation_price(&project, &lines);

    // The company is the manufacturer the project declares, when it does.
    let declared = project.declaration.clone().unwrap_or_default();
    let company = ofs_core::export::pdf_quotation::CompanyInfo {
        name: if declared.manufacturer.trim().is_empty() { "Open Frame Studio".into() } else { declared.manufacturer },
        address: declared.address,
        phone: String::new(),
        email: String::new(),
        kvk: String::new(),
        btw_id: String::new(),
    };
    let terms = "Geldigheid: 30 dagen na offertedatum.\n\
        Levering conform KVT-richtlijnen.\n\
        De bedragen per regel zijn exclusief btw.";

    let bytes = ofs_core::export::pdf_quotation::generate_quotation_pdf(
        &project,
        &company,
        &lines,
        &quotation_price,
        &chrono::Local::now().format("%d-%m-%Y").to_string(),
        terms,
    )?;
    std::fs::write(&output_path, bytes).map_err(|e| e.to_string())?;

    Ok(output_path)
}
