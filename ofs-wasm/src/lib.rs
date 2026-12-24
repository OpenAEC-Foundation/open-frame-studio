//! WebAssembly bindings for ofs-core.
//!
//! Exposes the same domain logic as the Tauri backend, but callable
//! from JavaScript in a browser. All data passes as JSON strings.

use std::sync::Mutex;
use wasm_bindgen::prelude::*;

use ofs_core::kozijn::{Kozijn, Project};
use ofs_core::production::compute_production_data;

// ── State ──────────────────────────────────────────────────────

static PROJECT: Mutex<Option<Project>> = Mutex::new(None);

fn with_project<F, R>(f: F) -> Result<R, String>
where
    F: FnOnce(&mut Project) -> R,
{
    let mut guard = PROJECT.lock().map_err(|e| e.to_string())?;
    let project = guard.get_or_insert_with(|| Project::new("New project", ""));
    Ok(f(project))
}

fn find_kozijn(project: &Project, id: &str) -> Result<usize, String> {
    let uuid: uuid::Uuid = id.parse().map_err(|e: uuid::Error| e.to_string())?;
    project
        .kozijnen
        .iter()
        .position(|k| k.id == uuid)
        .ok_or_else(|| "Kozijn niet gevonden".into())
}

// ── Project commands ───────────────────────────────────────────

#[wasm_bindgen]
pub fn update_workshop(project_id: &str, payload: &str) -> Result<(), String> {
    with_project(|p| p.update_workshop(project_id, payload))?
}

#[wasm_bindgen]
pub fn get_project() -> Result<String, String> {
    with_project(|p| serde_json::to_string(p).unwrap())
}

#[wasm_bindgen]
pub fn new_project(name: &str, number: &str) -> Result<String, String> {
    let mut guard = PROJECT.lock().map_err(|e| e.to_string())?;
    let project = Project::new(name, number);
    let json = serde_json::to_string(&project).map_err(|e| e.to_string())?;
    *guard = Some(project);
    Ok(json)
}

#[wasm_bindgen]
pub fn open_project_json(json: &str) -> Result<String, String> {
    let project = ofs_core::project_file::read(json, true)?;
    let result = serde_json::to_string(&project).map_err(|e| e.to_string())?;
    let mut guard = PROJECT.lock().map_err(|e| e.to_string())?;
    *guard = Some(project);
    Ok(result)
}

/// What is in the project file without a shape, with the reason.
#[wasm_bindgen]
pub fn get_shapeless() -> Result<String, String> {
    let list = with_project(|p| ofs_core::export::ifcx::shapeless(p))??;
    serde_json::to_string(&list).map_err(|e| e.to_string())
}

#[wasm_bindgen]
pub fn save_project_ifcx() -> Result<String, String> {
    with_project(|p| ofs_core::project_file::write(p))?
}

#[wasm_bindgen]
pub fn save_project_json() -> Result<String, String> {
    with_project(|p| serde_json::to_string(p).unwrap())
}

// ── Vliesgevel ─────────────────────────────────────────────────

fn json<T: serde::Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_string(value).map_err(|e| e.to_string())
}

#[wasm_bindgen]
pub fn create_vliesgevel_from_template(template: &str, width: f64, height: f64) -> Result<String, String> {
    json(&with_project(|p| ofs_core::vliesgevel::edit::create(p, template, width, height))??)
}

#[wasm_bindgen]
pub fn get_vliesgevel(id: &str) -> Result<String, String> {
    with_project(|p| json(ofs_core::vliesgevel::edit::find(p, id)?))?
}

#[wasm_bindgen]
pub fn get_all_vliesgevels() -> Result<String, String> {
    with_project(|p| json(&p.vliesgevels))?
}

#[wasm_bindgen]
pub fn edit_vliesgevel(id: &str, edit: &str) -> Result<String, String> {
    let edit = serde_json::from_str(edit).map_err(|e| e.to_string())?;
    json(&with_project(|p| ofs_core::vliesgevel::edit::edit(p, id, edit))??)
}

#[wasm_bindgen]
pub fn restore_vliesgevel(earlier: &str) -> Result<(), String> {
    let earlier = serde_json::from_str(earlier).map_err(|e| e.to_string())?;
    with_project(|p| ofs_core::vliesgevel::edit::restore(p, earlier))?
}

#[wasm_bindgen]
pub fn get_vliesgevel_geometry(id: &str) -> Result<String, String> {
    with_project(|p| json(&ofs_core::vliesgevel::geometry::compute_vliesgevel_2d(ofs_core::vliesgevel::edit::find(p, id)?)))?
}

