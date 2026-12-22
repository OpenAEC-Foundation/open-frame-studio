//! What the IFCX reader finds: cargo run -p ofs-core --example ifcx_openings -- <files>
fn main() -> Result<(), String> {
    if std::env::args().nth(1).as_deref() == Some("--json") {
        let found = ofs_core::import::ifcx::read_files(&std::env::args().skip(2).collect::<Vec<_>>())?;
        println!("{}", serde_json::json!({ "candidates": found.candidates, "fits": found.fits }));
        return Ok(());
    }
    let found = ofs_core::import::ifcx::read_files(&std::env::args().skip(1).collect::<Vec<_>>())?;
    println!("schema {:?}, {} kandidaten, {} vormen", found.schema_version, found.candidates.len(), found.parts.len());
    for c in &found.candidates {
        let p = c.placement.as_ref().unwrap();
        let f = &found.fits[&c.guid];
        println!("{} | {} | {}x{} diep {:?} | {:.1} {:.1} {:.1} @{} | {} | binnen {} | {} lagen | {}", c.kind, c.name, f.width, f.height, f.depth, p.x, p.y, p.z, p.orientation, c.level, c.interior, c.layers.len(), f.note);
    }
    found.notes.iter().for_each(|n| println!("! {n}"));
    Ok(())
}
