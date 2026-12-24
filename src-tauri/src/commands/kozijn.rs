use crate::state::AppState;
use ofs_core::geometry::{compute_2d_geometry, KozijnGeometry2D};
use ofs_core::grid;
use ofs_core::hardware::{HardwareSet, SecurityClass};
use ofs_core::kozijn::{FrameOrnament, FrameShape, Glazing, Kozijn, OpeningDirection, PanelType, ShapeType};
use ofs_core::profile::ProfileRef;
use ofs_core::template::{self, KozijnSjabloon};
use ofs_core::thermal;
use tauri::State;

#[tauri::command]
pub fn create_kozijn(
    state: State<'_, AppState>,
    name: String,
    mark: String,
    width: f64,
    height: f64,
) -> Result<Kozijn, String> {
    let kozijn = Kozijn::new(&name, &mark, width, height);
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    Ok(project.add_new_kozijn(kozijn))
}

#[tauri::command]
pub fn create_kozijn_from_template(
    state: State<'_, AppState>,
    template: String,
    width: f64,
    height: f64,
    sjabloon_id: Option<String>,
    use_profile_set: Option<bool>,
) -> Result<Kozijn, String> {
    let sj = {
        let project = state.project.lock().map_err(|e| e.to_string())?;
        sjabloon_id
            .map(|id| resolve_sjabloon(&project, &id, None).unwrap_or_else(|_| template::get_sjabloon(&id)))
            .unwrap_or_else(template::default_sjabloon)
    };

    let kozijn = match template.as_str() {
        "single_turn_tilt" => grid::template_single_turn_tilt_sj(width, height, &sj),
        "double_turn_tilt" => grid::template_double_turn_tilt_sj(width, height, &sj),
        "sliding_door" => grid::template_sliding_door_sj(width, height, &sj),
        "front_door" => grid::template_front_door_sj(width, height, &sj),
        "klapraam" => grid::template_top_hung_sj(width, height, &sj),
        "hefschuif" => grid::template_lift_slide_sj(width, height, &sj),
        "pivot" => grid::template_pivot_sj(width, height, &sj),
        "stolp" => grid::template_stolp_sj(width, height, &sj),
        _ => Kozijn::new_with_sjabloon("Kozijn", "K01", width, height, &sj),
    };
    let mut kozijn = kozijn;
    // With profile sets switched on, the kozijn keeps its set (#26).
    if use_profile_set == Some(true) {
        kozijn.frame.profile_set = Some(sj);
    }
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    Ok(project.add_new_kozijn(kozijn))
}

/// A sjabloon (profile set) by id: the project's own first, then the
/// built-in ones. `json` carries a set the caller holds itself.
fn resolve_sjabloon(
    project: &ofs_core::kozijn::Project,
    id: &str,
    json: Option<&str>,
) -> Result<KozijnSjabloon, String> {
    if let Some(json) = json.filter(|j| !j.trim().is_empty()) {
        return serde_json::from_str(json).map_err(|e| format!("Ongeldig sjabloon JSON: {e}"));
    }
    project
        .custom_sjablonen
        .iter()
        .find(|s| s.id == id)
        .cloned()
        .or_else(|| template::find_builtin_sjabloon(id))
        .ok_or_else(|| format!("Profielset '{id}' niet gevonden"))
}

/// Give every member of a kozijn its profile from a profile set.
#[tauri::command]
pub fn apply_profile_set(
    state: State<'_, AppState>,
    id: String,
    sjabloon_id: String,
    sjabloon_json: Option<String>,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let set = resolve_sjabloon(&project, &sjabloon_id, sjabloon_json.as_deref())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    kozijn.apply_profile_set(&set)?;
    Ok(kozijn.clone())
}

