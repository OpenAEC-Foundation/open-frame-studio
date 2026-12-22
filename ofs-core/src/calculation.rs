use serde::{Deserialize, Serialize};

use crate::kozijn::{Kozijn, Material, Project, WoodType};
use crate::production::{compute_production_data, ProductionData};

// ── NL-SfB Classification ──────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NlSfbClassification {
    pub code: String,
    pub description: String,
}

pub fn classify_nl_sfb(kozijn: &Kozijn) -> NlSfbClassification {
    let (code, desc) = match &kozijn.frame.material {
        Material::Wood(_) => ("31.21", "Buitenkozijnen, -ramen, -deuren; hout"),
        Material::Aluminum => ("31.22", "Buitenkozijnen, -ramen, -deuren; aluminium"),
        Material::Pvc => ("31.23", "Buitenkozijnen, -ramen, -deuren; kunststof"),
        Material::WoodAluminum => ("31.24", "Buitenkozijnen, -ramen, -deuren; hout-aluminium"),
    };
    NlSfbClassification {
        code: code.into(),
        description: desc.into(),
    }
}

// ── Price Table ────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PriceTable {
    /// Profile price per running meter (EUR/m)
    pub profile_price_per_m: PriceByMaterial,
    /// Glass price per m2 (EUR/m2)
    pub glass_price_per_m2: f64,
    /// Hardware cost per operable cell (EUR)
    pub hardware_cost_per_cell: f64,
    /// Panel price per m2 (EUR/m2)
    pub panel_price_per_m2: f64,
    /// Gasket price per running meter (EUR/m)
    pub gasket_price_per_m: f64,
    /// Labor rate (EUR/hour)
    pub labor_rate_per_hour: f64,
    /// Surface treatment price per m2 (EUR/m2, 0 if not applicable)
    pub surface_treatment_per_m2: f64,
    /// Glazing bar (roede) price per running meter (EUR/m), material only
    #[serde(default = "default_roede_price_per_m")]
    pub roede_price_per_m: f64,
    /// Hours to make and fix one glazing bar; a bent one takes
    /// [`CURVED_BAR_FACTOR`] times as long
    #[serde(default = "default_roede_hours_per_bar")]
    pub roede_hours_per_bar: f64,
    /// Hours to saw, plane and fix one ornamental part (sierdeel)
    #[serde(default = "default_trim_hours_per_part")]
    pub trim_hours_per_part: f64,
    /// Hours per meter of carving line cut as a relief
    #[serde(default = "default_carving_relief_hours_per_m")]
    pub carving_relief_hours_per_m: f64,
    /// Hours per meter of carving line sawn out (fretwork)
    #[serde(default = "default_carving_cutout_hours_per_m")]
    pub carving_cutout_hours_per_m: f64,
}

fn default_roede_price_per_m() -> f64 { 4.00 }
fn default_roede_hours_per_bar() -> f64 { 0.15 }
fn default_trim_hours_per_part() -> f64 { 0.75 }
fn default_carving_relief_hours_per_m() -> f64 { 1.50 }
fn default_carving_cutout_hours_per_m() -> f64 { 0.50 }

/// A bent glazing bar takes this many times the hours of a straight one.
pub const CURVED_BAR_FACTOR: f64 = 3.0;

/// The timber in one meter of the profile the per-meter prices are for
/// (67 x 114 mm), in dm3. The blank of an ornamental part is priced by its
/// volume at the same timber price.
pub const PROFILE_DM3_PER_M: f64 = 0.67 * 1.14 * 10.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PriceByMaterial {
    pub wood_meranti: f64,
    pub wood_accoya: f64,
    pub wood_vuren: f64,
    pub wood_eiken: f64,
    pub aluminum: f64,
    pub pvc: f64,
    pub wood_aluminum: f64,
}

