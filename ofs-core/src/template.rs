use serde::{Deserialize, Serialize};
use crate::kozijn::Material;
use crate::profile::ProfileRef;

/// A kozijn sjabloon (template) that defines all profiles for a complete frame.
/// Equivalent to MatrixKozijn's "Merk Sjabloon" — one click assigns all profiles.
///
/// It is also the kozijn's profile set (profielset): a profile per member
/// role — frame head / stiles / sill, mullion and transom, sash head / stiles
/// / bottom rail. `Kozijn::apply_profile_set` assigns every role, and a
/// kozijn that carries its set gives new dividers and sashes the set's
/// profiles.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KozijnSjabloon {
    pub id: String,
    pub name: String,
    pub description: String,
    pub material: Material,
    pub profile_series: String,

    // Frame profiles per KVT position
    /// A: Stijl links/rechts (vertical frame members)
    pub stijl_profile: ProfileRef,
    /// Bovendorpel (top rail)
    pub bovendorpel_profile: ProfileRef,
    /// C: Onderdorpel (bottom sill, with slope)
    pub onderdorpel_profile: ProfileRef,
    /// B: Tussenstijl (mullion, typically wider for double sponning)
    pub tussenstijl_profile: ProfileRef,
    /// D: Tussendorpel (transom)
    pub tussendorpel_profile: ProfileRef,

    // Sash profiles
    /// R: Raamhout (window sash wood)
    pub raamhout_profile: ProfileRef,
    /// Deurhout (door wood, typically heavier)
    pub deurhout_profile: ProfileRef,

    /// Sash head rail (bovenregel). `None` = the sash side profile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raamhout_top_profile: Option<ProfileRef>,
    /// Sash bottom rail (onderregel, e.g. with a water nose). `None` = the
    /// sash side profile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raamhout_bottom_profile: Option<ProfileRef>,
    /// Door leaf bottom rail. `None` = the door side profile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deurhout_bottom_profile: Option<ProfileRef>,

    // Accessories
    /// Glaslat (glass bead)
    pub glaslat_profile: ProfileRef,
    /// Spouwlat (cavity batten)
    pub spouwlat_profile: ProfileRef,

    // Defaults
    pub default_glazing: GlazingPreset,
    pub color_inside: String,
    pub color_outside: String,

    // Derived dimensions (for quick access without profile lookup)
    pub frame_width: f64,
    pub frame_depth: f64,
    pub sash_width: f64,
    pub sash_depth: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GlazingPreset {
    pub glass_type: String,
    pub thickness_mm: f64,
    pub ug_value: f64,
    pub spacer_type: String,
}

impl Default for GlazingPreset {
    fn default() -> Self {
        Self {
            glass_type: "HR++".into(),
            thickness_mm: 24.0,
            ug_value: 1.0,
            spacer_type: "warm-edge".into(),
        }
    }
}

/// Built-in sjablonen
fn divider_article(id: &str) -> ProfileRef {
    crate::profile::DividerArticle::CATALOG.iter().find(|a| a.id == id)
        .expect("T-profile from built-in template must exist in the profile catalogue").reference()
}

