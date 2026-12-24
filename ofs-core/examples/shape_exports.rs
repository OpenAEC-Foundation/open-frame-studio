//! Exercise the export paths using the same designs: every frame shape, the
//! arched specials and the free layout. `scripts/check-ifc-geometry.py` reads
//! the IFC files with a second, independent program.
use ofs_core::{
    export::{dxf, gltf, ifc, ifcx, pdf},
    kozijn::{Kozijn, OpeningDirection, PanelType, Project, ShapeType::*},
    layout::VakNode,
};
fn main() -> Result<(), String> {
    let dir = std::env::args().nth(1).ok_or("Kies een uitvoermap")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut project = Project::new("Vormproef", "V01");
    for (i, shape) in [
        Arched,
        Round,
        Elliptical,
        Triangle,
        Trapezoid,
        ArchedTrapezoid,
        Polygon,
    ]
    .into_iter()
    .enumerate()
    {
        let name = format!("{shape:?}");
        let mut k = Kozijn::new(&name, &format!("V{}", i + 1), 1400., 1400.);
        k.placement.x = i as f64 * 1650.;
        k.frame.shape.shape_type = shape;
        if shape == Elliptical {
            k.frame.outer_height = 1000.;
            k.frame.shape.ellipse_ry = Some(500.);
            k.fit_grid_to_frame();
        }
        k.frame.shape.left_angle = Some(82.);
        k.frame.shape.right_angle = Some(85.);
        k.frame.shape.arch_height = Some(260.);
        if shape == Polygon {
            k.frame.shape.polygon_points = Some(vec![
                [0., 1400.],
                [0., 410.],
                [210., 180.],
                [980., 0.],
                [1400., 300.],
                [1400., 1400.],
            ]);
        }
        if shape == Arched {
            k.ornaments = serde_json::from_str(
                r#"[{"kind":"iris","size":560,"x":700,"y":500,"rotation":0}]"#,
            )
            .unwrap();
            k.add_column(610.);
        }
        write(&k, &project, &dir)?;
        project.kozijnen.push(k);
    }
    for (i, mut k) in specials().into_iter().enumerate() {
        k.placement.x = i as f64 * 2700.;
        k.placement.y = 3000.;
        write(&k, &project, &dir)?;
        project.kozijnen.push(k);
    }
    let mut fixed = project.clone();
    fixed.kozijnen.retain(|k| k.vakken().iter().all(|(_, c)| c.panel_type == PanelType::FixedGlass));
    ifc::generate_ifc_type_library(&fixed, &format!("{dir}/Typebibliotheek.ifc"))?;
    ifc::generate_ifc_parts_project(&project, &format!("{dir}/Onderdelen.ifc"))?;
    ifcx::generate_ifcx(&project, &format!("{dir}/Onderdelen.ifcx"))?;
    // the same pair for plain frames, which name their parts in another way
    let mut plain = Project::new("Rechthoekig", "R01");
    for (i, orientation) in [0., 90., 33.].into_iter().enumerate() {
        let mut k = Kozijn::new("Rechthoekig", &format!("R{}", i + 1), 2400., 1500.);
        k.add_column(1100.);
        k.add_row(600.);
        k.placement.x = i as f64 * 4000.;
        k.placement.z = 850.;
        k.placement.orientation = orientation;
        if i == 2 {
            k.cells[0].panel_type = PanelType::Turn;
            k.cells[0].opening_direction = Some(OpeningDirection::Left);
        }
        plain.kozijnen.push(k);
    }
    // carved timber where the members are the plain ones
    let mut k = specials().remove(0);
    k.placement.y = 3000.;
    plain.kozijnen.push(k);
    ifc::generate_ifc_parts_project(&plain, &format!("{dir}/Rechthoekig.ifc"))?;
    ifcx::generate_ifcx(&plain, &format!("{dir}/Rechthoekig.ifcx"))?;
    ifc::generate_project_ifc_with_lod(
        &project,
        &format!("{dir}/Vormproef-LOD300.ifc"),
        ifc::LodLevel::Lod300,
    )?;
    // The editable project contains individual members and panes. Compare all
    // of them with the parts IFC, in addition to the LOD300 check above.
    ifc::generate_ifc_parts_project(&project, &format!("{dir}/Vormproef.ifc"))?;
    let saved = ofs_core::project_file::write(&project)?;
    let opened = ofs_core::project_file::read(&saved, false)?;
    assert_eq!(opened.kozijnen.len(), project.kozijnen.len());
    assert_eq!(ofs_core::project_file::write(&opened)?, saved);
    std::fs::write(format!("{dir}/Vormproef.ifcx"), saved)
    .map_err(|e| e.to_string())
}

