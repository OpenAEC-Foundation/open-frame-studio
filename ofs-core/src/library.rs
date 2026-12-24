//! The profile library that comes with the program, for what the core itself
//! has to know of a profile that a project only names.

use std::collections::HashMap;
use std::sync::OnceLock;

/// Every file of `profiles/`; a test keeps the list complete.
const FILES: &[(&str, &str)] = &[
    ("aluminum/generic.json", include_str!("../../profiles/aluminum/generic.json")),
    ("aluminum/reynaers-divider.json", include_str!("../../profiles/aluminum/reynaers-divider.json")),
    ("aluminum/reynaers-sash.json", include_str!("../../profiles/aluminum/reynaers-sash.json")),
    ("aluminum/reynaers.json", include_str!("../../profiles/aluminum/reynaers.json")),
    ("aluminum/schuco.json", include_str!("../../profiles/aluminum/schuco.json")),
    ("pvc/aluplast.json", include_str!("../../profiles/pvc/aluplast.json")),
    ("pvc/deceuninck.json", include_str!("../../profiles/pvc/deceuninck.json")),
    ("pvc/gealan.json", include_str!("../../profiles/pvc/gealan.json")),
    ("pvc/generic.json", include_str!("../../profiles/pvc/generic.json")),
    ("pvc/hebo.json", include_str!("../../profiles/pvc/hebo.json")),
    ("pvc/kommerling.json", include_str!("../../profiles/pvc/kommerling.json")),
    ("pvc/schuco-living.json", include_str!("../../profiles/pvc/schuco-living.json")),
    ("pvc/veka-divider.json", include_str!("../../profiles/pvc/veka-divider.json")),
    ("pvc/veka.json", include_str!("../../profiles/pvc/veka.json")),
    ("wood-aluminum/hout-aluminium.json", include_str!("../../profiles/wood-aluminum/hout-aluminium.json")),
    ("wood/abc-profiel.json", include_str!("../../profiles/wood/abc-profiel.json")),
    ("wood/accoya.json", include_str!("../../profiles/wood/accoya.json")),
    ("wood/glaslatten.json", include_str!("../../profiles/wood/glaslatten.json")),
    ("wood/hardhout-fsc.json", include_str!("../../profiles/wood/hardhout-fsc.json")),
    ("wood/kvt-standaard.json", include_str!("../../profiles/wood/kvt-standaard.json")),
    ("wood/latten.json", include_str!("../../profiles/wood/latten.json")),
    ("wood/leveranciers.json", include_str!("../../profiles/wood/leveranciers.json")),
    ("wood/meranti.json", include_str!("../../profiles/wood/meranti.json")),
    ("wood/naaldhout.json", include_str!("../../profiles/wood/naaldhout.json")),
    ("wood/ontwerp.json", include_str!("../../profiles/wood/ontwerp.json")),
    ("wood/raamhout.json", include_str!("../../profiles/wood/raamhout.json")),
];

/// The Uf (W/m²K) of a library profile, where the library gives one.
pub fn uf(id: &str) -> Option<f64> {
    static UF: OnceLock<HashMap<String, f64>> = OnceLock::new();
    UF.get_or_init(|| {
        let mut all = HashMap::new();
        for (_, text) in FILES {
            let list: Vec<serde_json::Value> = serde_json::from_str(text).unwrap_or_default();
            for p in list {
                if let (Some(id), Some(uf)) = (p["id"].as_str(), p["ufValue"].as_f64().filter(|u| *u > 0.0)) {
                    all.insert(id.to_string(), uf);
                }
            }
        }
        all
    })
    .get(id)
    .copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_file_of_the_library_is_read() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../profiles");
        let mut on_disk = vec![];
        for dir in std::fs::read_dir(&root).unwrap().map(|d| d.unwrap()).filter(|d| d.path().is_dir()) {
            for file in std::fs::read_dir(dir.path()).unwrap().map(|f| f.unwrap()) {
                on_disk.push(format!("{}/{}", dir.file_name().to_string_lossy(), file.file_name().to_string_lossy()));
            }
        }
        on_disk.sort();
        assert_eq!(on_disk, FILES.iter().map(|(name, _)| name.to_string()).collect::<Vec<_>>());
        for (name, text) in FILES {
            assert!(serde_json::from_str::<Vec<serde_json::Value>>(text).is_ok(), "{name}");
        }
        assert_eq!((uf("schuco-aws90si-plus"), uf("kvt-90x139")), (Some(0.71), Some(1.1)));
        assert_eq!((uf("glaslat-15x17"), uf("onbekend")), (None, None));
    }
}