pub fn builtin_sjablonen() -> Vec<KozijnSjabloon> {
    vec![
        KozijnSjabloon {
            id: "standaard-67-meranti".into(),
            name: "Standaard 67mm Meranti".into(),
            description: "Standaard houten kozijn, 67mm serie, Meranti. Geschikt voor HR++ beglazing.".into(),
            material: Material::Wood(crate::kozijn::WoodType::Meranti),
            profile_series: "67".into(),
            stijl_profile: ProfileRef { id: "wood-meranti-67x114".into(), name: "Meranti 67x114mm".into() },
            bovendorpel_profile: ProfileRef { id: "wood-meranti-67x114".into(), name: "Meranti 67x114mm".into() },
            onderdorpel_profile: ProfileRef { id: "wood-meranti-67x150".into(), name: "Meranti 67x114mm (onderdorpel)".into() },
            tussenstijl_profile: ProfileRef { id: "wood-meranti-67x114".into(), name: "Meranti 67x114mm".into() },
            tussendorpel_profile: ProfileRef { id: "wood-meranti-67x114".into(), name: "Meranti 67x114mm".into() },
            // Raamhout: KVT-draaikiep 69x90 (zichtdeel 55). "54x67" bestaat niet — kleinste KVT is 54x78.
            raamhout_profile: ProfileRef { id: "raamhout-69x90".into(), name: "Raamhout 69x90mm (draaikiep)".into() },
            deurhout_profile: ProfileRef { id: "deurhout-studie-114x67".into(), name: "Deurhout 114 × 67 mm (studie)".into() },
            glaslat_profile: ProfileRef { id: "glaslat-17x17".into(), name: "Glaslat 17x17mm".into() },
            spouwlat_profile: ProfileRef { id: "spouwlat-22x100".into(), name: "Spouwlat 22x100mm".into() },
            raamhout_top_profile: None,
            raamhout_bottom_profile: None,
            deurhout_bottom_profile: None,
            default_glazing: GlazingPreset::default(),
            color_inside: "RAL9010".into(),
            color_outside: "RAL9010".into(),
            frame_width: 67.0,
            frame_depth: 114.0,
            sash_width: 69.0,
            sash_depth: 90.0,
        },
        KozijnSjabloon {
            id: "standaard-67-accoya".into(),
            name: "Standaard 67mm Accoya".into(),
            description: "Duurzaam houten kozijn, 67mm serie, Accoya. Rot-bestendig, geschikt voor HR++.".into(),
            material: Material::Wood(crate::kozijn::WoodType::Accoya),
            profile_series: "67".into(),
            stijl_profile: ProfileRef { id: "wood-accoya-67x114".into(), name: "Accoya 67x114mm".into() },
            bovendorpel_profile: ProfileRef { id: "wood-accoya-67x114".into(), name: "Accoya 67x114mm".into() },
            onderdorpel_profile: ProfileRef { id: "wood-accoya-67x114-dorpel".into(), name: "Accoya 67x114mm (onderdorpel)".into() },
            tussenstijl_profile: ProfileRef { id: "wood-accoya-67x114".into(), name: "Accoya 67x114mm".into() },
            tussendorpel_profile: ProfileRef { id: "wood-accoya-67x114".into(), name: "Accoya 67x114mm".into() },
            raamhout_profile: ProfileRef { id: "raamhout-69x90".into(), name: "Raamhout 69x90mm (draaikiep)".into() },
            deurhout_profile: ProfileRef { id: "deurhout-studie-114x67".into(), name: "Deurhout 114 × 67 mm (studie)".into() },
            glaslat_profile: ProfileRef { id: "glaslat-17x17".into(), name: "Glaslat 17x17mm".into() },
            spouwlat_profile: ProfileRef { id: "spouwlat-22x100".into(), name: "Spouwlat 22x100mm".into() },
            raamhout_top_profile: None,
            raamhout_bottom_profile: None,
            deurhout_bottom_profile: None,
            default_glazing: GlazingPreset::default(),
            color_inside: "RAL9010".into(),
            color_outside: "RAL9010".into(),
            frame_width: 67.0,
            frame_depth: 114.0,
            sash_width: 69.0,
            sash_depth: 90.0,
        },
        KozijnSjabloon {
            id: "zwaar-78-meranti".into(),
            name: "Zwaar 78mm Meranti".into(),
            description: "Zwaar kozijn, 78mm serie. Geschikt voor HR+++ triple beglazing.".into(),
            material: Material::Wood(crate::kozijn::WoodType::Meranti),
            profile_series: "78".into(),
            stijl_profile: ProfileRef { id: "wood-meranti-67x114".into(), name: "Meranti 78x114mm".into() },
            bovendorpel_profile: ProfileRef { id: "wood-meranti-67x114".into(), name: "Meranti 78x114mm".into() },
            onderdorpel_profile: ProfileRef { id: "wood-meranti-67x139-dorpel".into(), name: "Meranti 67x139mm (onderdorpel zwaar)".into() },
            tussenstijl_profile: ProfileRef { id: "wood-meranti-90x114-tussenstijl".into(), name: "Meranti 90x114mm (tussenstijl)".into() },
            tussendorpel_profile: ProfileRef { id: "wood-meranti-67x114".into(), name: "Meranti 78x114mm".into() },
            raamhout_profile: ProfileRef { id: "raamhout-78x90".into(), name: "Raamhout 78x90mm (triple)".into() },
            deurhout_profile: ProfileRef { id: "deurhout-studie-114x67".into(), name: "Deurhout 114 × 67 mm (studie)".into() },
            glaslat_profile: ProfileRef { id: "glaslat-17x28".into(), name: "Glaslat 17x28mm".into() },
            spouwlat_profile: ProfileRef { id: "spouwlat-22x120".into(), name: "Spouwlat 22x120mm".into() },
            raamhout_top_profile: None,
            raamhout_bottom_profile: None,
            deurhout_bottom_profile: None,
            default_glazing: GlazingPreset {
                glass_type: "HR+++".into(),
                thickness_mm: 36.0,
                ug_value: 0.7,
                spacer_type: "super-spacer".into(),
            },
            color_inside: "RAL9010".into(),
            color_outside: "RAL9010".into(),
            frame_width: 78.0,
            frame_depth: 114.0,
            sash_width: 78.0,
            sash_depth: 90.0,
        },
        KozijnSjabloon {
            id: "passief-90-meranti".into(),
            name: "Passief 90mm Meranti".into(),
            description: "Passiefhuis kozijn, 90mm serie. Triple HR+++ glas, maximale isolatie.".into(),
            material: Material::Wood(crate::kozijn::WoodType::Meranti),
            profile_series: "90".into(),
            stijl_profile: ProfileRef { id: "wood-meranti-67x114".into(), name: "Meranti 90x114mm".into() },
            bovendorpel_profile: ProfileRef { id: "wood-meranti-67x114".into(), name: "Meranti 90x114mm".into() },
            onderdorpel_profile: ProfileRef { id: "wood-meranti-67x139-dorpel".into(), name: "Meranti 67x139mm (onderdorpel zwaar)".into() },
            tussenstijl_profile: ProfileRef { id: "wood-meranti-90x114-tussenstijl".into(), name: "Meranti 90x114mm (tussenstijl)".into() },
            tussendorpel_profile: ProfileRef { id: "wood-meranti-67x114".into(), name: "Meranti 90x114mm".into() },
            raamhout_profile: ProfileRef { id: "raamhout-78x90".into(), name: "Raamhout 78x90mm (triple)".into() },
            deurhout_profile: ProfileRef { id: "deurhout-studie-114x67".into(), name: "Deurhout 114 × 67 mm (studie)".into() },
            glaslat_profile: ProfileRef { id: "glaslat-20x34-5".into(), name: "Glaslat 20x34,5mm".into() },
            spouwlat_profile: ProfileRef { id: "spouwlat-22x140".into(), name: "Spouwlat 22x140mm".into() },
            raamhout_top_profile: None,
            raamhout_bottom_profile: None,
            deurhout_bottom_profile: None,
            default_glazing: GlazingPreset {
                glass_type: "Triple".into(),
                thickness_mm: 44.0,
                ug_value: 0.5,
                spacer_type: "super-spacer".into(),
            },
            color_inside: "RAL9010".into(),
            color_outside: "RAL9010".into(),
            frame_width: 90.0,
            frame_depth: 114.0,
            sash_width: 78.0,
            sash_depth: 90.0,
        },
        // ── Kunststof (PVC) ──────────────────────────────────────────────
        // material: Pvc drives verstek (45°) gelaste hoeken in productie/geometrie.
        KozijnSjabloon {
            id: "kunststof-82-veka".into(),
            name: "Kunststof 82mm VEKA Softline".into(),
            description: "Kunststof kozijn, VEKA Softline 82 MD (7-kamer). Verstek-hoeken (gelast), HR++ standaard.".into(),
            material: Material::Pvc,
            profile_series: "82".into(),
            stijl_profile: ProfileRef { id: "veka-softline82".into(), name: "VEKA Softline 82 MD (kozijn)".into() },
            bovendorpel_profile: ProfileRef { id: "veka-softline82".into(), name: "VEKA Softline 82 MD (kozijn)".into() },
            onderdorpel_profile: ProfileRef { id: "veka-softline82".into(), name: "VEKA Softline 82 MD (onderdorpel)".into() },
            tussenstijl_profile: divider_article("veka-102310"),
            tussendorpel_profile: divider_article("veka-102310"),
            raamhout_profile: ProfileRef { id: "veka-103341".into(), name: "VEKA 103.341 – raamvleugel 84 mm".into() },
            deurhout_profile: ProfileRef { id: "veka-softline82".into(), name: "VEKA Softline 82 MD (deur)".into() },
            glaslat_profile: ProfileRef { id: "veka-softline82".into(), name: "VEKA glaslat (clip)".into() },
            spouwlat_profile: ProfileRef { id: "veka-softline82".into(), name: "n.v.t. (kunststof)".into() },
            raamhout_top_profile: None,
            raamhout_bottom_profile: None,
            deurhout_bottom_profile: None,
            default_glazing: GlazingPreset::default(),
            color_inside: "RAL9016".into(),
            color_outside: "RAL9016".into(),
            frame_width: 73.0,
            frame_depth: 82.0,
            sash_width: 84.0,
            sash_depth: 82.0,
        },
        KozijnSjabloon {
            id: "kunststof-88-kommerling".into(),
            name: "Kunststof 88mm Kömmerling".into(),
            description: "Kunststof passief kozijn, Kömmerling 88 MD (7-kamer, staalversterkt). Triple glas.".into(),
            material: Material::Pvc,
            profile_series: "88".into(),
            stijl_profile: ProfileRef { id: "kommerling-88md".into(), name: "Kömmerling 88 MD (kozijn)".into() },
            bovendorpel_profile: ProfileRef { id: "kommerling-88md".into(), name: "Kömmerling 88 MD (kozijn)".into() },
            onderdorpel_profile: ProfileRef { id: "kommerling-88md".into(), name: "Kömmerling 88 MD (onderdorpel)".into() },
            tussenstijl_profile: ProfileRef { id: "kommerling-88md".into(), name: "Kömmerling 88 MD (stijl)".into() },
            tussendorpel_profile: ProfileRef { id: "kommerling-88md".into(), name: "Kömmerling 88 MD (dorpel)".into() },
            raamhout_profile: ProfileRef { id: "kommerling-88md".into(), name: "Kömmerling 88 MD (vleugel)".into() },
            deurhout_profile: ProfileRef { id: "kommerling-88md".into(), name: "Kömmerling 88 MD (deur)".into() },
            glaslat_profile: ProfileRef { id: "kommerling-88md".into(), name: "Kömmerling glaslat (clip)".into() },
            spouwlat_profile: ProfileRef { id: "kommerling-88md".into(), name: "n.v.t. (kunststof)".into() },
            raamhout_top_profile: None,
            raamhout_bottom_profile: None,
            deurhout_bottom_profile: None,
            default_glazing: GlazingPreset {
                glass_type: "Triple".into(),
                thickness_mm: 44.0,
                ug_value: 0.6,
                spacer_type: "warm-edge".into(),
            },
            color_inside: "RAL9016".into(),
            color_outside: "RAL7016".into(),
            frame_width: 74.0,
            frame_depth: 88.0,
            sash_width: 80.0,
            sash_depth: 88.0,
        },
        // ── Aluminium ────────────────────────────────────────────────────
        // material: Aluminum drives verstek (45°) hoeken in productie/geometrie.
        KozijnSjabloon {
            id: "aluminium-77-reynaers".into(),
            name: "Reynaers CS 77 Functional".into(),
            description: "Aluminium raam met een kader van 68 mm diep en een vleugel van 77 mm diep.".into(),
            material: Material::Aluminum,
            profile_series: "77".into(),
            stijl_profile: ProfileRef { id: "reynaers-cs77-standard".into(), name: "Reynaers CS 77 (kozijn)".into() },
            bovendorpel_profile: ProfileRef { id: "reynaers-cs77-standard".into(), name: "Reynaers CS 77 (kozijn)".into() },
            onderdorpel_profile: ProfileRef { id: "reynaers-cs77-standard".into(), name: "Reynaers CS 77 (onderdorpel)".into() },
            tussenstijl_profile: divider_article("reynaers-0083113"),
            tussendorpel_profile: divider_article("reynaers-0083113"),
            raamhout_profile: ProfileRef { id: "reynaers-0083102".into(), name: "Reynaers 008.3102.XX – raamvleugel 68 mm".into() },
            deurhout_profile: ProfileRef { id: "reynaers-cs77-standard".into(), name: "Reynaers CS 77 (deur)".into() },
            glaslat_profile: ProfileRef { id: "reynaers-cs77-standard".into(), name: "Reynaers glaslat (klik)".into() },
            spouwlat_profile: ProfileRef { id: "reynaers-cs77-standard".into(), name: "n.v.t. (aluminium)".into() },
            raamhout_top_profile: None,
            raamhout_bottom_profile: None,
            deurhout_bottom_profile: None,
            default_glazing: GlazingPreset::default(),
            color_inside: "RAL9005".into(),
            color_outside: "RAL9005".into(),
            frame_width: 51.0,
            frame_depth: 68.0,
            sash_width: 68.0,
            sash_depth: 77.0,
        },
        KozijnSjabloon {
            id: "aluminium-75-schuco".into(),
            name: "Aluminium 75mm Schüco AWS 75.SI+".into(),
            description: "Aluminium super-geïsoleerd kozijn, Schüco AWS 75.SI+. Verstek-hoeken, triple mogelijk.".into(),
            material: Material::Aluminum,
            profile_series: "75".into(),
            stijl_profile: ProfileRef { id: "schuco-aws75si-plus".into(), name: "Schüco AWS 75.SI+ (kozijn)".into() },
            bovendorpel_profile: ProfileRef { id: "schuco-aws75si-plus".into(), name: "Schüco AWS 75.SI+ (kozijn)".into() },
            onderdorpel_profile: ProfileRef { id: "schuco-aws75si-plus".into(), name: "Schüco AWS 75.SI+ (onderdorpel)".into() },
            tussenstijl_profile: ProfileRef { id: "schuco-aws75si-plus".into(), name: "Schüco AWS 75.SI+ (stijl)".into() },
            tussendorpel_profile: ProfileRef { id: "schuco-aws75si-plus".into(), name: "Schüco AWS 75.SI+ (dorpel)".into() },
            raamhout_profile: ProfileRef { id: "schuco-aws75si-plus".into(), name: "Schüco AWS 75.SI+ (vleugel)".into() },
            deurhout_profile: ProfileRef { id: "schuco-aws75si-plus".into(), name: "Schüco AWS 75.SI+ (deur)".into() },
            glaslat_profile: ProfileRef { id: "schuco-aws75si-plus".into(), name: "Schüco glaslat (klik)".into() },
            spouwlat_profile: ProfileRef { id: "schuco-aws75si-plus".into(), name: "n.v.t. (aluminium)".into() },
            raamhout_top_profile: None,
            raamhout_bottom_profile: None,
            deurhout_bottom_profile: None,
            default_glazing: GlazingPreset {
                glass_type: "Triple".into(),
                thickness_mm: 44.0,
                ug_value: 0.6,
                spacer_type: "warm-edge".into(),
            },
            color_inside: "RAL7016".into(),
            color_outside: "RAL7016".into(),
            frame_width: 41.0,
            frame_depth: 75.0,
            sash_width: 59.0,
            sash_depth: 85.0,
        },
    ]
}