fn write(k: &Kozijn, project: &Project, dir: &str) -> Result<(), String> {
    let path = |ext: &str| format!("{dir}/{}.{ext}", k.name);
    gltf::generate_glb(k, &path("glb"))?;
    dxf::generate_dxf(k, &path("dxf"))?;
    pdf::generate_workshop_pdf(k, project, &path("pdf"))?;
    if !k.carvings.is_empty() {
        std::fs::write(path("freesbanen.dxf"), ofs_core::carved_parts::dxf(k)?).map_err(|e| e.to_string())?;
    }
    ifc::generate_ifc(k, &path("ifc"))
}

/// What a plain grid in a plain shape does not show.
fn specials() -> Vec<Kozijn> {
    let layout = |json: &str| serde_json::from_str::<VakNode>(json).unwrap();
    let arched = |name: &str, mark: &str| {
        let mut k = Kozijn::new(name, mark, 1800., 1900.);
        k.frame.shape.shape_type = Arched;
        k.frame.shape.arch_height = Some(700.);
        k
    };
    let mut gable = Kozijn::new("Puntgevel", "V8", 1200., 1800.);
    gable.frame.shape.shape_type = Polygon;
    gable.frame.shape.polygon_points =
        Some(vec![[0., 1800.], [1200., 1800.], [1200., 600.], [600., 0.], [0., 600.]]);
    gable.add_column(500.);
    gable.add_row(700.);

    let mut free = Kozijn::new("Vrije indeling", "V9", 2400., 2400.);
    free.layout = Some(layout(r#"{"kind":"split","direction":"row","children":[
        {"size":950,"node":{"kind":"leaf","vulling":{"type":"deur","doorKind":"enkel","hingeSide":"links"}}},
        {"size":1250,"node":{"kind":"split","direction":"column","children":[
            {"size":800,"node":{"kind":"leaf","vulling":{"type":"raam","openType":"draaikiep","hingeSide":"rechts"}}},
            {"size":1400,"node":{"kind":"leaf","vulling":{"type":"glas"}}}]}}]}"#));

    let mut stepped = Kozijn::new("Melkmeisje", "V10", 2000., 2300.);
    stepped.layout = Some(layout(r#"{"kind":"split","direction":"row","children":[
        {"size":900,"node":{"kind":"leaf","vulling":{"type":"deur","doorKind":"enkel","hingeSide":"links"}}},
        {"size":1000,"node":{"kind":"split","direction":"column","children":[
            {"size":1300,"node":{"kind":"leaf","vulling":{"type":"glas"}}},
            {"size":900,"node":{"kind":"leaf","vulling":{"type":"buiten"}}}]}}]}"#));

    let mut arch_layout = arched("Boog vrije indeling", "V11");
    arch_layout.layout = Some(layout(r#"{"kind":"split","direction":"column","children":[
        {"size":800,"node":{"kind":"leaf","vulling":{"type":"glas"}}},
        {"size":1000,"node":{"kind":"split","direction":"row","children":[
            {"size":800,"node":{"kind":"leaf","vulling":{"type":"glas"}}},
            {"size":800,"node":{"kind":"leaf","vulling":{"type":"raam","openType":"draai","hingeSide":"links"}}}]}}]}"#));

    let mut horseshoe = arched("Hoefijzer", "V12");
    horseshoe.add_row(900.);
    horseshoe.set_inner_arch_as(Some(300.), true).unwrap();

    let mut tracery = arched("Vorktracering", "V13");
    tracery.add_column(850.);
    tracery.add_row(1000.);
    tracery.set_sub_arches(true).unwrap();

    let mut whiplash = arched("Zweepslag", "V14");
    whiplash.add_column(600.);
    whiplash.set_whiplash(Some(120.)).unwrap();

    let turn = |k: &mut Kozijn, cell: usize, hinge: OpeningDirection| {
        k.cells[cell].panel_type = PanelType::Turn;
        k.cells[cell].opening_direction = Some(hinge);
    };
    let mut bent = arched("Zweepslag met tussendorpel", "V15");
    bent.add_column(850.);
    bent.add_row(1200.);
    bent.set_whiplash(Some(70.)).unwrap();
    turn(&mut bent, 0, OpeningDirection::Left);

    let mut drawn = Kozijn::new("Getekende stijl", "V16", 1500., 2000.);
    drawn.add_column(700.);
    drawn.add_row(1200.);
    drawn.set_mullion_path(0, &[[0., 0.], [90., 0.3], [-40., 0.7], [10., 1.]]).unwrap();
    turn(&mut drawn, 1, OpeningDirection::Right);

    let mut leaves = arched("Vorktracering met ramen", "V17");
    leaves.add_column(850.);
    leaves.add_row(900.);
    leaves.set_sub_arches(true).unwrap();
    turn(&mut leaves, 2, OpeningDirection::Left);
    turn(&mut leaves, 3, OpeningDirection::Right);

    let mut carved = Kozijn::new("Sierkozijn", "V18", 1200., 1600.);
    carved
        .set_trim_parts(r#"[{"kind":"cap","material":"meranti","widthMm":1320,"heightMm":260,"thicknessMm":28,"x":-60,"y":-260,"outline":[[0,1],[0,0.6],[0.5,0],[1,0.6],[1,1]]},
            {"kind":"console","material":"meranti","widthMm":80,"heightMm":160,"thicknessMm":70,"x":0,"y":1600,"quantity":2}]"#)
        .unwrap();
    let square = "[[0.1,0.1],[0.9,0.1],[0.9,0.9],[0.1,0.9],[0.1,0.1]]";
    carved
        .set_carvings(&format!(r#"[{{"on":"trim","index":0,"technique":"cut_out","paths":[{square}],"repeat":3,"marginMm":95}},
            {{"on":"trim","index":1,"depthMm":6,"toolMm":4,"paths":[{square}]}},
            {{"on":"frame_top","depthMm":2.5,"paths":[[[0,1],[0.5,0],[1,1]]],"aspect":2}}]"#))
        .unwrap();

    let wave = (0..=40).map(|i| { let t = i as f64 / 40.; format!("[{t},{}]", 0.5 + 0.45 * (t * std::f64::consts::TAU).sin()) }).collect::<Vec<_>>().join(",");
    let motif = |on: &str, rest: &str| format!(r#"{{"on":"{on}","depthMm":6,"toolMm":4,"marginMm":12,"aspect":2{rest}}}"#);
    let mut timber = Kozijn::new("Snijwerk in het hout", "V19", 1200., 1600.);
    timber.add_column(500.);
    timber
        .set_carvings(&format!("[{},{},{}]", motif("frame_top", &format!(r#","paths":[[{wave}],{square}]"#)), motif("frame_left", &format!(r#","paths":[[{wave}]]"#)), motif("frame_bottom", &format!(r#","technique":"cut_out","paths":[{square}]"#))))
        .unwrap();
    let mut arc = arched("Snijwerk in de boog", "V20");
    arc.set_carvings(&format!("[{},{}]", motif("frame_arc", &format!(r#","paths":[[{wave}]]"#)), motif("frame_right", &format!(r#","paths":[{square}]"#)))).unwrap();
    vec![timber, arc, gable, free, stepped, arch_layout, horseshoe, tracery, whiplash, bent, drawn, leaves, carved]
}
