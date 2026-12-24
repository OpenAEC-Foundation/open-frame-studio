//! Every way to change a curtain wall, for the desktop app and the web build
//! alike. An edit that does not fit is refused as a whole, with the reason.

use serde::Deserialize;

use super::{grid, Axis, CurtainPanelType, Vliesgevel};
use crate::kozijn::{Glazing, OpeningDirection, Project};

/// The least daylight between two members.
pub const MIN_DAY_MM: f64 = 50.0;
const MAX_SIZE_MM: f64 = 100_000.0;
const MAX_BAYS: usize = 200;
/// What a new curtain wall starts with.
const NEW_SYSTEM: &str = "reynaers-cw50";

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum FacadeEdit {
    /// A new member with its centre at this position
    Add { axis: Axis, at: f64 },
    Remove { axis: Axis, index: usize },
    Move { axis: Axis, index: usize, to: f64 },
    /// The size of one bay, centre to centre (from the outside for the first
    /// and the last). The next bay makes up the difference, for the last one
    /// the bay before it.
    Bay { axis: Axis, index: usize, size: f64 },
    /// This many bays with the same daylight, so the same panes
    Divide { axis: Axis, count: usize },
    /// The overall size. The members stay; the last bay takes the difference.
    Resize { axis: Axis, size: f64 },
    /// How wide the members look
    Face { axis: Axis, width: f64 },
    /// What fills these cells. What is left out stays as it is.
    Panels {
        cells: Vec<(usize, usize)>,
        #[serde(default)]
        panel_type: Option<CurtainPanelType>,
        #[serde(default)]
        opening_direction: Option<OpeningDirection>,
        #[serde(default)]
        glazing: Option<Glazing>,
    },
    Label { name: String, mark: String },
    /// The system it is made in; `None` for a general section. A depth that is
    /// left out becomes the usual one.
    System {
        id: Option<String>,
        #[serde(default)]
        mullion_depth: Option<f64>,
        #[serde(default)]
        transom_depth: Option<f64>,
    },
}

impl Vliesgevel {
    /// The bays along an axis, centre to centre.
    pub fn bays(&self, axis: Axis) -> Vec<f64> {
        let mut last = 0.0;
        self.positions(axis).into_iter().chain([self.size(axis)])
            .map(|p| { let bay = p - last; last = p; bay })
            .collect()
    }

    pub fn edit(&mut self, edit: FacadeEdit) -> Result<(), String> {
        let mut next = self.clone();
        next.apply(edit)?;
        *self = next;
        Ok(())
    }