#[wasm_bindgen]
pub fn get_vliesgevel_production(id: &str) -> Result<String, String> {
    with_project(|p| json(&ofs_core::vliesgevel::production::compute_vliesgevel_production(ofs_core::vliesgevel::edit::find(p, id)?)))?
}

#[wasm_bindgen]
pub fn remove_vliesgevel(id: &str) -> Result<(), String> {
    with_project(|p| ofs_core::vliesgevel::edit::remove(p, id))?
}

// ── Kozijn CRUD ────────────────────────────────────────────────

#[wasm_bindgen]
pub fn create_kozijn(name: &str, mark: &str, width: f64, height: f64) -> Result<String, String> {
    with_project(|p| {
        let k = p.add_new_kozijn(Kozijn::new(name, mark, width, height));
        serde_json::to_string(&k).unwrap()
    })
}

#[wasm_bindgen]
pub fn create_kozijn_from_template(
    template: &str,
    width: f64,
    height: f64,
    sjabloon_id: Option<String>,
    sjabloon_json: Option<String>,
    use_profile_set: Option<bool>,
) -> Result<String, String> {
    // A custom set lives in the browser's storage; the page sends it along.
    let custom = sjabloon_json
        .filter(|j| !j.trim().is_empty())
        .map(|j| serde_json::from_str::<ofs_core::template::KozijnSjabloon>(&j))
        .transpose()
        .map_err(|e| format!("Ongeldig sjabloon JSON: {e}"))?;
    let sj = match (custom, sjabloon_id) {
        (Some(sj), _) => sj,
        (None, Some(id)) => ofs_core::template::get_sjabloon(&id),
        (None, None) => ofs_core::template::default_sjabloon(),
    };
    with_project(|p| {
        let k = match template {
            "single_turn_tilt" => ofs_core::grid::template_single_turn_tilt_sj(width, height, &sj),
            "double_turn_tilt" => ofs_core::grid::template_double_turn_tilt_sj(width, height, &sj),
            "sliding_door" => ofs_core::grid::template_sliding_door_sj(width, height, &sj),
            "front_door" => ofs_core::grid::template_front_door_sj(width, height, &sj),
            "klapraam" => ofs_core::grid::template_top_hung_sj(width, height, &sj),
            "hefschuif" => ofs_core::grid::template_lift_slide_sj(width, height, &sj),
            "pivot" => ofs_core::grid::template_pivot_sj(width, height, &sj),
            "stolp" => ofs_core::grid::template_stolp_sj(width, height, &sj),
            _ => Kozijn::new_with_sjabloon("Kozijn", "K01", width, height, &sj),
        };
        let mut k = k;
        // With profile sets switched on, the kozijn keeps its set.
        if use_profile_set == Some(true) {
            k.frame.profile_set = Some(sj);
        }
        serde_json::to_string(&p.add_new_kozijn(k)).unwrap()
    })
}

#[wasm_bindgen]
pub fn get_kozijn(id: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

#[wasm_bindgen]
pub fn get_all_kozijnen() -> Result<String, String> {
    with_project(|p| serde_json::to_string(&p.kozijnen).unwrap())
}

#[wasm_bindgen]
pub fn remove_kozijn(id: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        p.kozijnen.remove(idx);
        Ok("ok".into())
    })?
}

#[wasm_bindgen]
pub fn duplicate_kozijn(id: &str, new_mark: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        // Keep browser duplication aligned with the desktop model: a copy
        // must get new persistent IFC part IDs as well as a new kozijn ID.
        let dup = p.kozijnen[idx].duplicate(&p.free_mark(new_mark));
        let json = serde_json::to_string(&dup).unwrap();
        p.kozijnen.push(dup);
        Ok(json)
    })?
}

// ── Kozijn mutations ───────────────────────────────────────────

#[wasm_bindgen]
pub fn set_hinge_routing(id:&str, job_json:&str) -> Result<String,String> {
    with_project(|p| {
        let idx=find_kozijn(p,id)?;
        p.kozijnen[idx].set_hinge_routing(job_json)?;
        serde_json::to_string(&p.kozijnen[idx]).map_err(|e|e.to_string())
    })?
}

#[wasm_bindgen]
pub fn set_frame_identity(id: &str, name: &str, mark: &str, interior: bool) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let k = p.set_frame_identity(p.kozijnen[idx].id, name, mark, interior)?;
        serde_json::to_string(&k).map_err(|e| e.to_string())
    })?
}

#[wasm_bindgen]
pub fn update_kozijn_dimensions(id: &str, width: f64, height: f64) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let k = &mut p.kozijnen[idx];
        // Re-fits all vakken (not only single-column grids) incl. tussenstijlen.
        k.resize(width, height);
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