/// Choose the head (`top`) or bottom rail profile of a cell's sash; no
/// profile id makes the rail use the sash profile again.
#[tauri::command]
pub fn update_cell_sash_rail_profile(
    state: State<'_, AppState>,
    id: String,
    cell_index: usize,
    rail: String,
    profile_id: Option<String>,
    profile_name: Option<String>,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    let profile = profile_id.map(|id| ProfileRef { id, name: profile_name.unwrap_or_default() });
    kozijn.update_cell_sash_rail_profile(cell_index, &rail, profile)?;
    Ok(kozijn.clone())
}

#[tauri::command]
pub fn get_sjablonen(state: State<'_, AppState>) -> Vec<KozijnSjabloon> {
    let mut all = template::builtin_sjablonen();
    if let Ok(project) = state.project.lock() {
        all.extend(project.custom_sjablonen.clone());
    }
    all
}

#[tauri::command]
pub fn save_custom_sjabloon(
    state: State<'_, AppState>,
    sjabloon_json: String,
) -> Result<(), String> {
    let sjabloon: KozijnSjabloon = serde_json::from_str(&sjabloon_json)
        .map_err(|e| format!("Ongeldig sjabloon JSON: {}", e))?;
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    // Update existing or add new
    if let Some(existing) = project
        .custom_sjablonen
        .iter_mut()
        .find(|s| s.id == sjabloon.id)
    {
        *existing = sjabloon;
    } else {
        project.custom_sjablonen.push(sjabloon);
    }
    Ok(())
}

#[tauri::command]
pub fn delete_custom_sjabloon(
    state: State<'_, AppState>,
    sjabloon_id: String,
) -> Result<(), String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    project.custom_sjablonen.retain(|s| s.id != sjabloon_id);
    Ok(())
}

#[tauri::command]
pub fn update_perimeter_stop(
    state: State<'_, AppState>,
    id: String,
    profile_json: String,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    kozijn.frame.set_perimeter_stop(&profile_json)?;
    Ok(kozijn.clone())
}

#[tauri::command]
pub fn update_edge_config(
    state: State<'_, AppState>,
    id: String,
    edge_index: usize,
    edge_json: String,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;

    kozijn.frame.set_edge_config(edge_index, &edge_json)?;
    Ok(kozijn.clone())
}

/// The wall a frame stands in and who delivers which part of its connection.
#[tauri::command]
pub fn update_aansluiting(
    state: State<'_, AppState>,
    id: String,
    aansluiting_json: String,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;

    kozijn.frame.set_aansluiting(&aansluiting_json)?;
    Ok(kozijn.clone())
}

/// The section of one side of a frame, with its texts in the language of the app.
#[tauri::command]
pub fn connection_section(
    state: State<'_, AppState>,
    id: String,
    side: usize,
    locale: Option<String>,
) -> Result<ofs_core::connection_section::ConnectionSection, String> {
    let project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    let lang = ofs_core::connection_section::Lang::from_code(locale.as_deref());
    Ok(kozijn.connection_section_in(side, lang))
}

/// The sections of the tussendorpels and tussenstijlen, those that are alike once.
#[tauri::command]
pub fn divider_sections(
    state: State<'_, AppState>,
    id: String,
    locale: Option<String>,
) -> Result<Vec<ofs_core::connection_section::DividerSection>, String> {
    let project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    Ok(kozijn.divider_sections(ofs_core::connection_section::Lang::from_code(locale.as_deref())))
}