    fn apply(&mut self, edit: FacadeEdit) -> Result<(), String> {
        match edit {
            FacadeEdit::Add { axis, at } => {
                self.add_line(axis, finite(at)?);
                self.check(axis)?;
            }
            FacadeEdit::Remove { axis, index } => {
                self.line(axis, index)?;
                self.remove_line(axis, index);
            }
            FacadeEdit::Move { axis, index, to } => {
                self.line(axis, index)?;
                self.set_position(axis, index, finite(to)?);
                self.check(axis)?;
            }
            FacadeEdit::Bay { axis, index, size } => {
                let size = finite(size)?;
                let lines = self.positions(axis);
                if index > lines.len() {
                    return Err("Dit vak bestaat niet meer.".into());
                }
                if lines.is_empty() {
                    return self.apply(FacadeEdit::Resize { axis, size });
                }
                if index < lines.len() {
                    let from = if index == 0 { 0.0 } else { lines[index - 1] };
                    self.set_position(axis, index, from + size);
                } else {
                    self.set_position(axis, index - 1, self.size(axis) - size);
                }
                self.check(axis)?;
            }
            FacadeEdit::Divide { axis, count } => {
                if !(1..=MAX_BAYS).contains(&count) {
                    return Err(format!("Kies 1 tot en met {MAX_BAYS} vakken."));
                }
                let face = self.face(axis);
                let day = (self.size(axis) - (count + 1) as f64 * face) / count as f64;
                let at = |i: usize| (i as f64 + 1.0) * (face + day) + face / 2.0;
                self.set_line_count(axis, count - 1);
                for i in 0..count - 1 {
                    self.set_position(axis, i, (at(i) * 10.0).round() / 10.0);
                }
                self.check(axis)?;
            }
            FacadeEdit::Resize { axis, size } => {
                let size = finite(size)?;
                if size > MAX_SIZE_MM {
                    return Err(format!("De gevel mag hooguit {MAX_SIZE_MM:.0} mm zijn."));
                }
                match axis {
                    Axis::Mullion => self.overall_width = size,
                    Axis::Transom => self.overall_height = size,
                }
                self.check(axis)?;
            }
            FacadeEdit::Face { axis, width } => {
                if let Some(s) = self.known_system() {
                    return Err(format!("{} is {} mm breed. Kies een ander systeem voor een andere breedte.", s.name, s.face_width));
                }
                let width = finite(width)?;
                if !(20.0..=300.0).contains(&width) {
                    return Err("Kies een aanzichtbreedte van 20 tot 300 mm.".into());
                }
                match axis {
                    Axis::Mullion => self.mullion_width = width,
                    Axis::Transom => self.transom_width = width,
                }
                self.check(axis)?;
            }
            FacadeEdit::Panels { cells, panel_type, opening_direction, glazing } => {
                for (col, row) in cells {
                    let panel = self.panel_at_mut(col, row).ok_or("Dit vak bestaat niet meer.")?;
                    if let Some(kind) = panel_type {
                        panel.panel_type = kind;
                    }
                    let kind = panel.panel_type;
                    if kind.is_operable() {
                        let side = opening_direction.or(panel.opening_direction);
                        panel.opening_direction = side.or(Some(OpeningDirection::Left));
                    } else {
                        panel.opening_direction = None;
                        panel.hardware_set = None;
                    }
                    if kind.is_glazed() {
                        panel.glazing = glazing.clone().or(panel.glazing.take()).or_else(|| Some(Glazing::default()));
                    }
                }
            }
            FacadeEdit::System { id, mullion_depth, transom_depth } => {
                self.set_system(id.as_deref(), mullion_depth, transom_depth)?;
                self.check(Axis::Mullion)?;
                self.check(Axis::Transom)?;
            }
            FacadeEdit::Label { name, mark } => {
                let (name, mark) = (name.trim(), mark.trim());
                if name.is_empty() || mark.is_empty() {
                    return Err("Vul een merk en een naam in.".into());
                }
                self.name = name.into();
                self.mark = mark.into();
            }
        }
        Ok(())
    }

    fn line(&self, axis: Axis, index: usize) -> Result<(), String> {
        if index < self.positions(axis).len() { return Ok(()); }
        Err(match axis {
            Axis::Mullion => "Deze stijl bestaat niet meer.",
            Axis::Transom => "Deze regel bestaat niet meer.",
        }.into())
    }

    /// Every bay keeps some daylight.
    fn check(&self, axis: Axis) -> Result<(), String> {
        let zones = match axis {
            Axis::Mullion => self.column_zones(),
            Axis::Transom => self.row_zones(),
        };
        match zones.iter().position(|(a, b)| b - a < MIN_DAY_MM - 0.05) {
            None => Ok(()),
            Some(i) => Err(match axis {
                Axis::Mullion => format!("Dit past niet: vak {} houdt minder dan {MIN_DAY_MM:.0} mm dagmaat over.", i + 1),
                Axis::Transom => format!("Dit past niet: rij {} van onderen houdt minder dan {MIN_DAY_MM:.0} mm dagmaat over.", i + 1),
            }),
        }
    }
}

fn finite(value: f64) -> Result<f64, String> {
    if value.is_finite() && value > 0.0 { Ok(value) } else { Err("Vul een maat groter dan nul in.".into()) }
}