impl KozijnSjabloon {
    /// Head and bottom rail profiles the set gives a sash (`None` = the
    /// sash's side profile).
    pub fn sash_rail_profiles(&self, door: bool) -> (Option<&ProfileRef>, Option<&ProfileRef>) {
        if door {
            (None, self.deurhout_bottom_profile.as_ref())
        } else {
            (self.raamhout_top_profile.as_ref(), self.raamhout_bottom_profile.as_ref())
        }
    }
}

/// A built-in sjabloon by id, `None` when there is no such sjabloon.
pub fn find_builtin_sjabloon(id: &str) -> Option<KozijnSjabloon> {
    builtin_sjablonen().into_iter().find(|s| s.id == id)
}

/// Get a sjabloon by id, falling back to the default (standaard 67mm)
pub fn get_sjabloon(id: &str) -> KozijnSjabloon {
    builtin_sjablonen()
        .into_iter()
        .find(|s| s.id == id)
        .unwrap_or_else(|| builtin_sjablonen().into_iter().next().unwrap())
}

/// Get the default sjabloon
pub fn default_sjabloon() -> KozijnSjabloon {
    get_sjabloon("standaard-67-meranti")
}

#[cfg(test)]
mod profile_set_tests {
    use super::*;
    use crate::kozijn::{Kozijn, PanelType};
    use crate::production::{compute_production_data, MemberType};
    use crate::validation::{validate, ValidationError};