/// Where the connection of a frame departs from KVT and BRL 0801.
#[tauri::command]
pub fn aansluiting_findings(
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<ofs_core::edge::Finding>, String> {
    let project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    Ok(kozijn.frame.aansluiting_findings())
}

#[tauri::command]
pub fn add_frame_extension(
    state: State<'_, AppState>,
    id: String,
    extension_json: String,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;

    let ext: ofs_core::kozijn::FrameExtension = serde_json::from_str(&extension_json)
        .map_err(|e| format!("Ongeldig extension JSON: {}", e))?;
    kozijn.extensions.push(ext);

    Ok(kozijn.clone())
}

#[tauri::command]
pub fn remove_frame_extension(
    state: State<'_, AppState>,
    id: String,
    extension_index: usize,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;

    if extension_index < kozijn.extensions.len() {
        kozijn.extensions.remove(extension_index);
    }

    Ok(kozijn.clone())
}

#[tauri::command]
pub fn update_cell_sash_profile(
    state: State<'_, AppState>,
    id: String,
    cell_index: usize,
    profile_id: String,
    profile_name: String,
    sash_width: f64,
    sash_depth: f64,
    profile_snapshot_json: Option<String>,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    let snapshot = profile_snapshot_json
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(|e| format!("Ongeldig profiel: {e}"))?
        .flatten();
    kozijn.update_cell_sash_profile(
        cell_index,
        ProfileRef {
            id: profile_id,
            name: profile_name,
        },
        sash_width,
        sash_depth,
        snapshot,
    )?;

    Ok(kozijn.clone())
}

#[tauri::command]
pub fn get_kozijn(state: State<'_, AppState>, id: String) -> Result<Kozijn, String> {
    let project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    project
        .kozijnen
        .iter()
        .find(|k| k.id == id)
        .cloned()
        .ok_or_else(|| "Kozijn niet gevonden".into())
}

#[tauri::command]
pub fn get_all_kozijnen(state: State<'_, AppState>) -> Result<Vec<Kozijn>, String> {
    let project = state.project.lock().map_err(|e| e.to_string())?;
    Ok(project.kozijnen.clone())
}

#[tauri::command]
pub fn update_kozijn_layout(
    state: State<'_, AppState>,
    id: String,
    layout_json: String,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    let trimmed = layout_json.trim();
    let layout = if trimmed.is_empty() || trimmed == "null" {
        None
    } else {
        let tree = serde_json::from_str::<ofs_core::layout::VakNode>(trimmed)
            .map_err(|e| format!("Ongeldig layout JSON: {}", e))?;
        // nothing changes when a vak carries glazing bars that cannot be made
        tree.check()?;
        Some(tree)
    };
    kozijn.layout = layout;
    Ok(kozijn.clone())
}

#[tauri::command]
pub fn set_hinge_routing(state:State<'_,AppState>, id:String, job_json:String) -> Result<Kozijn,String> {
    let id=uuid::Uuid::parse_str(&id).map_err(|e|e.to_string())?;
    let mut p=state.project.lock().map_err(|e|e.to_string())?;
    let k=p.kozijnen.iter_mut().find(|k|k.id==id).ok_or("Kozijn niet gevonden")?;
    k.set_hinge_routing(&job_json)?;
    Ok(k.clone())
}

#[tauri::command]
pub fn set_frame_identity(state: State<'_, AppState>, id: String, name: String, mark: String, interior: bool) -> Result<Kozijn, String> {
    let id = uuid::Uuid::parse_str(&id).map_err(|e| e.to_string())?;
    state.project.lock().map_err(|e| e.to_string())?.set_frame_identity(id, &name, &mark, interior)
}

#[tauri::command]
pub fn update_kozijn_dimensions(
    state: State<'_, AppState>,
    id: String,
    width: f64,
    height: f64,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;

    // Re-fits the vakken to the new binnenmaat incl. tussenstijlen (invariant
    // of add_column/add_row; plain new/old scaling drifted and broke IFC export).
    kozijn.resize(width, height);

    Ok(kozijn.clone())
}

#[tauri::command]
pub fn update_grid_sizes(
    state: State<'_, AppState>,
    id: String,
    column_sizes: Vec<f64>,
    row_sizes: Vec<f64>,
    rows_from_day: Option<bool>,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;

    // Typed sizes stay exact; untouched vakken absorb the difference so the
    // dimension chain keeps closing on the binnenmaat.
    if rows_from_day == Some(true) {
        kozijn.grid.rows_from_day = true;
    }
    kozijn.set_grid_sizes_fitted(&column_sizes, &row_sizes);

    Ok(kozijn.clone())
}

#[tauri::command]
pub fn update_frame_profile(
    state: State<'_, AppState>,
    id: String,
    profile_id: String,
    profile_name: String,
    profile_width: Option<f64>,
    profile_depth: Option<f64>,
    profile_snapshot_json: Option<String>,
    profile_material_json: Option<String>,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    kozijn.apply_frame_profile(
        ProfileRef {
            id: profile_id,
            name: profile_name,
        },
        profile_width,
        profile_depth,
        profile_snapshot_json.as_deref(),
        profile_material_json.as_deref(),
    )?;
    Ok(kozijn.clone())
}

#[tauri::command]
pub fn update_sill_profile(
    state: State<'_, AppState>,
    id: String,
    profile_id: String,
    profile_name: String,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    kozijn.frame.sill_profile = Some(ProfileRef {
        id: profile_id,
        name: profile_name,
    });
    Ok(kozijn.clone())
}

#[tauri::command]
pub fn update_member_profile(
    state: State<'_, AppState>,
    id: String,
    member_type: String,
    member_index: Option<usize>,
    profile_id: String,
    profile_name: String,
    profile_width: Option<f64>,
    profile_depth: Option<f64>,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;

    kozijn.update_member_profile(
        &member_type,
        member_index,
        ProfileRef {
            id: profile_id,
            name: profile_name,
        },
        profile_width,
        profile_depth,
    )?;

    Ok(kozijn.clone())
}

#[tauri::command]
pub fn update_cell_type(
    state: State<'_, AppState>,
    id: String,
    cell_index: usize,
    panel_type: PanelType,
    opening_direction: Option<OpeningDirection>,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    kozijn.change_cell_opening(cell_index, panel_type, opening_direction)?;

    Ok(kozijn.clone())
}

#[tauri::command]
pub fn add_column(
    state: State<'_, AppState>,
    id: String,
    position: f64,
    elevation: Option<bool>,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    if elevation == Some(true) {
        kozijn.add_divider_in_elevation(false, position);
    } else {
        kozijn.add_column(position);
    }
    Ok(kozijn.clone())
}

#[tauri::command]
pub fn add_row(
    state: State<'_, AppState>,
    id: String,
    position: f64,
    elevation: Option<bool>,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    if elevation == Some(true) {
        kozijn.add_divider_in_elevation(true, position);
    } else {
        kozijn.add_row(position);
    }
    Ok(kozijn.clone())
}

#[tauri::command]
pub fn remove_kozijn(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    project.kozijnen.retain(|k| k.id != id);
    Ok(())
}

#[tauri::command]
pub fn get_kozijn_geometry(
    state: State<'_, AppState>,
    id: String,
) -> Result<KozijnGeometry2D, String> {
    let project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    Ok(compute_2d_geometry(kozijn))
}

#[tauri::command]
pub fn update_frame_shape(
    state: State<'_, AppState>,
    id: String,
    shape_type: ShapeType,
    arch_height: Option<f64>,
    top_width: Option<f64>,
    left_angle: Option<f64>,
    right_angle: Option<f64>,
    polygon_points: Option<Vec<[f64; 2]>>,
    apex_offset: Option<f64>,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;

    // Merge with the existing shape: None arguments keep the stored value, so
    // switching shape type doesn't wipe previously configured parameters.
    let prev = kozijn.frame.shape.clone();
    kozijn.frame.shape = FrameShape {
        shape_type,
        arch_radius: prev.arch_radius, // computed from arch_height in geometry
        arch_height: arch_height.or(prev.arch_height),
        top_width: top_width.or(prev.top_width),
        left_angle: left_angle.or(prev.left_angle),
        right_angle: right_angle.or(prev.right_angle),
        ellipse_rx: prev.ellipse_rx,
        ellipse_ry: prev.ellipse_ry,
        polygon_points: polygon_points.or(prev.polygon_points),
        apex_offset: apex_offset.or(prev.apex_offset),
        // the corners are counted anew along another outline
        free_corners: Vec::new(),
    };

    Ok(kozijn.clone())
}

#[tauri::command]
pub fn update_frame_ornaments(
    state: State<'_, AppState>,
    id: String,
    ornaments_json: String,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project.kozijnen.iter_mut().find(|k| k.id == id).ok_or("Kozijn niet gevonden")?;
    kozijn.ornaments = serde_json::from_str::<Vec<FrameOrnament>>(&ornaments_json)
        .map_err(|e| format!("Ongeldige ornamenten: {}", e))?;
    Ok(kozijn.clone())
}

/// Replaces the carvings of a kozijn (#17).
#[tauri::command]
pub fn update_carvings(
    state: State<'_, AppState>,
    id: String,
    carvings_json: String,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project.kozijnen.iter_mut().find(|k| k.id == id).ok_or("Kozijn niet gevonden")?;
    kozijn.set_carvings(&carvings_json)?;
    Ok(kozijn.clone())
}

/// Sets or takes away the binnenboog of an arched kozijn (#17).
#[tauri::command]
pub fn update_inner_arch(state: State<'_, AppState>, id: String, offset_mm: Option<f64>, legs: Option<bool>) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project.kozijnen.iter_mut().find(|k| k.id == id).ok_or("Kozijn niet gevonden")?;
    kozijn.set_inner_arch_as(offset_mm, legs.unwrap_or(false))?;
    Ok(kozijn.clone())
}

/// Turns the first transom into a row of small round arches, or back (#17).
#[tauri::command]
pub fn update_sub_arches(state: State<'_, AppState>, id: String, on: bool) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project.kozijnen.iter_mut().find(|k| k.id == id).ok_or("Kozijn niet gevonden")?;
    kozijn.set_sub_arches(on)?;
    Ok(kozijn.clone())
}

/// The joint of one corner of a free contour; without a kind the usual one.
#[tauri::command]
pub fn update_free_corner(state: State<'_, AppState>, id: String, corner: usize, kind: Option<ofs_core::curved_timber::FreeJointKind>) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project.kozijnen.iter_mut().find(|k| k.id == id).ok_or("Kozijn niet gevonden")?;
    kozijn.set_free_corner(corner, kind)?;
    Ok(kozijn.clone())
}

/// Gives the mullions an S-bend (zweepslag), or makes them straight again (#17).
#[tauri::command]
pub fn update_whiplash(state: State<'_, AppState>, id: String, amplitude_mm: Option<f64>) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project.kozijnen.iter_mut().find(|k| k.id == id).ok_or("Kozijn niet gevonden")?;
    kozijn.set_whiplash(amplitude_mm)?;
    Ok(kozijn.clone())
}

/// Bends one mullion along a line through points, or makes it straight again.
#[tauri::command]
pub fn update_mullion_path(state: State<'_, AppState>, id: String, index: usize, points: Vec<[f64; 2]>) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project.kozijnen.iter_mut().find(|k| k.id == id).ok_or("Kozijn niet gevonden")?;
    kozijn.set_mullion_path(index, &points)?;
    Ok(kozijn.clone())
}

/// Sets how the verticaal schuifraam of a cell is divided.
#[tauri::command]
pub fn update_cell_sash_window(state: State<'_, AppState>, id: String, cell_index: usize, meeting_rail_mm: Option<f64>, upper_fixed: Option<bool>, meeting_rail_width_mm: Option<f64>) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project.kozijnen.iter_mut().find(|k| k.id == id).ok_or("Kozijn niet gevonden")?;
    kozijn.set_cell_sash_window_with(cell_index, meeting_rail_mm, upper_fixed.unwrap_or(false), meeting_rail_width_mm)?;
    Ok(kozijn.clone())
}

/// Sets or takes away the glazing bars of a cell (#17).
#[tauri::command]
pub fn update_cell_roeden(
    state: State<'_, AppState>,
    id: String,
    cell_index: usize,
    roeden_json: String,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project.kozijnen.iter_mut().find(|k| k.id == id).ok_or("Kozijn niet gevonden")?;
    kozijn.set_cell_roeden(cell_index, &roeden_json)?;
    Ok(kozijn.clone())
}

/// Replaces the ornamental parts of a kozijn (#17).
#[tauri::command]
pub fn update_trim_parts(
    state: State<'_, AppState>,
    id: String,
    trim_parts_json: String,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project.kozijnen.iter_mut().find(|k| k.id == id).ok_or("Kozijn niet gevonden")?;
    kozijn.set_trim_parts(&trim_parts_json)?;
    Ok(kozijn.clone())
}

#[tauri::command]
pub fn update_corner_joints(
    state: State<'_, AppState>,
    id: String,
    joints_json: String,
    configured: Option<bool>,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;

    let joints: Vec<ofs_core::joint::Joint> =
        serde_json::from_str(&joints_json).map_err(|e| format!("Ongeldige joints JSON: {}", e))?;

    kozijn.frame.corner_joints = joints;
    // Undo can restore a frame that still follows its material defaults.
    kozijn.frame.joints_configured = configured.unwrap_or(true);
    Ok(kozijn.clone())
}

/// Set (or clear with `null`) the corner joint of every timber sash.
#[tauri::command]
pub fn update_sash_joint(
    state: State<'_, AppState>,
    id: String,
    joint_json: String,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    let joint: Option<ofs_core::joint::Joint> =
        serde_json::from_str(&joint_json).map_err(|e| format!("Ongeldige joint JSON: {}", e))?;
    kozijn.frame.sash_joint = joint;
    Ok(kozijn.clone())
}

#[tauri::command]
pub fn add_custom_profile(state: State<'_, AppState>, profile_json: String) -> Result<(), String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let profile: ofs_core::profile::ProfileDefinition =
        serde_json::from_str(&profile_json).map_err(|e| format!("Ongeldig profiel: {}", e))?;
    project.set_custom_profile(profile);
    Ok(())
}

#[tauri::command]
pub fn get_custom_profiles(
    state: State<'_, AppState>,
) -> Result<Vec<ofs_core::profile::ProfileDefinition>, String> {
    let project = state.project.lock().map_err(|e| e.to_string())?;
    Ok(project.custom_profiles.clone())
}

#[tauri::command]
pub fn update_cell_hardware(
    state: State<'_, AppState>,
    id: String,
    cell_index: usize,
    hardware_set_json: String,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    let hw: HardwareSet = serde_json::from_str(&hardware_set_json)
        .map_err(|e| format!("Ongeldige hardware data: {}", e))?;
    kozijn.set_manual_hardware(cell_index, hw)?;
    Ok(kozijn.clone())
}

#[tauri::command]
pub fn update_cell_panel_filling(
    state: State<'_, AppState>,
    id: String,
    cell_index: usize,
    panel_filling_json: String,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    let cell = kozijn
        .cells
        .get_mut(cell_index)
        .ok_or("Cel niet gevonden")?;
    // `null` takes the filling away again (a door goes back to glass, #14).
    let filling: Option<ofs_core::panel_filling::PanelFilling> =
        serde_json::from_str(&panel_filling_json)
            .map_err(|e| format!("Ongeldige vakvulling data: {}", e))?;
    cell.panel_filling = filling;
    Ok(kozijn.clone())
}

#[tauri::command]
pub fn update_cell_glaslat(
    state: State<'_, AppState>,
    id: String,
    cell_index: usize,
    glaslat_json: String,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    let cell = kozijn
        .cells
        .get_mut(cell_index)
        .ok_or("Cel niet gevonden")?;
    let glaslat: ofs_core::glaslat::Glaslat = serde_json::from_str(&glaslat_json)
        .map_err(|e| format!("Ongeldige glaslat data: {}", e))?;
    cell.glaslat = Some(glaslat);
    Ok(kozijn.clone())
}

#[tauri::command]
pub fn update_cell_escape(
    state: State<'_, AppState>,
    id: String,
    cell_index: usize,
    is_escape: bool,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    let cell = kozijn
        .cells
        .get_mut(cell_index)
        .ok_or("Cel niet gevonden")?;
    cell.is_escape = is_escape;
    Ok(kozijn.clone())
}

#[tauri::command]
pub fn auto_select_hardware(
    state: State<'_, AppState>,
    id: String,
    cell_index: usize,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    kozijn.select_hardware(cell_index, None)?;

    Ok(kozijn.clone())
}

#[tauri::command]
pub fn update_security_class(
    state: State<'_, AppState>,
    id: String,
    cell_index: usize,
    security_class: SecurityClass,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    kozijn.set_hardware_security(cell_index, security_class)?;

    Ok(kozijn.clone())
}

#[tauri::command]
pub fn update_cell_glazing(
    state: State<'_, AppState>,
    id: String,
    cell_index: usize,
    glazing_json: String,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;
    let cell = kozijn
        .cells
        .get_mut(cell_index)
        .ok_or("Cel niet gevonden")?;

    let glazing: Glazing =
        serde_json::from_str(&glazing_json).map_err(|e| format!("Ongeldig glazing JSON: {}", e))?;
    cell.glazing = glazing;

    Ok(kozijn.clone())
}

#[tauri::command]
pub fn update_frame_colors(
    state: State<'_, AppState>,
    id: String,
    color_inside: String,
    color_outside: String,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;

    kozijn.frame.color_inside = color_inside;
    kozijn.frame.color_outside = color_outside;

    Ok(kozijn.clone())
}

#[tauri::command]
pub fn duplicate_kozijn(
    state: State<'_, AppState>,
    id: String,
    new_mark: String,
) -> Result<Kozijn, String> {
    let mut project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let original = project
        .kozijnen
        .iter()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;

    let duplicate = original.duplicate(&project.free_mark(&new_mark));
    project.kozijnen.push(duplicate.clone());

    Ok(duplicate)
}

#[tauri::command]
pub fn calculate_thermal(
    state: State<'_, AppState>,
    id: String,
) -> Result<thermal::ThermalResult, String> {
    let project = state.project.lock().map_err(|e| e.to_string())?;
    let id: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    let kozijn = project
        .kozijnen
        .iter()
        .find(|k| k.id == id)
        .ok_or("Kozijn niet gevonden")?;

    let profiles = &project.custom_profiles;
    Ok(thermal::calculate_uw(kozijn, profiles))
}

#[tauri::command]
pub fn edit_frames(state:tauri::State<'_,crate::state::AppState>, data:String)->Result<(),String>{
    state.project.lock().map_err(|e|e.to_string())?.edit_frames(&data)
}

#[tauri::command]
pub fn profile_example() -> ofs_core::kozijn::Kozijn {
    ofs_core::kozijn::Kozijn::new("Proefkozijn", "Proef", 1200., 1500.)
}

#[tauri::command]
pub fn make_series(state: State<'_,AppState>,source:String,data:String)->Result<String,String>{
    state.project.lock().map_err(|e|e.to_string())?.make_series(&source,&data)
}

#[tauri::command]
pub fn preview_parts(data: String) -> Result<String, String> {
    ofs_core::export::preview_parts(&data)
}

#[tauri::command]
pub fn preview_frame(data: String) -> Result<ofs_core::geometry::KozijnGeometry2D, String> {
    let mut k:ofs_core::kozijn::Kozijn=serde_json::from_str(&data).map_err(|e|e.to_string())?;
    k.resolve_missing_sashes();
    if k.cells.is_empty() || k.grid.columns.is_empty() || k.grid.rows.is_empty(){return Err("Lege vakindeling".into())}
    Ok(ofs_core::geometry::compute_2d_geometry(&k))
}