fn id(text: &str) -> Result<uuid::Uuid, String> {
    text.parse().map_err(|e: uuid::Error| e.to_string())
}

pub fn find<'a>(project: &'a Project, vg: &str) -> Result<&'a Vliesgevel, String> {
    let id = id(vg)?;
    project.vliesgevels.iter().find(|v| v.id == id).ok_or_else(|| "Vliesgevel niet gevonden".into())
}

fn find_mut<'a>(project: &'a mut Project, vg: &str) -> Result<&'a mut Vliesgevel, String> {
    let id = id(vg)?;
    project.vliesgevels.iter_mut().find(|v| v.id == id).ok_or_else(|| "Vliesgevel niet gevonden".into())
}

/// Add a curtain wall from a template, with the next free mark.
pub fn create(project: &mut Project, template: &str, width: f64, height: f64) -> Result<Vliesgevel, String> {
    let (width, height) = (finite(width)?, finite(height)?);
    let mut vg = match template {
        "empty" => grid::create_regular_grid(width, height, width, height),
        "stick_system" => grid::template_stick_system(width, height),
        "unitized" => grid::template_unitized(width, height),
        "shopfront" => grid::template_shopfront(width, height),
        _ => return Err(format!("Onbekend sjabloon: {template}")),
    };
    vg.set_system(Some(NEW_SYSTEM), None, None)?;
    vg.check(Axis::Mullion)?;
    vg.check(Axis::Transom)?;
    vg.mark = (1..).map(|n| format!("VG{n:02}"))
        .find(|mark| project.vliesgevels.iter().all(|v| v.mark != *mark))
        .unwrap_or_default();
    project.vliesgevels.push(vg.clone());
    Ok(vg)
}

pub fn edit(project: &mut Project, vg: &str, edit: FacadeEdit) -> Result<Vliesgevel, String> {
    if let FacadeEdit::Label { mark, .. } = &edit {
        let own = id(vg)?;
        if project.vliesgevels.iter().any(|v| v.id != own && v.mark == mark.trim()) {
            return Err(format!("Merk {} bestaat al.", mark.trim()));
        }
    }
    let vg = find_mut(project, vg)?;
    vg.edit(edit)?;
    Ok(vg.clone())
}

/// Put an earlier state back, for undo and redo.
pub fn restore(project: &mut Project, earlier: Vliesgevel) -> Result<(), String> {
    let place = find_mut(project, &earlier.id.to_string())?;
    *place = earlier;
    Ok(())
}