/// Browser twin of the Tauri `update_grid_sizes`: typed vak sizes stay exact,
/// untouched vakken absorb the difference (chain keeps closing on binnenmaat).
#[wasm_bindgen]
pub fn update_grid_sizes(
    id: &str,
    column_sizes: Vec<f64>,
    row_sizes: Vec<f64>,
    rows_from_day: Option<bool>,
) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        if rows_from_day == Some(true) {
            p.kozijnen[idx].grid.rows_from_day = true;
        }
        p.kozijnen[idx].set_grid_sizes_fitted(&column_sizes, &row_sizes);
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

#[wasm_bindgen]
pub fn update_cell_type(
    id: &str,
    cell_index: usize,
    panel_type: &str,
    opening_direction: Option<String>,
) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let k = &mut p.kozijnen[idx];
        let pt = serde_json::from_value(serde_json::Value::from(panel_type))
            .map_err(|e| format!("Ongeldig vaktype: {e}"))?;
        let direction = opening_direction
            .map(|s| serde_json::from_value(serde_json::Value::from(s)))
            .transpose()
            .map_err(|e| format!("Ongeldige draairichting: {e}"))?;
        k.change_cell_opening(cell_index, pt, direction)?;
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

#[wasm_bindgen]
pub fn update_cell_hardware(
    id: &str,
    cell_index: usize,
    hardware_set_json: &str,
) -> Result<String, String> {
    with_project(|p| {
        let i = find_kozijn(p, id)?;
        let k = &mut p.kozijnen[i];
        let set = serde_json::from_str(hardware_set_json)
            .map_err(|e| format!("Ongeldige beslagset: {e}"))?;
        k.set_manual_hardware(cell_index, set)?;
        serde_json::to_string(k).map_err(|e| e.to_string())
    })?
}

#[wasm_bindgen]
pub fn auto_select_hardware(id: &str, cell_index: usize) -> Result<String, String> {
    with_project(|p| {
        let i = find_kozijn(p, id)?;
        let k = &mut p.kozijnen[i];
        k.select_hardware(cell_index, None)?;
        serde_json::to_string(k).map_err(|e| e.to_string())
    })?
}

#[wasm_bindgen]
pub fn update_security_class(
    id: &str,
    cell_index: usize,
    security_class: &str,
) -> Result<String, String> {
    with_project(|p| {
        let i = find_kozijn(p, id)?;
        let k = &mut p.kozijnen[i];
        let level = serde_json::from_value(serde_json::Value::from(security_class))
            .map_err(|e| format!("Ongeldige klasse: {e}"))?;
        k.set_hardware_security(cell_index, level)?;
        serde_json::to_string(k).map_err(|e| e.to_string())
    })?
}

#[wasm_bindgen]
pub fn update_cell_panel_filling(
    id: &str,
    cell_index: usize,
    panel_filling_json: &str,
) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let k = &mut p.kozijnen[idx];
        if cell_index < k.cells.len() {
            // `null` takes the filling away again (a door goes back to glass, #14).
            if let Ok(filling) = serde_json::from_str::<
                Option<ofs_core::panel_filling::PanelFilling>,
            >(panel_filling_json)
            {
                k.cells[cell_index].panel_filling = filling;
            }
        }
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

#[wasm_bindgen]
pub fn update_cell_glaslat(
    id: &str,
    cell_index: usize,
    glaslat_json: &str,
) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let k = &mut p.kozijnen[idx];
        if cell_index < k.cells.len() {
            if let Ok(glaslat) = serde_json::from_str::<ofs_core::glaslat::Glaslat>(glaslat_json) {
                k.cells[cell_index].glaslat = Some(glaslat);
            }
        }
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

#[wasm_bindgen]
pub fn edit_frames(data:&str)->Result<(), String>{
    with_project(|p|p.edit_frames(data))?
}

