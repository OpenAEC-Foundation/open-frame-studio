//! Project-owned work preparation. Revision snapshots retain the production
//! columns of the version that created them, independent of later schema changes.
use crate::kozijn::Project;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use uuid::Uuid;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Workshop {
    #[serde(default, skip_serializing_if="serde_json::Value::is_null")]
    pub operations: serde_json::Value,
    pub version: u32,
    pub revisions: Vec<Revision>,
    pub batches: Vec<Batch>,
    pub planned: BTreeMap<Uuid, u32>,
    pub libraries: Vec<Library>,
    pub assignments: BTreeMap<Uuid, Uuid>,
    pub checks: BTreeMap<Uuid, Check>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Revision {
    pub id: Uuid,
    pub name: String,
    pub date: String,
    pub frames: BTreeMap<Uuid, BTreeMap<String, String>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Batch {
    pub id: Uuid,
    pub frame: Uuid,
    pub order: String,
    pub building: String,
    pub date: String,
    pub baseline: Uuid,
    pub units: Vec<Unit>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Unit {
    pub id: Uuid,
    pub mirrored: bool,
    pub delivered: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessSpec {
    pub source: String,
    pub digest: String,
    pub stock: f64,
    pub kerf: f64,
    pub price: f64,
    pub hourly: f64,
    pub minutes: f64,
    pub max_uw: Option<f64>,
    pub min_day: Option<f64>,
    pub min_vent: Option<f64>,
    pub max_mass: Option<f64>,
    pub glass_mass: Option<f64>,
    pub other_mass: Option<f64>,
    pub hs: Option<crate::hs_study::Input>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Library {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process: Option<ProcessSpec>,
    pub id: Uuid,
    pub supplier: String,
    pub version: String,
    pub material: String,
    pub profile: String,
    pub hardware: String,
    pub machining: String,
    pub limit: f64,
    pub curved: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Check {
    pub reference: String,
    pub reviewer: String,
    pub date: String,
    pub baseline: Uuid,
    pub library: Option<Uuid>,
    pub expected: BTreeMap<String, f64>,
    pub inspected: Vec<String>,
}

impl Project {
    pub fn update_workshop(&mut self, project_id: &str, payload: &str) -> Result<(), String> {
        if self.id.to_string() != project_id {
            return Err("Project is gewijzigd".into());
        }
        let next: Workshop = serde_json::from_str(payload).map_err(|e| e.to_string())?;
        if next.version != self.workshop.as_ref().map_or(0, |w| w.version) + 1 {
            return Err("Verouderde werkvoorbereiding".into());
        }
        let mut ids = HashSet::new();
        let mut totals = BTreeMap::new();
        for b in &next.batches {
            if b.order.trim().is_empty()
                || b.building.trim().is_empty()
                || b.units.is_empty()
                || !ids.insert(b.id)
                || b.units.iter().any(|u| !ids.insert(u.id))
                || !next
                    .revisions
                    .iter()
                    .any(|r| r.id == b.baseline && r.frames.contains_key(&b.frame))
            {
                return Err("Ongeldige deelorder".into());
            }
            let count = totals.entry(b.frame).or_insert(0usize);
            *count += b.units.len();
            if *count > next.planned.get(&b.frame).copied().unwrap_or(0) as usize {
                return Err("Meer exemplaren dan gepland".into());
            }
        }
        for lib in &next.libraries {
            if let Some(s) = &lib.process {
                if let Some(input) = &s.hs {
                    let mount = input.mount.as_ref().ok_or("Beslagset zonder montage.")?;
                    let jig = mount.jig.as_ref().ok_or("Beslagset zonder ordermal.")?;
                    let mut study = crate::hs_study::calculate(input);
                    if let Some(issue) = study.issue {
                        return Err(issue);
                    }
                    if !(48.0..=180.).contains(&jig.depth)
                        || !(jig.stile >= 32.)
                        || !(16.0..=jig.stile - 16.).contains(&mount.spindle)
                        || mount
                            .clearance
                            .is_some_and(|v| input.system != "gu" || v < 1.)
                        || input.system == "si" && jig.depth != 92.
                        || input.system == "ro" && !matches!(mount.roller_slot, Some([22., _]))
                    {
                        return Err(
                            "Controleer doorsnede en montagereferentie van de fabrieksmal.".into(),
                        );
                    }
                    crate::hs_study::tooling::prepare(&mut study, jig.stile, jig.depth)?;
                }
                if s.source.trim().is_empty()
                    || s.source.len() > 512
                    || (!s.digest.is_empty()
                        && (s.digest.len() != 64
                            || !s.digest.bytes().all(|b| b.is_ascii_hexdigit())))
                    || !(1.0..=100000.).contains(&s.stock)
                    || !(0.0..s.stock).contains(&s.kerf)
                    || [s.price, s.hourly, s.minutes]
                        .iter()
                        .any(|&v| !(0.0..=1e7).contains(&v))
                    || [s.max_mass, s.glass_mass, s.max_uw, s.min_day, s.min_vent]
                        .into_iter()
                        .flatten()
                        .any(|v| v <= 0.)
                    || s.other_mass.is_some_and(|v| v < 0.)
                {
                    return Err(
                        "Controleer bron, handelslengte, tarieven, gewichten en beslagset.".into(),
                    );
                }
            }
            if !ids.insert(lib.id)
                || lib.limit <= 0.0
                || lib.supplier.trim().is_empty()
                || lib.version.trim().is_empty()
                || lib.profile.trim().is_empty()
            {
                return Err("Ongeldige fabrieksversie".into());
            }
        }
        for revision in &next.revisions {
            if !ids.insert(revision.id) || revision.name.trim().is_empty() {
                return Err("Ongeldige revisie".into());
            }
        }
        self.workshop = Some(next);
        Ok(())
    }
}
