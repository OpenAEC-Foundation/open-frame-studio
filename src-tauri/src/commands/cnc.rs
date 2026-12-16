use tauri::State;
use crate::state::AppState;

#[tauri::command]
pub fn export_cnc_gcode(
    state: State<'_, AppState>,
    id: String,
    output_dir: String,
) -> Result<Vec<String>, String> {
    let _ = output_dir;
    let project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project.kozijnen.iter().find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    if kozijn.recovered_from_ifc {
        return Err("CNC-export is geblokkeerd voor een IFC-basisproject: systeemprofielen, verbindingen en bewerkingen moeten eerst worden gevalideerd".into());
    }
    if kozijn.hinge_routing.is_some() {
        return Err("CNC-export niet vrijgegeven voor gekoppeld deurbeslag. Controleer de ordermal en machineconfiguratie.".into());
    }
    Err("CNC-export is nog niet vrijgegeven: er is geen gevalideerde producentconfiguratie met profielen, verbindingen, gereedschappen en machineassen".into())
}

#[tauri::command]
pub fn get_cnc_parts(
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<ofs_core::cnc::CncPart>, String> {
    let project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project.kozijnen.iter().find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    if kozijn.recovered_from_ifc {
        return Err("CNC-onderdelen zijn niet gevalideerd voor een IFC-basisproject".into());
    }
    if let Some(h)=ofs_core::geometry::compute_2d_geometry(kozijn).hs_study.filter(|s|s.input.mount.is_some()) {
        return Err(h.issue.unwrap_or_else(|| format!("{}: geen CNC-vrijgave. {}",h.title,h.tooling.hold.join(" "))));
    }
    if ofs_core::dts::selected(kozijn).is_some(){
        return Err("Leveranciersdorpel vereist controle van de actuele boormal en machineconfiguratie. Zie het montageblad.".into());
    }
    Ok(ofs_core::cnc::generate_cnc_parts(kozijn))
}