    fn pr(id: &str) -> ProfileRef {
        ProfileRef { id: id.into(), name: format!("{id} naam") }
    }

    /// A timber set whose frame sill and sash bottom rail differ from the
    /// sides, like WinMaster's profile sets.
    fn set_with_rails() -> KozijnSjabloon {
        let mut set = default_sjabloon();
        set.id = "custom-mser".into();
        set.name = "MSER".into();
        set.stijl_profile = pr("karmi-sivu");
        set.bovendorpel_profile = pr("karmi-yla");
        set.onderdorpel_profile = pr("karmi-ala");
        set.tussenstijl_profile = pr("valikarmi-pysty");
        set.tussendorpel_profile = pr("valikarmi-vaaka");
        set.raamhout_profile = pr("puite-sivu");
        set.raamhout_top_profile = Some(pr("puite-yla"));
        set.raamhout_bottom_profile = Some(pr("puite-ala"));
        set
    }

    fn two_lights() -> Kozijn {
        let mut k = Kozijn::new("K", "K01", 1600.0, 1400.0);
        k.add_column(800.0);
        let frame = k.frame.clone();
        k.cells[0].change_panel_type(PanelType::TurnTilt, &frame);
        k
    }

    #[test]
    fn a_sjabloon_alone_does_not_bind_the_kozijn_to_a_set() {
        // Profile sets are opt-in: a kozijn built from a sjabloon keeps no
        // set, so new dividers and sashes behave as before.
        let mut k = Kozijn::new_with_sjabloon("K", "K01", 1600.0, 1400.0, &set_with_rails());
        assert!(k.frame.profile_set.is_none());
        k.add_column(800.0);
        assert_eq!(k.grid.columns[1].divider_profile.as_ref().unwrap().id, ProfileRef::default_divider().id);
        assert!(validate(&k).iter().all(|e| !matches!(e, ValidationError::ProfileNotInSet { .. })));
    }