#[wasm_bindgen]
pub fn update_kozijn_layout(id: &str, layout_json: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let trimmed = layout_json.trim();
        let layout = if trimmed.is_empty() || trimmed == "null" {
            None
        } else {
            let tree = serde_json::from_str::<ofs_core::layout::VakNode>(trimmed).map_err(|e| e.to_string())?;
            // nothing changes when a vak carries glazing bars that cannot be made
            tree.check()?;
            Some(tree)
        };
        p.kozijnen[idx].layout = layout;
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

#[wasm_bindgen]
pub fn update_cell_escape(id: &str, cell_index: usize, is_escape: bool) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let k = &mut p.kozijnen[idx];
        if cell_index < k.cells.len() {
            k.cells[cell_index].is_escape = is_escape;
        }
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

#[wasm_bindgen]
pub fn update_cell_sash_profile(
    id: &str,
    cell_index: usize,
    profile_id: &str,
    profile_name: &str,
    sash_width: f64,
    sash_depth: f64,
    profile_snapshot_json: Option<String>,
) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let k = &mut p.kozijnen[idx];
        let snapshot = profile_snapshot_json
            .as_deref()
            .map(serde_json::from_str)
            .transpose()
            .map_err(|e| format!("Ongeldig profiel: {e}"))?
            .flatten();
        k.update_cell_sash_profile(
            cell_index,
            ofs_core::profile::ProfileRef {
                id: profile_id.to_string(),
                name: profile_name.to_string(),
            },
            sash_width,
            sash_depth,
            snapshot,
        )?;
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

#[wasm_bindgen]
pub fn update_perimeter_stop(id: &str, profile_json: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let k = &mut p.kozijnen[idx];
        k.frame.set_perimeter_stop(profile_json)?;
        serde_json::to_string(k).map_err(|e| e.to_string())
    })?
}

#[wasm_bindgen]
pub fn update_edge_config(id: &str, edge_index: usize, edge_json: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let k = &mut p.kozijnen[idx];
        k.frame.set_edge_config(edge_index, edge_json)?;
        serde_json::to_string(k).map_err(|e| e.to_string())
    })?
}

#[wasm_bindgen]
pub fn update_aansluiting(id: &str, aansluiting_json: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let k = &mut p.kozijnen[idx];
        k.frame.set_aansluiting(aansluiting_json)?;
        serde_json::to_string(k).map_err(|e| e.to_string())
    })?
}

/// The section of one side of a frame, with its texts in the language of the app.
#[wasm_bindgen]
pub fn connection_section(id: &str, side: usize, locale: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let lang = ofs_core::connection_section::Lang::from_code(Some(locale));
        serde_json::to_string(&p.kozijnen[idx].connection_section_in(side, lang)).map_err(|e| e.to_string())
    })?
}

#[wasm_bindgen]
pub fn aansluiting_findings(id: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        serde_json::to_string(&p.kozijnen[idx].frame.aansluiting_findings()).map_err(|e| e.to_string())
    })?
}

#[wasm_bindgen]
pub fn update_corner_joints(
    id: &str,
    joints_json: &str,
    configured: Option<bool>,
) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let joints: Vec<ofs_core::joint::Joint> = serde_json::from_str(joints_json)
            .map_err(|e| format!("Ongeldige joints JSON: {}", e))?;
        p.kozijnen[idx].frame.corner_joints = joints;
        p.kozijnen[idx].frame.joints_configured = configured.unwrap_or(true);
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

/// Set (or clear with `null`) the corner joint of every timber sash.
#[wasm_bindgen]
pub fn update_sash_joint(id: &str, joint_json: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let joint: Option<ofs_core::joint::Joint> = serde_json::from_str(joint_json)
            .map_err(|e| format!("Ongeldige joint JSON: {}", e))?;
        p.kozijnen[idx].frame.sash_joint = joint;
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

#[wasm_bindgen]
pub fn update_frame_shape(
    id: &str,
    shape_type: &str,
    arch_height: Option<f64>,
    top_width: Option<f64>,
    left_angle: Option<f64>,
    right_angle: Option<f64>,
    polygon_points_json: Option<String>,
) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let st: ofs_core::kozijn::ShapeType = serde_json::from_str(&format!("\"{}\"", shape_type))
            .map_err(|e| format!("Ongeldig shape type: {}", e))?;
        let k = &mut p.kozijnen[idx];
        // Merge with the existing shape: None arguments keep the stored value
        // (same semantics as the Tauri command).
        let prev = k.frame.shape.clone();
        let polygon_points = polygon_points_json
            .map(|json| serde_json::from_str::<Vec<[f64; 2]>>(&json)
                .map_err(|e| format!("Ongeldige contourpunten: {}", e)))
            .transpose()?;
        k.frame.shape = ofs_core::kozijn::FrameShape {
            shape_type: st,
            arch_radius: prev.arch_radius,
            arch_height: arch_height.or(prev.arch_height),
            top_width: top_width.or(prev.top_width),
            left_angle: left_angle.or(prev.left_angle),
            right_angle: right_angle.or(prev.right_angle),
            ellipse_rx: prev.ellipse_rx,
            ellipse_ry: prev.ellipse_ry,
            polygon_points: polygon_points.or(prev.polygon_points),
            apex_offset: prev.apex_offset,
            free_corners: Vec::new(),
        };
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

#[wasm_bindgen]
pub fn update_frame_ornaments(id: &str, ornaments_json: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        p.kozijnen[idx].ornaments = serde_json::from_str(ornaments_json)
            .map_err(|e| format!("Ongeldige ornamenten: {}", e))?;
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

/// Replaces the carvings of a kozijn (#17).
#[wasm_bindgen]
pub fn update_carvings(id: &str, carvings_json: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        p.kozijnen[idx].set_carvings(carvings_json)?;
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

/// Sets or takes away the binnenboog of an arched kozijn (#17).
#[wasm_bindgen]
pub fn update_inner_arch(id: &str, offset_mm: Option<f64>, legs: Option<bool>) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        p.kozijnen[idx].set_inner_arch_as(offset_mm, legs.unwrap_or(false))?;
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

/// Turns the first transom into a row of small round arches, or back (#17).
#[wasm_bindgen]
pub fn update_sub_arches(id: &str, on: bool) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        p.kozijnen[idx].set_sub_arches(on)?;
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

/// The bent and shaped pieces of a frame as DXF text, 1:1 on their boards.
#[wasm_bindgen]
pub fn shaped_pieces_dxf(id: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        ofs_core::shaped_pieces::dxf(&p.kozijnen[idx])
    })?
}

/// The centre lines of the carvings as DXF text, a layer per depth.
#[wasm_bindgen]
pub fn carving_dxf(id: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        ofs_core::carved_parts::dxf(&p.kozijnen[idx])
    })?
}