pub fn remove(project: &mut Project, vg: &str) -> Result<(), String> {
    let id = id(vg)?;
    project.vliesgevels.retain(|v| v.id != id);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wall() -> (Project, String) {
        let mut p = Project::new("Proef", "P1");
        let vg = create(&mut p, "stick_system", 6000.0, 3600.0).unwrap();
        (p, vg.id.to_string())
    }
    fn run(p: &mut Project, id: &str, json: serde_json::Value) -> Result<Vliesgevel, String> {
        edit(p, id, serde_json::from_value(json).unwrap())
    }
    fn kinds(vg: &Vliesgevel, row: usize) -> Vec<CurtainPanelType> {
        (0..vg.num_cols()).map(|c| vg.panel_at(c, row).unwrap().panel_type).collect()
    }

    #[test]
    fn a_system_sets_section_material_and_glass_size() {
        let (mut p, id) = wall();
        let vg = p.vliesgevels[0].clone();
        assert_eq!(vg.system.as_ref().unwrap().id, "reynaers-cw50");
        assert_eq!(vg.mullion_profile.name, "Reynaers CW 50 stijl 50x105");
        let made = |vg: &Vliesgevel| crate::vliesgevel::production::compute_vliesgevel_production(vg);
        let (x, y) = (vg.column_zones()[0], vg.row_zones()[0]);
        let pane = &made(&vg).glass_list[0];
        assert_eq!((pane.width_mm, pane.height_mm), (x.1 - x.0 + 30., y.1 - y.0 + 30.));
        // the width belongs to the system, and so do the depths
        assert!(run(&mut p, &id, serde_json::json!({ "op": "face", "axis": "mullion", "width": 60 })).unwrap_err().contains("50 mm breed"));
        assert!(run(&mut p, &id, serde_json::json!({ "op": "system", "id": "reynaers-cw50", "mullionDepth": 20 })).is_err());
        assert!(run(&mut p, &id, serde_json::json!({ "op": "system", "id": "onbekend" })).is_err());
        let wood = run(&mut p, &id, serde_json::json!({ "op": "system", "id": "raico-therm-hi-50", "mullionDepth": 160, "transomDepth": 120 })).unwrap();
        assert!(matches!(wood.material, crate::kozijn::Material::Wood(_)));
        let bom = made(&wood).bom;
        let of = |c: &str| bom.iter().find(|b| b.category == c).unwrap();
        assert_eq!(of("Klemlijst").description, "RAICO THERM+ H-I 50 013010");
        assert_eq!(of("Klemlijst").quantity, of("Grondprofiel").quantity);
        assert!(of("Schroef grondprofiel").quantity > of("Schroef klemlijst").quantity);
        let none = run(&mut p, &id, serde_json::json!({ "op": "system", "id": null })).unwrap();
        assert!(none.system.is_none() && !none.mullion_profile.name.contains("RAICO"));
        assert!(run(&mut p, &id, serde_json::json!({ "op": "face", "axis": "mullion", "width": 60 })).is_ok());
    }

    #[test]
    fn the_filling_stays_in_place_when_a_member_comes_or_goes() {
        use CurtainPanelType::*;
        let (mut p, id) = wall();
        run(&mut p, &id, serde_json::json!({"op":"panels","cells":[[2,0]],"panelType":"door"})).unwrap();
        run(&mut p, &id, serde_json::json!({"op":"panels","cells":[[0,0]],"panelType":"spandrel_panel"})).unwrap();
        // left of the door: the door moves one column on, the split panel stays a panel
        let vg = run(&mut p, &id, serde_json::json!({"op":"add","axis":"mullion","at":750})).unwrap();
        assert_eq!(kinds(&vg, 0), [SpandrelPanel, SpandrelPanel, Glass, Door, Glass]);
        assert_eq!(vg.panel_at(3, 0).unwrap().opening_direction, Some(OpeningDirection::Left));
        // through the door: one door, not two
        let vg = run(&mut p, &id, serde_json::json!({"op":"add","axis":"mullion","at":4000})).unwrap();
        assert_eq!(kinds(&vg, 0), [SpandrelPanel, SpandrelPanel, Glass, Door, Glass, Glass]);
        // above the door a light of glass
        let vg = run(&mut p, &id, serde_json::json!({"op":"add","axis":"transom","at":1000})).unwrap();
        assert_eq!((kinds(&vg, 0)[3], kinds(&vg, 1)[3], kinds(&vg, 1)[0]), (Door, Glass, SpandrelPanel));
        // merged with the glass left of it, the door remains
        let vg = run(&mut p, &id, serde_json::json!({"op":"remove","axis":"mullion","index":2})).unwrap();
        assert_eq!(kinds(&vg, 0), [SpandrelPanel, SpandrelPanel, Door, Glass, Glass]);
        assert_eq!(vg.panels.len(), 5 * 4);
    }

    #[test]
    fn a_typed_bay_is_made_up_by_the_next_one() {
        let (mut p, id) = wall();
        let vg = run(&mut p, &id, serde_json::json!({"op":"bay","axis":"mullion","index":1,"size":1800})).unwrap();
        assert_eq!(vg.bays(Axis::Mullion), [1500.0, 1800.0, 1200.0, 1500.0]);
        let vg = run(&mut p, &id, serde_json::json!({"op":"bay","axis":"mullion","index":3,"size":1000})).unwrap();
        assert_eq!(vg.bays(Axis::Mullion), [1500.0, 1800.0, 1700.0, 1000.0]);
        let vg = run(&mut p, &id, serde_json::json!({"op":"resize","axis":"mullion","size":7000})).unwrap();
        assert_eq!(vg.bays(Axis::Mullion), [1500.0, 1800.0, 1700.0, 2000.0]);
    }

    #[test]
    fn what_does_not_fit_is_refused_and_changes_nothing() {
        let (mut p, id) = wall();
        let before = serde_json::to_value(find(&p, &id).unwrap()).unwrap();
        for bad in [
            serde_json::json!({"op":"move","axis":"mullion","index":0,"to":3000}),
            serde_json::json!({"op":"move","axis":"mullion","index":0,"to":3500}),
            serde_json::json!({"op":"move","axis":"mullion","index":9,"to":500}),
            serde_json::json!({"op":"add","axis":"mullion","at":1520}),
            serde_json::json!({"op":"add","axis":"transom","at":9000}),
            serde_json::json!({"op":"bay","axis":"mullion","index":0,"size":-5}),
            serde_json::json!({"op":"bay","axis":"transom","index":7,"size":500}),
            serde_json::json!({"op":"resize","axis":"mullion","size":4000}),
            serde_json::json!({"op":"face","axis":"mullion","width":5}),
            serde_json::json!({"op":"divide","axis":"mullion","count":0}),
            serde_json::json!({"op":"divide","axis":"mullion","count":100}),
            serde_json::json!({"op":"panels","cells":[[0,0],[9,9]],"panelType":"door"}),
            serde_json::json!({"op":"label","name":"x","mark":" "}),
        ] {
            assert!(run(&mut p, &id, bad.clone()).is_err(), "{bad}");
            assert_eq!(serde_json::to_value(find(&p, &id).unwrap()).unwrap(), before, "{bad}");
        }
    }

    #[test]
    fn equal_bays_have_equal_panes() {
        let (mut p, id) = wall();
        let vg = run(&mut p, &id, serde_json::json!({"op":"divide","axis":"mullion","count":5})).unwrap();
        let days: Vec<f64> = vg.column_zones().iter().map(|(a, b)| b - a).collect();
        assert!(days.len() == 5 && days.iter().all(|d| (d - 1140.0).abs() < 0.2), "{days:?}");
        assert_eq!(vg.panels.len(), 15);
        let vg = run(&mut p, &id, serde_json::json!({"op":"divide","axis":"transom","count":1})).unwrap();
        assert_eq!((vg.transoms.len(), vg.panels.len()), (0, 5));
    }

    #[test]
    fn a_filling_brings_what_it_needs_and_marks_are_unique() {
        let (mut p, id) = wall();
        let vg = run(&mut p, &id, serde_json::json!({"op":"panels","cells":[[0,0]],"panelType":"openable_window","openingDirection":"right"})).unwrap();
        assert_eq!(vg.panel_at(0, 0).unwrap().opening_direction, Some(OpeningDirection::Right));
        let vg = run(&mut p, &id, serde_json::json!({"op":"panels","cells":[[0,0]],"panelType":"glass"})).unwrap();
        assert_eq!(vg.panel_at(0, 0).unwrap().opening_direction, None);
        assert!(vg.panel_at(0, 0).unwrap().glazing.is_some());

        let second = create(&mut p, "shopfront", 6000.0, 3600.0).unwrap();
        assert_eq!(second.mark, "VG02");
        assert!(run(&mut p, &id, serde_json::json!({"op":"label","name":"Gevel","mark":"VG02"})).is_err());
        remove(&mut p, &id).unwrap();
        assert_eq!(create(&mut p, "empty", 3000.0, 2500.0).unwrap().mark, "VG01");
        let mut earlier = second.clone();
        earlier.name = "Terug".into();
        restore(&mut p, earlier).unwrap();
        assert_eq!(find(&p, &second.id.to_string()).unwrap().name, "Terug");
        assert!(create(&mut p, "raar", 1.0, 1.0).is_err());
    }
}