impl PriceByMaterial {
    pub fn get(&self, material: &Material) -> f64 {
        match material {
            Material::Wood(WoodType::Meranti) => self.wood_meranti,
            Material::Wood(WoodType::Accoya) => self.wood_accoya,
            Material::Wood(WoodType::Vuren) => self.wood_vuren,
            Material::Wood(WoodType::Eiken) => self.wood_eiken,
            Material::Aluminum => self.aluminum,
            Material::Pvc => self.pvc,
            Material::WoodAluminum => self.wood_aluminum,
        }
    }

    /// The price per meter of the timber an ornamental part names
    /// (`meranti`, `Eiken`); `None` for a name that is no timber of the table.
    pub fn of_timber(&self, name: &str) -> Option<f64> {
        match name.trim().to_lowercase().as_str() {
            "meranti" => Some(self.wood_meranti),
            "accoya" => Some(self.wood_accoya),
            "vuren" => Some(self.wood_vuren),
            "eiken" => Some(self.wood_eiken),
            _ => None,
        }
    }
}

impl Default for PriceTable {
    fn default() -> Self {
        Self {
            profile_price_per_m: PriceByMaterial {
                wood_meranti: 12.50,
                wood_accoya: 22.00,
                wood_vuren: 8.00,
                wood_eiken: 30.00,
                aluminum: 18.00,
                pvc: 10.00,
                wood_aluminum: 28.00,
            },
            glass_price_per_m2: 45.00,
            hardware_cost_per_cell: 85.00,
            panel_price_per_m2: 55.00,
            gasket_price_per_m: 1.50,
            labor_rate_per_hour: 55.00,
            surface_treatment_per_m2: 18.00,
            roede_price_per_m: default_roede_price_per_m(),
            roede_hours_per_bar: default_roede_hours_per_bar(),
            trim_hours_per_part: default_trim_hours_per_part(),
            carving_relief_hours_per_m: default_carving_relief_hours_per_m(),
            carving_cutout_hours_per_m: default_carving_cutout_hours_per_m(),
        }
    }
}

