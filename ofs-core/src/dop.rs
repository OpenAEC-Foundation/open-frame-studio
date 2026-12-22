//! Declaration of Performance (DoP) generation — module 6 (compliance depth).
//!
//! Produces a CPR (Construction Products Regulation 305/2011) Declaration of
//! Performance for a kozijn under the harmonised standard EN 14351-1
//! (windows and external pedestrian doorsets). The declared performances are
//! aggregated from the existing thermal and performance-classification logic;
//! fields that require manufacturer/notified-body input (which OFS does not
//! model) are emitted as clearly-marked placeholders to be completed.

use serde::{Deserialize, Serialize};

use crate::kozijn::{Kozijn, Material, PanelType, WoodType};
use crate::profile::ProfileDefinition;

/// What the maker declares, from their own type tests. An empty field is not
/// declared: the DoP then says NPD.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Declaration {
    pub manufacturer: String,
    pub address: String,
    pub notified_body: String,
    /// The report of the type test the classes come from.
    pub report: String,
    pub water: String,
    pub wind: String,
    pub air: String,
    pub sound: String,
    pub burglar: String,
    pub impact: String,
    pub safety_devices: String,
    /// The largest size the report covers, in mm; 0: not given.
    pub max_width_mm: f64,
    pub max_height_mm: f64,
}

impl Declaration {
    fn texts(&mut self) -> [&mut String; 11] {
        [&mut self.manufacturer, &mut self.address, &mut self.notified_body, &mut self.report, &mut self.water, &mut self.wind,
            &mut self.air, &mut self.sound, &mut self.burglar, &mut self.impact, &mut self.safety_devices]
    }

    fn covers(&self, kozijn: &Kozijn) -> bool {
        let within = |size: f64, most: f64| most <= 0.0 || size <= most + 0.5;
        within(kozijn.frame.outer_width, self.max_width_mm) && within(kozijn.frame.outer_height, self.max_height_mm)
    }
}