    #[test]
    fn applying_a_set_gives_every_role_its_profile() {
        let mut k = two_lights();
        let set = set_with_rails();
        k.apply_profile_set(&set).unwrap();

        assert_eq!(k.frame.profile.id, "karmi-sivu");
        assert_eq!(k.frame.top_profile.as_ref().unwrap().id, "karmi-yla");
        assert_eq!(k.frame.bottom_profile.as_ref().unwrap().id, "karmi-ala");
        assert_eq!(k.frame.sill_profile.as_ref().unwrap().id, "karmi-ala");
        assert_eq!(k.frame.left_profile.as_ref().unwrap().id, "karmi-sivu");
        assert_eq!(k.frame.right_profile.as_ref().unwrap().id, "karmi-sivu");
        assert_eq!(k.grid.columns[1].divider_profile.as_ref().unwrap().id, "valikarmi-pysty");
        let sash = &k.cells[0];
        assert_eq!(sash.sash_profile.as_ref().unwrap().id, "puite-sivu");
        assert_eq!(sash.sash_top_profile.as_ref().unwrap().id, "puite-yla");
        assert_eq!(sash.sash_bottom_profile.as_ref().unwrap().id, "puite-ala");
        assert!(k.cells[1].sash_profile.is_none(), "a fixed light gets no sash");
        assert_eq!(k.frame.profile_set.as_ref().unwrap().id, "custom-mser");
        assert!(k.profile_set_deviations().is_empty());
    }