/// The joint of one corner of a free contour; without a kind the usual one.
#[wasm_bindgen]
pub fn update_free_corner(id: &str, corner: usize, kind: Option<String>) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let kind = kind.map(|k| serde_json::from_value(serde_json::Value::String(k)).map_err(|e| e.to_string())).transpose()?;
        p.kozijnen[idx].set_free_corner(corner, kind)?;
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

/// Gives the mullions an S-bend (zweepslag), or makes them straight again (#17).
#[wasm_bindgen]
pub fn update_whiplash(id: &str, amplitude_mm: Option<f64>) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        p.kozijnen[idx].set_whiplash(amplitude_mm)?;
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

/// Bends one mullion along a line through points, or makes it straight again.
#[wasm_bindgen]
pub fn update_mullion_path(id: &str, index: usize, points_json: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let points: Vec<[f64; 2]> = serde_json::from_str(points_json).map_err(|e| e.to_string())?;
        p.kozijnen[idx].set_mullion_path(index, &points)?;
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

/// Sets how the verticaal schuifraam of a cell is divided.
#[wasm_bindgen]
pub fn update_cell_sash_window(id: &str, cell_index: usize, meeting_rail_mm: Option<f64>, upper_fixed: Option<bool>, meeting_rail_width_mm: Option<f64>) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        p.kozijnen[idx].set_cell_sash_window_with(cell_index, meeting_rail_mm, upper_fixed.unwrap_or(false), meeting_rail_width_mm)?;
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

/// Sets or takes away the glazing bars of a cell (#17).
#[wasm_bindgen]
pub fn update_cell_roeden(id: &str, cell_index: usize, roeden_json: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        p.kozijnen[idx].set_cell_roeden(cell_index, roeden_json)?;
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

/// Replaces the ornamental parts of a kozijn (#17).
#[wasm_bindgen]
pub fn update_trim_parts(id: &str, trim_parts_json: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        p.kozijnen[idx].set_trim_parts(trim_parts_json)?;
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

#[wasm_bindgen]
pub fn update_frame_colors(id: &str, color_inside: String, color_outside: String) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let k = &mut p.kozijnen[idx];
        k.frame.color_inside = color_inside;
        k.frame.color_outside = color_outside;
        serde_json::to_string(k).map_err(|e| e.to_string())
    })?
}

#[wasm_bindgen]
pub fn update_frame_profile(
    id: &str,
    profile_id: &str,
    profile_name: &str,
    profile_width: Option<f64>,
    profile_depth: Option<f64>,
    profile_snapshot_json: Option<String>,
    profile_material_json: Option<String>,
) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let k = &mut p.kozijnen[idx];
        k.apply_frame_profile(
            ofs_core::profile::ProfileRef {
                id: profile_id.into(),
                name: profile_name.into(),
            },
            profile_width,
            profile_depth,
            profile_snapshot_json.as_deref(),
            profile_material_json.as_deref(),
        )?;
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

#[wasm_bindgen]
pub fn update_sill_profile(
    id: &str,
    profile_id: &str,
    profile_name: &str,
) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        p.kozijnen[idx].frame.sill_profile = Some(ofs_core::profile::ProfileRef {
            id: profile_id.to_string(),
            name: profile_name.to_string(),
        });
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