impl crate::kozijn::Project {
    /// Keeps what the maker declares, or (without it) takes it away.
    pub fn set_declaration(&mut self, json: Option<&str>) -> Result<(), String> {
        let Some(json) = json else {
            self.declaration = None;
            return Ok(());
        };
        let mut d: Declaration = serde_json::from_str(json).map_err(|e| format!("Ongeldige prestatiegegevens: {e}"))?;
        for text in d.texts() {
            *text = text.trim().to_string();
            if text.chars().count() > 200 {
                return Err("Prestatiegegevens: ten hoogste 200 tekens per veld".into());
            }
        }
        if [d.max_width_mm, d.max_height_mm].iter().any(|v| !v.is_finite() || !(0.0..=20_000.0).contains(v)) {
            return Err("Prestatiegegevens: geef een geteste maat tussen 0 en 20000 mm".into());
        }
        let classes = [&d.water, &d.wind, &d.air, &d.sound, &d.burglar, &d.impact, &d.safety_devices];
        if d.report.is_empty() && classes.iter().any(|c| !c.is_empty()) {
            return Err("Prestatiegegevens: noem het testrapport waar de klassen uit komen".into());
        }
        self.declaration = Some(d);
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DopCharacteristic {
    /// Essential characteristic (Dutch label).
    pub characteristic: String,
    /// Declared performance / class, or "NPD" (No Performance Determined).
    pub performance: String,
    /// Reference test/classification standard.
    pub standard: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeclarationOfPerformance {
    pub dop_number: String,
    pub product_type: String,
    pub kozijn_mark: String,
    pub kozijn_name: String,
    pub intended_use: String,
    pub harmonised_standard: String,
    pub avcp_system: String,
    pub notified_body: String,
    pub manufacturer: String,
    pub material: String,
    pub width_mm: f64,
    pub height_mm: f64,
    pub declared_uw: f64,
    pub characteristics: Vec<DopCharacteristic>,
    pub conformity_statement: String,
    /// What still has to be filled in or judged before it can be signed.
    #[serde(default)]
    pub open_points: Vec<String>,
}

fn material_label(m: &Material) -> String {
    match m {
        Material::Wood(w) => match w {
            WoodType::Meranti => "Hout (Meranti)",
            WoodType::Accoya => "Hout (Accoya)",
            WoodType::Vuren => "Hout (Vuren)",
            WoodType::Eiken => "Hout (Eiken)",
        }
        .to_string(),
        Material::Aluminum => "Aluminium".to_string(),
        Material::Pvc => "Kunststof (PVC)".to_string(),
        Material::WoodAluminum => "Hout-aluminium".to_string(),
    }
}

/// Whether any cell is an external pedestrian door (affects intended use wording).
fn has_door(kozijn: &Kozijn) -> bool {
    kozijn.cells.iter().any(|c| matches!(c.panel_type, PanelType::Door))
}

/// Generate a draft Declaration of Performance for the given kozijn.
///
/// Classes of a test are never worked out from the drawing: they are the
/// maker's, or NPD. Only Uw is calculated.
pub fn generate_dop(kozijn: &Kozijn, profiles: &[ProfileDefinition], declared: Option<&Declaration>) -> DeclarationOfPerformance {
    let thermal = crate::thermal::calculate_uw(kozijn, profiles);
    let uw = thermal.uw_value;
    let d = declared.cloned().unwrap_or_default();
    let covered = d.covers(kozijn);
    let class = |text: &str| if text.is_empty() || !covered { "NPD".to_string() } else { text.to_string() };
    let mut open_points = thermal.notes.clone();
    for (text, what) in [(&d.manufacturer, "de fabrikant"), (&d.address, "het adres van de fabrikant"), (&d.notified_body, "de aangemelde instantie"), (&d.report, "het testrapport")] {
        if text.is_empty() {
            open_points.push(format!("Vul {what} in"));
        }
    }
    if !covered {
        open_points.push(format!("Dit kozijn is groter dan de geteste maat ({:.0} x {:.0} mm): de klassen gelden hier niet", d.max_width_mm, d.max_height_mm));
    }

    let material = material_label(&kozijn.frame.material);
    let type_label = kozijn
        .cells
        .first()
        .map(|c| c.panel_type.label_nl())
        .unwrap_or("Kozijn");
    let product_type = format!("{} — {}", material, type_label);

    let intended_use = if has_door(kozijn) {
        "Ramen en buitendeuren voor gebruik in gebouwen (EN 14351-1)".to_string()
    } else {
        "Ramen voor gebruik in gebouwen (EN 14351-1)".to_string()
    };

    let characteristics = vec![
        DopCharacteristic {
            characteristic: "Waterdichtheid".into(),
            performance: class(&d.water),
            standard: "EN 1027 / EN 12208".into(),
        },
        DopCharacteristic {
            characteristic: "Weerstand tegen windbelasting".into(),
            performance: class(&d.wind),
            standard: "EN 12211 / EN 12210".into(),
        },
        DopCharacteristic {
            characteristic: "Luchtdoorlatendheid".into(),
            performance: class(&d.air),
            standard: "EN 1026 / EN 12207".into(),
        },
        DopCharacteristic {
            characteristic: "Warmtegeleidingscoëfficiënt (Uw)".into(),
            performance: format!("{:.2} W/m\u{00b2}K", uw),
            standard: "EN ISO 10077-1".into(),
        },
        DopCharacteristic {
            characteristic: "Luchtgeluidsisolatie (Rw)".into(),
            performance: class(&d.sound),
            standard: "EN ISO 717-1".into(),
        },
        DopCharacteristic {
            characteristic: "Inbraakwerendheid".into(),
            performance: class(&d.burglar),
            standard: "EN 1627".into(),
        },
        DopCharacteristic {
            characteristic: "Draagvermogen veiligheidsvoorzieningen".into(),
            performance: class(&d.safety_devices),
            standard: "EN 14351-1".into(),
        },
        DopCharacteristic {
            characteristic: "Stootvastheid".into(),
            performance: class(&d.impact),
            standard: "EN 13049".into(),
        },
        DopCharacteristic {
            characteristic: "Gevaarlijke stoffen".into(),
            performance: "Geen (NPD)".into(),
            standard: "EN 14351-1".into(),
        },
    ];

    DeclarationOfPerformance {
        dop_number: format!("OFS-DoP-{}", kozijn.mark),
        product_type,
        kozijn_mark: kozijn.mark.clone(),
        kozijn_name: kozijn.name.clone(),
        intended_use,
        harmonised_standard: "EN 14351-1:2006+A2:2016".into(),
        avcp_system: "Systeem 3".into(),
        notified_body: if d.notified_body.is_empty() { "[Aangemelde instantie / NB-nummer invullen]".into() } else if d.report.is_empty() { d.notified_body.clone() } else { format!("{} (rapport {})", d.notified_body, d.report) },
        manufacturer: if d.manufacturer.is_empty() { "[Fabrikantgegevens invullen]".into() } else { [&d.manufacturer, &d.address].iter().filter(|t| !t.is_empty()).map(|t| t.as_str()).collect::<Vec<_>>().join(", ") },
        material,
        width_mm: kozijn.frame.outer_width,
        height_mm: kozijn.frame.outer_height,
        declared_uw: (uw * 100.0).round() / 100.0,
        characteristics,
        conformity_statement:
            "De prestaties van het hierboven omschreven product zijn conform de \
             aangegeven prestaties. Deze prestatieverklaring wordt verstrekt onder de \
             uitsluitende verantwoordelijkheid van de fabrikant (CPR 305/2011, art. 4)."
                .into(),
        open_points,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kozijn::Kozijn;

    #[test]
    fn dop_has_essential_characteristics() {
        let k = Kozijn::new("Test", "T01", 1000.0, 1500.0);
        let dop = generate_dop(&k, &[], None);

        assert_eq!(dop.dop_number, "OFS-DoP-T01");
        assert_eq!(dop.harmonised_standard, "EN 14351-1:2006+A2:2016");
        // Uw must be one of the declared characteristics.
        assert!(dop
            .characteristics
            .iter()
            .any(|c| c.characteristic.contains("Uw")));
        // EN 14351-1 minimum set: water, wind, air, thermal present.
        assert!(dop.characteristics.len() >= 6);
        assert!(dop.declared_uw > 0.0);
        assert_eq!(dop.width_mm, 1000.0);
    }

    #[test]
    fn classes_come_from_the_maker_and_only_within_the_tested_size() {
        let mut p = crate::kozijn::Project::new("Proef", "P1");
        let k = Kozijn::new("Test", "T01", 1000.0, 1500.0);
        let water = |d: &DeclarationOfPerformance| d.characteristics[0].performance.clone();
        assert_eq!(water(&generate_dop(&k, &[], None)), "NPD", "nothing is worked out from the drawing");
        assert!(p.set_declaration(Some(r#"{"water":"9A"}"#)).is_err(), "a class asks for its report");
        p.set_declaration(Some(r#"{"manufacturer":"Fabriek","address":"Werkplaats 1","notifiedBody":"NB 0000","report":"R-1","water":" 9A ","maxWidthMm":1200,"maxHeightMm":1600}"#)).unwrap();
        let dop = generate_dop(&k, &[], p.declaration.as_ref());
        assert_eq!((water(&dop).as_str(), dop.manufacturer.as_str()), ("9A", "Fabriek, Werkplaats 1"));
        let big = generate_dop(&Kozijn::new("Groot", "T02", 1300.0, 1500.0), &[], p.declaration.as_ref());
        assert_eq!(water(&big), "NPD");
        assert!(big.open_points.iter().any(|t| t.contains("geteste maat")));
        let back: crate::kozijn::Project = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(back.declaration, p.declaration);
    }

    #[test]
    fn door_changes_intended_use() {
        let mut k = Kozijn::new("Deur", "D01", 1000.0, 2300.0);
        k.cells[0].panel_type = PanelType::Door;
        let dop = generate_dop(&k, &[], None);
        assert!(dop.intended_use.contains("buitendeuren"));
    }
}
