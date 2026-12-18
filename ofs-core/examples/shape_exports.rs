//! Exercise the four export paths using the same designs.
use ofs_core::{
    export::{dxf, gltf, ifc, pdf},
    kozijn::{Kozijn, Project, ShapeType::*},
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
        let path = |ext: &str| format!("{dir}/{name}.{ext}");
        gltf::generate_glb(&k, &path("glb"))?;
        dxf::generate_dxf(&k, &path("dxf"))?;
        pdf::generate_workshop_pdf(&k, &project, &path("pdf"))?;
        ifc::generate_ifc(&k, &path("ifc"))?;
        project.kozijnen.push(k);
    }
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