#[wasm_bindgen]
pub fn update_member_profile(
    id: &str,
    member_type: &str,
    member_index: Option<u32>,
    profile_id: &str,
    profile_name: &str,
    profile_width: Option<f64>,
    profile_depth: Option<f64>,
) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let k = &mut p.kozijnen[idx];
        k.update_member_profile(
            member_type,
            member_index.map(|i| i as usize),
            ofs_core::profile::ProfileRef {
                id: profile_id.to_string(),
                name: profile_name.to_string(),
            },
            profile_width,
            profile_depth,
        )?;
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

/// Give every member of a kozijn its profile from a profile set: a built-in
/// one by id, or the set itself as JSON (custom sets live in the browser).
#[wasm_bindgen]
pub fn apply_profile_set(id: &str, sjabloon_id: &str, sjabloon_json: Option<String>) -> Result<String, String> {
    let set = match sjabloon_json.filter(|j| !j.trim().is_empty()) {
        Some(json) => serde_json::from_str(&json).map_err(|e| format!("Ongeldig sjabloon JSON: {e}"))?,
        None => ofs_core::template::find_builtin_sjabloon(sjabloon_id)
            .ok_or_else(|| format!("Profielset '{sjabloon_id}' niet gevonden"))?,
    };
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        p.kozijnen[idx].apply_profile_set(&set)?;
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

/// Choose a sash's head (`top`) or bottom rail profile; no id resets it.
#[wasm_bindgen]
pub fn update_cell_sash_rail_profile(
    id: &str,
    cell_index: u32,
    rail: &str,
    profile_id: Option<String>,
    profile_name: Option<String>,
) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let profile = profile_id.map(|id| ofs_core::profile::ProfileRef {
            id,
            name: profile_name.unwrap_or_default(),
        });
        p.kozijnen[idx].update_cell_sash_rail_profile(cell_index as usize, rail, profile)?;
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

#[wasm_bindgen]
pub fn add_column(id: &str, position: f64, elevation: Option<bool>) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        if elevation == Some(true) {
            p.kozijnen[idx].add_divider_in_elevation(false, position);
        } else {
            p.kozijnen[idx].add_column(position);
        }
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

#[wasm_bindgen]
pub fn add_row(id: &str, position: f64, elevation: Option<bool>) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        if elevation == Some(true) {
            p.kozijnen[idx].add_divider_in_elevation(true, position);
        } else {
            p.kozijnen[idx].add_row(position);
        }
        Ok(serde_json::to_string(&p.kozijnen[idx]).unwrap())
    })?
}

// ── Custom profiles ────────────────────────────────────────────

#[wasm_bindgen]
pub fn add_custom_profile(profile_json: &str) -> Result<(), String> {
    let profile: ofs_core::profile::ProfileDefinition =
        serde_json::from_str(profile_json).map_err(|e| format!("Ongeldig profiel: {}", e))?;
    with_project(|p| {
        p.set_custom_profile(profile);
    })
}

#[wasm_bindgen]
pub fn get_glass_library() -> String {
    serde_json::to_string(&ofs_core::glass_library::builtin_glass_library()).unwrap()
}

#[wasm_bindgen]
pub fn update_cell_glazing(
    id: &str,
    cell_index: usize,
    glazing_json: &str,
) -> Result<String, String> {
    let glazing =
        serde_json::from_str(glazing_json).map_err(|e| format!("Ongeldige beglazing: {}", e))?;
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let k = &mut p.kozijnen[idx];
        let cell = k.cells.get_mut(cell_index).ok_or("Vak niet gevonden")?;
        cell.glazing = glazing;
        serde_json::to_string(k).map_err(|e| e.to_string())
    })?
}

#[wasm_bindgen]
pub fn get_custom_profiles() -> Result<String, String> {
    with_project(|p| serde_json::to_string(&p.custom_profiles).unwrap())
}

// ── Geometry ───────────────────────────────────────────────────

#[wasm_bindgen]
pub fn get_kozijn_geometry(id: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let geom = ofs_core::geometry::compute_2d_geometry(&p.kozijnen[idx]);
        Ok(serde_json::to_string(&geom).unwrap())
    })?
}

// ── Production ─────────────────────────────────────────────────

#[wasm_bindgen]
pub fn project_costs(price_table_json: Option<String>) -> Result<String, String> {
    with_project(|p| {
        let prices = ofs_core::calculation::PriceTable::for_project(p, price_table_json.as_deref())?;
        let costs: Vec<_> = p.kozijnen.iter().map(|k| ofs_core::calculation::estimate_cost(k, &prices)).collect();
        serde_json::to_string(&costs).map_err(|e|e.to_string())
    })?
}

