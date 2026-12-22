//! Reproduce the 3032 coordination trial. No source project is bundled.
use ofs_core::{
    export::ifc::{generate_project_ifc_with_lod, LodLevel},
    import::ifc_import::parse_ifc_file,
    kozijn::{PanelType, Project},
};
fn main() -> Result<(), String> {
    let a: Vec<_> = std::env::args().collect();
    if a.len() != 3 {
        return Err("Gebruik: ifc_return bron.ifc uitvoermap".into());
    }
    let model = parse_ifc_file(&a[1])?;
    let mut p = Project::new("Retourproef begane grond", "3032");
    for (tag, width, color, light) in [
        ("2224271", 67., "RAL6009", true),
        ("2242252", 55., "RAL7016", false),
        ("2309118", 67., "RAL3005", true),
    ] {
        let c = model
            .candidates
            .iter()
            .find(|c| c.tag == tag)
            .ok_or("Onbekend merk")?;
        if !c.interior || !c.operation.starts_with("SINGLE_SWING_") {
            return Err(format!("Onverwachte deur {:?}", c));
        }
        let mut k = c.to_kozijn(1)?;
        println!("{} {} {} {}", tag, c.guid, c.operation, c.level);
        k.name = format!("Retourproef {} · houten binnenkozijn", tag);
        k.frame.outer_width = c.width.unwrap().round() - 10.;
        k.frame.outer_height = c.height.unwrap().round() - 135.;
        k.frame.frame_width = width;
        k.frame.frame_depth = 114.;
        k.frame.profile.name = format!("Proefprofiel {}x114", width);
        k.frame.profile.id = format!("proef-{}x114", width);
        k.frame.profile_snapshot = None;
        k.frame.sill_profile = Some(k.frame.profile.clone());
        k.frame.color_outside = color.into();
        k.frame.color_inside = "RAL9010".into();
        k.fit_grid_to_frame();
        if light {
            k.add_row(225.);
            k.cells[0].change_panel_type(PanelType::FixedGlass, &k.frame);
            k.cells[1].change_panel_type(PanelType::Door, &k.frame);
            k.studio["cells"] = serde_json::json!({"1":k.studio["cells"]["0"]});
        }
        for c in &mut k.cells {
            c.glazing.glass_type = "Proefglas 8 mm".into();
            c.glazing.thickness_mm = 8.;
            c.glazing.panes = vec![ofs_core::kozijn::Pane {
                pane_type: "float".into(),
                thickness_mm: 8.,
            }];
            c.glazing.ug_value = 5.7;
            if c.panel_type == PanelType::Door {
                c.sash_profile = Some(ofs_core::profile::ProfileRef {
                    id: "proef-deur-95x40".into(),
                    name: "Deurhout proef 95x40".into(),
                });
                c.sash_width = Some(95.);
                c.sash_depth = Some(40.);
            }
        }
        p.kozijnen.push(k);
    }
    let dir = std::path::Path::new(&a[2]);
    std::fs::write(
        dir.join("3032-proef.ifcx"),
        ofs_core::project_file::write(&p).unwrap(),
    )
    .map_err(|e| e.to_string())?;
    generate_project_ifc_with_lod(
        &p,
        &dir.join("3032-OFS.ifc").to_string_lossy(),
        LodLevel::Lod300,
    )
}