    #[test]
    fn cut_list_takes_the_rail_profiles() {
        let mut k = two_lights();
        k.apply_profile_set(&set_with_rails()).unwrap();
        let cuts = compute_production_data(&k).cut_list;
        let name = |t: MemberType| {
            cuts.iter().find(|c| c.member_type == t).map(|c| c.profile_name.clone()).unwrap()
        };
        assert_eq!(name(MemberType::SashBottom), "puite-ala naam");
        assert_eq!(name(MemberType::SashTop), "puite-yla naam");
        assert_eq!(name(MemberType::SashLeft), "puite-sivu naam");
        assert_eq!(name(MemberType::SashRight), "puite-sivu naam");
    }

    #[test]
    fn new_dividers_and_sashes_follow_the_set() {
        let mut k = Kozijn::new("K", "K01", 1600.0, 1400.0);
        k.apply_profile_set(&set_with_rails()).unwrap();
        k.add_column(800.0);
        k.add_row(700.0);
        assert_eq!(k.grid.columns[1].divider_profile.as_ref().unwrap().id, "valikarmi-pysty");
        assert_eq!(k.grid.rows[1].divider_profile.as_ref().unwrap().id, "valikarmi-vaaka");

        let frame = k.frame.clone();
        k.cells[1].change_panel_type(PanelType::Turn, &frame);
        assert_eq!(k.cells[1].sash_profile.as_ref().unwrap().id, "puite-sivu");
        assert_eq!(k.cells[1].sash_bottom_profile.as_ref().unwrap().id, "puite-ala");
        k.cells[1].change_panel_type(PanelType::FixedGlass, &frame);
        assert!(k.cells[1].sash_top_profile.is_none());
        assert!(k.cells[1].sash_bottom_profile.is_none());
        assert!(k.profile_set_deviations().is_empty());
    }