/// Give the project rates of its own, or (without a table) let it follow
/// the rates of the computer again.
#[wasm_bindgen]
pub fn set_project_price_table(table_json: Option<String>) -> Result<(), String> {
    with_project(|p| p.set_price_table(table_json.as_deref()))?
}

/// The standard rates, for the screen that edits them.
#[wasm_bindgen]
pub fn default_price_table() -> String {
    serde_json::to_string(&ofs_core::calculation::PriceTable::default()).unwrap()
}

#[wasm_bindgen]
pub fn project_phases(hours: f64, workers: u32) -> Result<String, String> {
    with_project(|p| {
        serde_json::to_string(&ofs_core::planning::generate_production_plan(p, hours, workers)).map_err(|e|e.to_string())
    })?
}

#[wasm_bindgen]
pub fn get_production_data_project() -> Result<String, String> {
    with_project(|p| {
        let data: Vec<_> = p
            .kozijnen
            .iter()
            .map(|k| compute_production_data(k))
            .collect();
        serde_json::to_string(&data).unwrap()
    })
}

#[wasm_bindgen]
pub fn optimize_project_cut_list(stock_length_mm: Option<f64>) -> Result<String, String> {
    with_project(|p| {
        let plan = ofs_core::optimization::optimize_frame_cuts(
            &p.kozijnen, stock_length_mm.unwrap_or(5800.0),
        );
        serde_json::to_string(&plan).map_err(|e| e.to_string())
    })?
}

// ── Energy (BENG / Bouwbesluit) ─────────────────────────────────

#[wasm_bindgen]
pub fn get_project_energy(max_uw: f64) -> Result<String, String> {
    with_project(|p| {
        let profiles = p.custom_profiles.clone();
        let result = ofs_core::energy::calculate_project_energy(p, &profiles, max_uw);
        serde_json::to_string(&result).unwrap()
    })
}

// ── Certification (CE / SKH / KOMO) ─────────────────────────────

#[wasm_bindgen]
pub fn check_certification(id: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let k = &p.kozijnen[idx];
        let profiles = &p.custom_profiles;
        let result = serde_json::json!({
            "ceMarking": ofs_core::certification::check_ce_marking(k, profiles),
            "skhKomo": ofs_core::certification::check_skh_komo(k),
            "performanceClass": ofs_core::performance_class::classify_performance(k, profiles),
        });
        Ok(serde_json::to_string(&result).unwrap())
    })?
}

// ── Circularity / material passport ─────────────────────────────

#[wasm_bindgen]
pub fn get_project_circularity() -> Result<String, String> {
    with_project(|p| {
        let result = ofs_core::circularity::calculate_project_circularity(p);
        serde_json::to_string(&result).unwrap()
    })
}

// ── Purchase orders (per-supplier) ──────────────────────────────

#[wasm_bindgen]
pub fn generate_purchase_orders() -> Result<String, String> {
    with_project(|p| {
        let orders = ofs_core::purchase_order::generate_purchase_orders(p);
        serde_json::to_string(&orders).unwrap()
    })
}

// ── Plausibility (indicative static wind-load) ──────────────────

#[wasm_bindgen]
pub fn get_project_plausibility(wind_pressure_pa: f64) -> Result<String, String> {
    with_project(|p| {
        let result = ofs_core::plausibility::calculate_project_plausibility(p, wind_pressure_pa);
        serde_json::to_string(&result).unwrap()
    })
}

// ── Declaration of Performance (DoP) ────────────────────────────

#[wasm_bindgen]
pub fn generate_dop_for_kozijn(id: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let dop = ofs_core::dop::generate_dop(&p.kozijnen[idx], &p.custom_profiles, p.declaration.as_ref());
        Ok(serde_json::to_string(&dop).unwrap())
    })?
}

/// What the maker declares for the project; without it the DoP says NPD.
#[wasm_bindgen]
pub fn set_project_declaration(json: Option<String>) -> Result<(), String> {
    with_project(|p| p.set_declaration(json.as_deref()))?
}

#[wasm_bindgen]
pub fn get_project_declaration() -> Result<String, String> {
    with_project(|p| serde_json::to_string(&p.declaration).unwrap())
}

// ── Thermal ────────────────────────────────────────────────────

#[wasm_bindgen]
pub fn calculate_thermal(id: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let result = ofs_core::thermal::calculate_uw(&p.kozijnen[idx], &p.custom_profiles);
        Ok(serde_json::to_string(&result).unwrap())
    })?
}

// ── Export data (returns JSON for JS-side file generation) ──────

