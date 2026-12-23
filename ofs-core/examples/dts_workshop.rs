//! cargo run -p ofs-core --example dts_workshop -- docs/DTS-montage.ofs
#[cfg(feature = "export")]
fn main() {
    let input = std::path::PathBuf::from(std::env::args_os().nth(1).expect("Projectbestand .ifcx of .ofs"));
    let project = ofs_core::project_file::read(
        &std::fs::read_to_string(&input).unwrap(),
        input.extension().is_some_and(|s| s.eq_ignore_ascii_case("ofs")),
    ).unwrap();
    for (i, k) in project.kozijnen.iter().enumerate() {
        if ofs_core::dts::selected(k).is_none() && !k.frame.edges.get(3).is_some_and(|e|e.hs_study.is_some()) {
            continue;
        }
        let path = input.with_file_name(format!(
            "{}{}.pdf",
            if matches!(input.file_stem().and_then(|v| v.to_str()),Some("Gekoppeld" | "Wagenmallen")) {
                "P"
            } else if input.file_stem().unwrap() == "Beslagstudies" {
                "HS-"
            } else if input.file_stem().unwrap() == "Onderdorpels" {
                "Onderdorpel-"
            } else if input.file_stem().unwrap() == "Dorpelseries" {
                "D"
            } else if input.file_stem().unwrap() == "Specials" {
                "S"
            } else if input.file_stem().unwrap() == "Hefschuif" {
                "H"
            } else if input.file_stem().unwrap() == "Beslag" {
                "B"
            } else {
                "DTS-"
            },
            i + 1
        ));
        ofs_core::export::pdf::generate_workshop_pdf(k, &project, path.to_str().unwrap()).unwrap();
        println!("{}", path.display());
    }
}
#[cfg(not(feature = "export"))]
fn main() {
    panic!("export feature required")
}