    #[test]
    fn a_profile_outside_the_set_is_reported() {
        let mut k = two_lights();
        k.apply_profile_set(&set_with_rails()).unwrap();
        k.update_member_profile("frame_bottom", None, pr("muu-ala"), None, None).unwrap();
        k.update_cell_sash_rail_profile(0, "bottom", None).unwrap();
        let errors = validate(&k);
        let members: Vec<_> = errors.iter().filter_map(|e| match e {
            ValidationError::ProfileNotInSet { member, set, .. } => Some((member.clone(), set.clone())),
            _ => None,
        }).collect();
        assert_eq!(members, vec![
            ("Kozijn onderdorpel".to_string(), "MSER".to_string()),
            ("Vak 1 onderregel".to_string(), "MSER".to_string()),
        ]);
    }

    #[test]
    fn rails_can_be_chosen_and_reset() {
        let mut k = two_lights();
        k.update_cell_sash_rail_profile(0, "bottom", Some(pr("vesinena"))).unwrap();
        assert_eq!(k.cells[0].sash_bottom_profile.as_ref().unwrap().id, "vesinena");
        k.update_cell_sash_rail_profile(0, "bottom", Some(pr(""))).unwrap();
        assert!(k.cells[0].sash_bottom_profile.is_none());
        assert!(k.update_cell_sash_rail_profile(1, "bottom", Some(pr("x"))).is_err());
        assert!(k.update_cell_sash_rail_profile(0, "side", Some(pr("x"))).is_err());
        assert!(k.profile_set_deviations().is_empty(), "no set, nothing to compare");
    }

    #[test]
    fn a_failing_set_changes_nothing() {
        let mut k = two_lights();
        let before = serde_json::to_string(&k).unwrap();
        let mut set = set_with_rails();
        // A catalogue T-article of another frame system cannot be the mullion.
        let article = crate::profile::DividerArticle::CATALOG[0].reference();
        set.tussenstijl_profile = article;
        assert!(k.apply_profile_set(&set).is_err());
        assert_eq!(serde_json::to_string(&k).unwrap(), before);
    }

    #[test]
    fn sets_and_kozijnen_without_the_new_fields_still_load() {
        let mut json = serde_json::to_value(default_sjabloon()).unwrap();
        assert!(json.get("raamhoutBottomProfile").is_none(), "empty rails are not written");
        json.as_object_mut().unwrap().remove("deurhoutBottomProfile");
        let set: KozijnSjabloon = serde_json::from_value(json).unwrap();
        assert!(set.raamhout_bottom_profile.is_none());

        let mut k = two_lights();
        k.apply_profile_set(&set_with_rails()).unwrap();
        let round: Kozijn = serde_json::from_str(&serde_json::to_string(&k).unwrap()).unwrap();
        assert_eq!(round.cells[0].sash_bottom_profile.as_ref().unwrap().id, "puite-ala");
        assert_eq!(round.frame.profile_set.as_ref().unwrap().name, "MSER");

        let mut old = serde_json::to_value(Kozijn::new("K", "K01", 1000.0, 1000.0)).unwrap();
        old["frame"].as_object_mut().unwrap().remove("profileSet");
        let old: Kozijn = serde_json::from_value(old).unwrap();
        assert!(old.frame.profile_set.is_none());
    }
}