impl PriceTable {
    /// Every rate by its name in the file.
    fn rates(&self) -> [(&'static str, f64); 18] {
        let p = &self.profile_price_per_m;
        [
            ("profilePricePerM.woodMeranti", p.wood_meranti),
            ("profilePricePerM.woodAccoya", p.wood_accoya),
            ("profilePricePerM.woodVuren", p.wood_vuren),
            ("profilePricePerM.woodEiken", p.wood_eiken),
            ("profilePricePerM.aluminum", p.aluminum),
            ("profilePricePerM.pvc", p.pvc),
            ("profilePricePerM.woodAluminum", p.wood_aluminum),
            ("glassPricePerM2", self.glass_price_per_m2),
            ("hardwareCostPerCell", self.hardware_cost_per_cell),
            ("panelPricePerM2", self.panel_price_per_m2),
            ("gasketPricePerM", self.gasket_price_per_m),
            ("laborRatePerHour", self.labor_rate_per_hour),
            ("surfaceTreatmentPerM2", self.surface_treatment_per_m2),
            ("roedePricePerM", self.roede_price_per_m),
            ("roedeHoursPerBar", self.roede_hours_per_bar),
            ("trimHoursPerPart", self.trim_hours_per_part),
            ("carvingReliefHoursPerM", self.carving_relief_hours_per_m),
            ("carvingCutoutHoursPerM", self.carving_cutout_hours_per_m),
        ]
    }

    /// A rate is a number that is not negative.
    pub fn validate(&self) -> Result<(), String> {
        match self.rates().iter().find(|(_, rate)| !rate.is_finite() || *rate < 0.0) {
            Some((name, rate)) => Err(format!("Ongeldige prijstabel: {name} is {rate}")),
            None => Ok(()),
        }
    }

    /// Read a table someone entered; one with a negative rate is refused.
    pub fn from_json(json: &str) -> Result<Self, String> {
        let table: Self = serde_json::from_str(json).map_err(|e| format!("Ongeldige prijstabel: {}", e))?;
        table.validate()?;
        Ok(table)
    }

    /// The table a project is priced with: the one handed along (the rates
    /// that apply according to the caller), else the project's own, else the
    /// standard rates.
    pub fn for_project(project: &Project, given_json: Option<&str>) -> Result<Self, String> {
        match given_json {
            Some(json) => Self::from_json(json),
            None => Ok(project.price_table.clone().unwrap_or_default()),
        }
    }
}

impl Project {
    /// Give the project rates of its own (`Some`), or let it follow the
    /// rates of the computer it is opened on again (`None`).
    pub fn set_price_table(&mut self, json: Option<&str>) -> Result<(), String> {
        self.price_table = match json {
            Some(json) => Some(PriceTable::from_json(json)?),
            None => None,
        };
        Ok(())
    }
}

/// Quick estimate for one standard rectangular, fixed timber frame at catalogue rates.
pub fn estimate_fixed_frame(width_mm: f64, height_mm: f64) -> Option<CostEstimate> {
    use crate::validation::{MAX_HEIGHT, MAX_WIDTH, MIN_HEIGHT, MIN_WIDTH};

    if !(MIN_WIDTH..=MAX_WIDTH).contains(&width_mm)
        || !(MIN_HEIGHT..=MAX_HEIGHT).contains(&height_mm)
    {
        return None;
    }
    let frame = Kozijn::new("Fixed frame", "K01", width_mm, height_mm);
    Some(estimate_cost(&frame, &PriceTable::default()))
}

// ── Cost Estimation ────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CostEstimate {
    pub nl_sfb: NlSfbClassification,
    pub material_cost: f64,
    pub glass_cost: f64,
    pub hardware_cost: f64,
    pub gasket_cost: f64,
    pub panel_cost: f64,
    pub surface_treatment_cost: f64,
    /// The material of the ornamental work (#17): the blanks of the
    /// ornamental parts and the glazing bars. Its labour is in `labor_cost`.
    #[serde(default)]
    pub ornament_cost: f64,
    /// The hours of `labor_hours` that go into ornamental parts, glazing
    /// bars and carving.
    #[serde(default)]
    pub ornament_hours: f64,
    pub labor_hours: f64,
    pub labor_cost: f64,
    pub total_cost: f64,
    pub line_items: Vec<CostLineItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CostLineItem {
    pub nl_sfb_code: String,
    pub description: String,
    pub quantity: f64,
    pub unit: String,
    pub unit_price: f64,
    pub total: f64,
}

/// Estimate labor hours based on kozijn complexity.
fn estimate_labor_hours(kozijn: &Kozijn, _production: &ProductionData) -> f64 {
    let num_cells = kozijn.cells.len();
    let num_operable = kozijn.cells.iter()
        .filter(|c| c.panel_type.is_operable())
        .count();

    // Base: 1 hour per kozijn + 0.5 per cell + 1.0 per operable cell
    let fabrication = 1.0 + (num_cells as f64 * 0.5) + (num_operable as f64 * 1.0);

    // Surface treatment: 0.3 hours per m2
    let outer_area_m2 = (kozijn.frame.outer_width * kozijn.frame.outer_height) / 1e6;
    let treatment = if matches!(kozijn.frame.material, Material::Wood(_) | Material::WoodAluminum) {
        outer_area_m2 * 0.3
    } else {
        0.0
    };

    // Assembly: 0.5 hours per kozijn + 0.25 per cell
    let assembly = 0.5 + (num_cells as f64 * 0.25);

    fabrication + treatment + assembly
}

/// The hours the ornamental work takes (#17): each ornamental part, each
/// glazing bar (a bent one longer) and the carving by the meter its cutter
/// travels, a relief slower than fretwork.
fn estimate_ornament_hours(production: &ProductionData, prices: &PriceTable) -> f64 {
    let parts: f64 = production.trim_list.iter().map(|p| p.quantity as f64).sum::<f64>() * prices.trim_hours_per_part;
    let bars: f64 = production
        .roede_list
        .iter()
        .map(|r| r.quantity as f64 * if r.curved { CURVED_BAR_FACTOR } else { 1.0 })
        .sum::<f64>()
        * prices.roede_hours_per_bar;
    let fretwork = crate::carving::CarvingTechnique::CutOut.label_nl();
    let carving: f64 = production
        .carving_list
        .iter()
        .map(|c| {
            let rate = if c.technique == fretwork { prices.carving_cutout_hours_per_m } else { prices.carving_relief_hours_per_m };
            c.path_length_mm / 1000.0 * rate
        })
        .sum();
    parts + bars + carving
}

/// Compute a cost estimate for a single kozijn.
/// The estimate of every frame of the project with how many there are of it.
pub fn estimate_project(project: &crate::kozijn::Project, prices: &PriceTable) -> Vec<(CostEstimate, usize)> {
    project.kozijnen.iter().map(|k| (estimate_cost(k, prices), crate::ifc_marks::count(k))).collect()
}

pub fn estimate_cost(kozijn: &Kozijn, prices: &PriceTable) -> CostEstimate {
    let nl_sfb = classify_nl_sfb(kozijn);
    let production = compute_production_data(kozijn);

    let mut line_items = Vec::new();

    // Profile material cost
    let total_profile_m: f64 = production.cut_list.iter()
        .map(|c| c.gross_length_mm * c.quantity as f64 / 1000.0)
        .sum();
    let profile_price = prices.profile_price_per_m.get(&kozijn.frame.material);
    let material_cost = total_profile_m * profile_price;
    line_items.push(CostLineItem {
        nl_sfb_code: nl_sfb.code.clone(),
        description: format!("Profiel {}", production.kozijn_mark),
        quantity: total_profile_m,
        unit: "m".into(),
        unit_price: profile_price,
        total: material_cost,
    });

    // Glass cost
    let total_glass_m2: f64 = production.glass_list.iter()
        .map(|g| g.area_m2 * g.quantity as f64)
        .sum();
    let glass_cost = total_glass_m2 * prices.glass_price_per_m2;
    if total_glass_m2 > 0.0 {
        line_items.push(CostLineItem {
            nl_sfb_code: nl_sfb.code.clone(),
            description: "Beglazing".into(),
            quantity: total_glass_m2,
            unit: "m2".into(),
            unit_price: prices.glass_price_per_m2,
            total: glass_cost,
        });
    }

    // Hardware cost
    let operable_count = kozijn.cells.iter()
        .filter(|c| c.panel_type.is_operable())
        .count() as f64;
    let hardware_cost = operable_count * prices.hardware_cost_per_cell;
    if operable_count > 0.0 {
        line_items.push(CostLineItem {
            nl_sfb_code: nl_sfb.code.clone(),
            description: "Hang- en sluitwerk".into(),
            quantity: operable_count,
            unit: "stuks".into(),
            unit_price: prices.hardware_cost_per_cell,
            total: hardware_cost,
        });
    }

    // Gasket cost
    let total_gasket_m: f64 = production.gasket_list.iter()
        .map(|g| g.length_mm * g.quantity as f64 / 1000.0)
        .sum();
    let gasket_cost = total_gasket_m * prices.gasket_price_per_m;
    line_items.push(CostLineItem {
        nl_sfb_code: nl_sfb.code.clone(),
        description: "Afdichtingsrubber".into(),
        quantity: total_gasket_m,
        unit: "m".into(),
        unit_price: prices.gasket_price_per_m,
        total: gasket_cost,
    });

    // Panel cost
    let total_panel_m2: f64 = production.panel_list.iter()
        .map(|p| (p.width_mm * p.height_mm / 1e6) * p.quantity as f64)
        .sum();
    let panel_cost = total_panel_m2 * prices.panel_price_per_m2;
    if total_panel_m2 > 0.0 {
        line_items.push(CostLineItem {
            nl_sfb_code: nl_sfb.code.clone(),
            description: "Panelen".into(),
            quantity: total_panel_m2,
            unit: "m2".into(),
            unit_price: prices.panel_price_per_m2,
            total: panel_cost,
        });
    }

    // Surface treatment
    let outer_area_m2 = (kozijn.frame.outer_width * kozijn.frame.outer_height) / 1e6;
    let surface_treatment_cost = if matches!(kozijn.frame.material, Material::Wood(_) | Material::WoodAluminum) {
        let cost = outer_area_m2 * prices.surface_treatment_per_m2;
        line_items.push(CostLineItem {
            nl_sfb_code: nl_sfb.code.clone(),
            description: "Oppervlaktebehandeling".into(),
            quantity: outer_area_m2,
            unit: "m2".into(),
            unit_price: prices.surface_treatment_per_m2,
            total: cost,
        });
        cost
    } else {
        0.0
    };

    // Ornamental work (#17): the blanks of the ornamental parts by their
    // volume, each at the price of its own timber (a timber the table does
    // not know: that of the frame), and the glazing bars by the meter.
    let mut ornament_cost = 0.0;
    let frame_timber = prices.profile_price_per_m.get(&kozijn.frame.material);
    let mut trim_by_price: Vec<(f64, String, f64)> = Vec::new();
    for part in &production.trim_list {
        let known = prices.profile_price_per_m.of_timber(&part.material);
        let per_dm3 = known.unwrap_or(frame_timber) / PROFILE_DM3_PER_M;
        let timber = if known.is_some() { part.material.trim().to_lowercase() } else { String::new() };
        match trim_by_price.iter_mut().find(|(_, t, _)| *t == timber) {
            Some(line) => line.2 += part.volume_dm3,
            None => trim_by_price.push((per_dm3, timber, part.volume_dm3)),
        }
    }
    for (per_dm3, timber, volume) in trim_by_price {
        let total = volume * per_dm3;
        ornament_cost += total;
        line_items.push(CostLineItem {
            nl_sfb_code: nl_sfb.code.clone(),
            description: if timber.is_empty() { "Sierdelen (hout)".into() } else { format!("Sierdelen (hout, {timber})") },
            quantity: volume,
            unit: "dm3".into(),
            unit_price: per_dm3,
            total,
        });
    }
    let roede_m: f64 = production.roede_list.iter().map(|r| r.length_mm * r.quantity as f64 / 1000.0).sum();
    if roede_m > 0.0 {
        let total = roede_m * prices.roede_price_per_m;
        ornament_cost += total;
        line_items.push(CostLineItem {
            nl_sfb_code: nl_sfb.code.clone(),
            description: "Roeden".into(),
            quantity: roede_m,
            unit: "m".into(),
            unit_price: prices.roede_price_per_m,
            total,
        });
    }

    // Labor: the frame itself, and the ornamental work on its own line
    let ornament_hours = estimate_ornament_hours(&production, prices);
    let frame_hours = estimate_labor_hours(kozijn, &production);
    let labor_hours = frame_hours + ornament_hours;
    let labor_cost = labor_hours * prices.labor_rate_per_hour;
    line_items.push(CostLineItem {
        nl_sfb_code: nl_sfb.code.clone(),
        description: "Arbeid (fabricage + assemblage)".into(),
        quantity: frame_hours,
        unit: "uur".into(),
        unit_price: prices.labor_rate_per_hour,
        total: frame_hours * prices.labor_rate_per_hour,
    });
    if ornament_hours > 0.0 {
        line_items.push(CostLineItem {
            nl_sfb_code: nl_sfb.code.clone(),
            description: "Arbeid sierwerk (sierdelen, roeden, snijwerk)".into(),
            quantity: ornament_hours,
            unit: "uur".into(),
            unit_price: prices.labor_rate_per_hour,
            total: ornament_hours * prices.labor_rate_per_hour,
        });
    }

    let total_cost = material_cost + glass_cost + hardware_cost
        + gasket_cost + panel_cost + surface_treatment_cost + ornament_cost + labor_cost;

    CostEstimate {
        nl_sfb,
        material_cost,
        glass_cost,
        hardware_cost,
        gasket_cost,
        panel_cost,
        surface_treatment_cost,
        ornament_cost,
        ornament_hours,
        labor_hours,
        labor_cost,
        total_cost,
        line_items,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kozijn::Kozijn;

    #[test]
    fn test_nl_sfb_classification() {
        let k = Kozijn::new("Test", "T01", 900.0, 1400.0);
        let class = classify_nl_sfb(&k);
        assert_eq!(class.code, "31.21");
    }

    #[test]
    fn test_cost_estimate_basic() {
        let k = Kozijn::new("Test", "T01", 900.0, 1400.0);
        let prices = PriceTable::default();
        let estimate = estimate_cost(&k, &prices);

        assert!(estimate.total_cost > 0.0, "Total cost should be positive");
        assert!(estimate.material_cost > 0.0, "Material cost should be positive");
        assert!(estimate.glass_cost > 0.0, "Glass cost should be positive");
        assert_eq!(estimate.hardware_cost, 0.0, "Fixed glass should have no hardware cost");
        assert!(estimate.labor_hours > 0.0, "Labor hours should be positive");
        assert!(!estimate.line_items.is_empty());

        // All line items should have NL-SfB code
        for item in &estimate.line_items {
            assert_eq!(item.nl_sfb_code, "31.21");
        }
    }

    /// Ornamental parts, glazing bars and carving are priced (#17): the
    /// blanks by their volume at the price of their timber, the bars by the
    /// meter, and the work on a line of its own.
    #[test]
    fn ornamental_work_is_priced() {
        let line = |estimate: &CostEstimate, what: &str| {
            estimate.line_items.iter().find(|i| i.description == what).map(|i| (i.quantity, i.total))
        };
        let prices = PriceTable::default();
        let mut k = Kozijn::new("Sier", "K07", 1000.0, 1400.0);
        let plain = estimate_cost(&k, &prices);
        assert_eq!((plain.ornament_cost, plain.ornament_hours), (0.0, 0.0));
        assert!(plain.line_items.iter().all(|i| !i.description.contains("ier") && i.description != "Roeden"));

        // a cap of eiken and two consoles of a timber the table does not know
        k.set_trim_parts(
            r#"[{"kind":"cap","material":"Eiken","widthMm":1000,"heightMm":200,"thicknessMm":50,"x":0,"y":-200},
                {"kind":"console","material":"iroko","widthMm":100,"heightMm":200,"thicknessMm":50,"x":0,"y":1400,"quantity":2}]"#,
        )
        .unwrap();
        let trimmed = estimate_cost(&k, &prices);
        let (oak_dm3, oak) = line(&trimmed, "Sierdelen (hout, eiken)").expect("the cap, at the price of eiken");
        assert!((oak_dm3 - 10.0).abs() < 1e-9);
        assert!((oak - 10.0 * prices.profile_price_per_m.wood_eiken / PROFILE_DM3_PER_M).abs() < 1e-9);
        let (other_dm3, other) = line(&trimmed, "Sierdelen (hout)").expect("the consoles, at the price of the frame's timber");
        assert!((other_dm3 - 2.0).abs() < 1e-9);
        assert!((other - 2.0 * prices.profile_price_per_m.get(&k.frame.material) / PROFILE_DM3_PER_M).abs() < 1e-9);
        assert!((trimmed.ornament_cost - oak - other).abs() < 1e-9);
        // three parts to make
        assert!((trimmed.ornament_hours - 3.0 * prices.trim_hours_per_part).abs() < 1e-9);
        assert!((trimmed.labor_hours - plain.labor_hours - trimmed.ornament_hours).abs() < 1e-9);
        assert!((trimmed.total_cost - plain.total_cost - trimmed.ornament_cost - trimmed.ornament_hours * prices.labor_rate_per_hour).abs() < 1e-6);
        // the line items add up to the total
        assert!((trimmed.line_items.iter().map(|i| i.total).sum::<f64>() - trimmed.total_cost).abs() < 1e-6);

        // glazing bars by the meter, each bar a piece of work
        k.set_cell_roeden(0, r#"{"pattern":"grid","vertical":1,"horizontal":2}"#).unwrap();
        let barred = estimate_cost(&k, &prices);
        let (metres, bars) = line(&barred, "Roeden").expect("glazing bars");
        assert!(metres > 0.0 && (bars - metres * prices.roede_price_per_m).abs() < 1e-9);
        let count = crate::production::compute_production_data(&k).roede_list.len() as f64;
        assert!(count >= 3.0);
        assert!((barred.ornament_hours - trimmed.ornament_hours - count * prices.roede_hours_per_bar).abs() < 1e-9);

        // carving by the meter its cutter travels; a relief is slower than fretwork
        k.set_carvings(r#"[{"on":"trim","index":0,"paths":[[[0,0],[1,1]]],"repeat":1,"marginMm":10}]"#).unwrap();
        let relief = estimate_cost(&k, &prices);
        let travel = crate::production::compute_production_data(&k).carving_list[0].path_length_mm / 1000.0;
        assert!(travel > 0.0);
        assert!((relief.ornament_hours - barred.ornament_hours - travel * prices.carving_relief_hours_per_m).abs() < 1e-9);
        k.set_carvings(r#"[{"on":"trim","index":0,"technique":"cut_out","paths":[[[0,0],[1,1]]],"repeat":1,"marginMm":10}]"#).unwrap();
        let fretwork = estimate_cost(&k, &prices);
        assert!((fretwork.ornament_hours - barred.ornament_hours - travel * prices.carving_cutout_hours_per_m).abs() < 1e-9);
        assert!(line(&fretwork, "Arbeid sierwerk (sierdelen, roeden, snijwerk)").is_some());

        // a price table saved before reads, with the standard rates for ornamental work
        let mut old = serde_json::to_value(&prices).unwrap();
        for key in ["roedePricePerM", "roedeHoursPerBar", "trimHoursPerPart", "carvingReliefHoursPerM", "carvingCutoutHoursPerM"] {
            assert!(old.as_object_mut().unwrap().remove(key).is_some(), "{key}");
        }
        let read: PriceTable = serde_json::from_value(old).unwrap();
        assert_eq!(read.roede_price_per_m, prices.roede_price_per_m);
    }

    /// A project can carry rates of its own: they travel in its file, and
    /// a file without them stays as it was.
    #[test]
    fn a_project_keeps_its_own_rates() {
        let mut project = Project::new("Tarieven", "P1");
        project.kozijnen.push(Kozijn::new("Test", "T01", 900.0, 1400.0));
        let plain = serde_json::to_value(&project).unwrap();
        assert!(plain.get("priceTable").is_none(), "no rates of its own: nothing in the file");
        let reread: Project = serde_json::from_value(plain.clone()).unwrap();
        assert_eq!(reread.price_table, None);
        assert_eq!(serde_json::to_value(&reread).unwrap(), plain, "an older file stays the same");

        let mut own = PriceTable::default();
        own.labor_rate_per_hour = 72.5;
        own.profile_price_per_m.wood_meranti = 14.0;
        project.set_price_table(Some(&serde_json::to_string(&own).unwrap())).unwrap();
        let saved = serde_json::to_string(&project).unwrap();
        assert!(saved.contains("\"priceTable\""));
        let opened: Project = serde_json::from_str(&saved).unwrap();
        assert_eq!(opened.price_table, Some(own.clone()));

        // rates saved before the ornamental work read with the standard ones
        let mut old = serde_json::to_value(&opened).unwrap();
        let rates = old["priceTable"].as_object_mut().unwrap();
        for key in ["roedePricePerM", "roedeHoursPerBar", "trimHoursPerPart", "carvingReliefHoursPerM", "carvingCutoutHoursPerM"] {
            assert!(rates.remove(key).is_some(), "{key}");
        }
        let older: Project = serde_json::from_value(old).unwrap();
        assert_eq!(older.price_table, Some(own));

        // invalid rates are refused and leave the project as it was
        let mut negative = serde_json::to_value(PriceTable::default()).unwrap();
        negative["glassPricePerM2"] = serde_json::json!(-1.0);
        let mut text = serde_json::to_value(PriceTable::default()).unwrap();
        text["laborRatePerHour"] = serde_json::json!("veel");
        for wrong in [negative.to_string(), text.to_string(), "{}".into(), "null".into()] {
            assert!(project.set_price_table(Some(&wrong)).is_err(), "{wrong}");
            assert_eq!(serde_json::to_string(&project).unwrap(), saved);
        }
        let mut endless = PriceTable::default();
        endless.gasket_price_per_m = f64::INFINITY;
        assert!(endless.validate().is_err());
        endless.gasket_price_per_m = f64::NAN;
        assert!(endless.validate().is_err());
        assert!(PriceTable::default().validate().is_ok());

        // and the project can let go of them again
        project.set_price_table(None).unwrap();
        assert_eq!(serde_json::to_value(&project).unwrap(), plain);
    }

    /// Rates of one's own change the total; the table that is handed along
    /// goes before that of the project, and that before the standard.
    #[test]
    fn own_rates_change_the_total() {
        let mut project = Project::new("Tarieven", "P1");
        project.kozijnen.push(Kozijn::new("Test", "T01", 900.0, 1400.0));
        let total = |table: &PriceTable| estimate_cost(&project.kozijnen[0], table);
        let standard = total(&PriceTable::default());

        let mut dear = PriceTable::default();
        dear.labor_rate_per_hour += 10.0;
        let dearer = total(&dear);
        assert_eq!(dearer.labor_hours, standard.labor_hours);
        assert!((dearer.total_cost - standard.total_cost - 10.0 * standard.labor_hours).abs() < 1e-9);
        let mut glass = PriceTable::default();
        glass.glass_price_per_m2 *= 2.0;
        assert!((total(&glass).total_cost - standard.total_cost - standard.glass_cost).abs() < 1e-9);

        assert_eq!(PriceTable::for_project(&project, None).unwrap(), PriceTable::default());
        let dear_json = serde_json::to_string(&dear).unwrap();
        assert_eq!(PriceTable::for_project(&project, Some(&dear_json)).unwrap(), dear);
        project.set_price_table(Some(&serde_json::to_string(&glass).unwrap())).unwrap();
        assert_eq!(PriceTable::for_project(&project, None).unwrap(), glass);
        assert_eq!(PriceTable::for_project(&project, Some(&dear_json)).unwrap(), dear);
        assert!(PriceTable::for_project(&project, Some("{\"glassPricePerM2\":-4}")).is_err());
    }

    /// A door whose leaf holds a panel is priced as a panel, not as glass (#14).
    #[test]
    fn a_door_with_a_panel_is_priced_as_a_panel() {
        let line = |estimate: &CostEstimate, what: &str| {
            estimate.line_items.iter().find(|i| i.description == what).map(|i| i.quantity)
        };
        let mut door = Kozijn::new("Deur", "D01", 1000.0, 2300.0);
        door.cells[0].panel_type = crate::kozijn::PanelType::Door;
        let glazed = estimate_cost(&door, &PriceTable::default());
        let glass = line(&glazed, "Beglazing").expect("a glazed door has glass");
        assert_eq!(line(&glazed, "Panelen"), None);

        door.cells[0].panel_filling = Some(crate::panel_filling::PanelFilling::default());
        let closed = estimate_cost(&door, &PriceTable::default());
        assert_eq!(line(&closed, "Beglazing"), None);
        let panel = line(&closed, "Panelen").expect("a closed door has a panel");
        assert!((panel - glass).abs() < 1e-9, "{panel} m2 of panel for {glass} m2 of glass");
    }
}
