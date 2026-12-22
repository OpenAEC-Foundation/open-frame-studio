//! Exercise the export paths using the same designs: every frame shape, the
//! arched specials and the free layout. `scripts/check-ifc-geometry.py` reads
//! the IFC files with a second, independent program.
use ofs_core::{
    export::{dxf, gltf, ifc, pdf},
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
    ifc::generate_project_ifc_with_lod(
        &project,
        &format!("{dir}/Vormproef.ifc"),
        ifc::LodLevel::Lod300,
    )?;
    std::fs::write(
        format!("{dir}/Vormproef.ofs"),
        serde_json::to_string_pretty(&project).unwrap(),
    )
    .map_err(|e| e.to_string())
}

fn write(k: &Kozijn, project: &Project, dir: &str) -> Result<(), String> {
    let path = |ext: &str| format!("{dir}/{}.{ext}", k.name);
    gltf::generate_glb(k, &path("glb"))?;
    dxf::generate_dxf(k, &path("dxf"))?;
    pdf::generate_workshop_pdf(k, project, &path("pdf"))?;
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
    vec![gable, free, stepped, arch_layout, horseshoe, tracery, whiplash, bent, drawn, leaves]
}