#[wasm_bindgen]
pub fn get_export_data(id: &str) -> Result<String, String> {
    with_project(|p| {
        let idx = find_kozijn(p, id)?;
        let k = &p.kozijnen[idx];
        let prod = compute_production_data(k);
        let result = serde_json::json!({
            "kozijn": k,
            "production": prod,
        });
        Ok(serde_json::to_string(&result).unwrap())
    })?
}

#[wasm_bindgen]
pub fn get_project_export_data() -> Result<String, String> {
    with_project(|p| {
        let data: Vec<_> = p
            .kozijnen
            .iter()
            .map(|k| {
                let prod = compute_production_data(k);
                serde_json::json!({ "kozijn": k, "production": prod })
            })
            .collect();
        serde_json::to_string(&data).unwrap()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Browser commands address a single open project across a sequence of calls.
    static BROWSER_SESSION: Mutex<()> = Mutex::new(());

    #[test]
    fn browser_custom_profile_survives_save_and_reopen() {
        let _session = BROWSER_SESSION.lock().unwrap();
        new_project("Profieltest", "P-1").unwrap();
        let pvc: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../profiles/pvc/veka.json")).unwrap();
        let mut edited = pvc[0].clone();
        edited["id"] = "custom-pvc".into();
        edited["sponning"]["position"] = "midden".into();
        add_custom_profile(&edited.to_string()).unwrap();
        edited["name"] = "Bewerkte vleugel".into();
        add_custom_profile(&edited.to_string()).unwrap();

        let timber: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../profiles/wood/raamhout.json")).unwrap();
        let sash = timber
            .iter()
            .find(|p| p["id"] == "raamhout-69x90-opdek")
            .unwrap();
        add_custom_profile(&sash.to_string()).unwrap();
        let saved = save_project_json().unwrap();
        new_project("Leeg", "").unwrap();
        open_project_json(&saved).unwrap();

        let profiles: Vec<serde_json::Value> =
            serde_json::from_str(&get_custom_profiles().unwrap()).unwrap();
        assert_eq!(profiles.len(), 2);
        assert_eq!(profiles[0]["name"], edited["name"]);
        assert!(edited["innerWalls"].as_array().unwrap().len() > 1);
        assert_eq!(profiles[0]["innerWalls"], edited["innerWalls"]);
        let contour = |profile: &serde_json::Value| {
            serde_json::from_value::<Vec<[f64; 2]>>(profile["crossSection"].clone()).unwrap()
        };
        assert_eq!(contour(&profiles[0]), contour(&edited));
        assert_eq!(
            profiles[0]["sponning"]["position"],
            edited["sponning"]["position"]
        );
        assert_eq!(profiles[1]["sponning"]["sponningType"], "draaikiep");
        assert_eq!(profiles[1]["sponning"]["opdekWidth"].as_f64(), Some(13.0));
        assert_eq!(
            profiles[1]["kaderdichtingGroef"],
            sash["kaderdichtingGroef"]
        );
    }

    #[test]
    fn browser_duplicate_rekeys_ifc_part_ids() {
        let _session = BROWSER_SESSION.lock().unwrap();
        new_project("WASM duplicatie", "W-1").unwrap();
        let original: serde_json::Value =
            serde_json::from_str(&create_kozijn("Vast raam", "K01", 1200.0, 1500.0).unwrap())
                .unwrap();
        let duplicate: serde_json::Value = serde_json::from_str(
            &duplicate_kozijn(original["id"].as_str().unwrap(), "K02").unwrap(),
        )
        .unwrap();

        assert_ne!(original["id"], duplicate["id"]);
        assert_ne!(original["partIds"], duplicate["partIds"]);
        assert_eq!(duplicate["mark"], "K02");
    }
}

#[wasm_bindgen]
pub fn profile_example()->Result<String,String>{
    serde_json::to_string(&ofs_core::kozijn::Kozijn::new("Proefkozijn","Proef",1200.,1500.)).map_err(|e|e.to_string())
}

#[wasm_bindgen]
pub fn make_series(source:&str,data:&str)->Result<String,String>{
    with_project(|p|p.make_series(source,data))?
}

#[wasm_bindgen]
pub fn preview_parts(data: &str) -> Result<String, String> {
    ofs_core::export::preview_parts(data)
}

#[wasm_bindgen]
pub fn preview_frame(data:&str)->Result<String,String>{
    let mut k:ofs_core::kozijn::Kozijn=serde_json::from_str(&data).map_err(|e|e.to_string())?;
    k.resolve_missing_sashes();
    if k.cells.is_empty() || k.grid.columns.is_empty() || k.grid.rows.is_empty(){return Err("Lege vakindeling".into())}
    serde_json::to_string(&ofs_core::geometry::compute_2d_geometry(&k)).map_err(|e|e.to_string())
}
