//! The curtain wall systems the program knows, from `profiles/facade-systems.json`,
//! and where glass and members lie behind the outside face.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use super::{CurtainPanel, Vliesgevel};
use crate::{circularity::parse_cross_section_mm, kozijn::Material, profile::{ProfileDefinition, ProfileRef}};

/// Of a profile whose section is not known.
const DEPTH_MM: f64 = 114.;
const PANEL_MM: f64 = 24.;
/// For a system that leaves the depth to the structural design.
const FREE_DEPTH_MM: [f64; 2] = [40., 600.];

/// The system a curtain wall is made in, with the depth of its members.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChosenSystem {
    pub id: String,
    pub mullion_depth: f64,
    pub transom_depth: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FacadeSystem {
    pub id: String,
    pub name: String,
    pub material: String,
    pub face_width: f64,
    pub mullion_depth: Option<[f64; 2]>,
    pub transom_depth: Option<[f64; 2]>,
    pub default_depth: f64,
    pub glass_thickness: Option<[f64; 2]>,
    /// How far the glass reaches behind the pressure plate
    pub glass_bite: f64,
    /// From the outside face to the glass
    pub glass_front: f64,
    /// From the glass to the member
    pub inner_gasket: f64,
    /// From the outside face to the gasket: cover cap and pressure plate
    pub gasket_front: f64,
    pub plate_article: Option<String>,
    pub base_article: Option<String>,
    /// The most between two screws
    pub plate_screw_spacing: Option<f64>,
    pub base_screw_spacing: Option<f64>,
}

pub fn systems() -> &'static [FacadeSystem] {
    static ALL: OnceLock<Vec<FacadeSystem>> = OnceLock::new();
    ALL.get_or_init(|| serde_json::from_str(include_str!("../../../profiles/facade-systems.json")).expect("facade-systems.json"))
}

pub fn find(id: &str) -> Option<&'static FacadeSystem> {
    systems().iter().find(|s| s.id == id)
}

impl FacadeSystem {
    pub fn is_wood(&self) -> bool {
        self.material == "wood"
    }

    /// The system with these depths, where what is left out becomes the usual depth.
    pub fn choose(&self, mullion: Option<f64>, transom: Option<f64>) -> Result<ChosenSystem, String> {
        let fit = |value: Option<f64>, range: Option<[f64; 2]>, what: &str| {
            let [min, max] = range.unwrap_or(FREE_DEPTH_MM);
            let depth = value.unwrap_or(self.default_depth);
            if (min..=max).contains(&depth) { return Ok(depth); }
            Err(format!("Een {what} van {} is {min} tot {max} mm diep.", self.name))
        };
        Ok(ChosenSystem {
            id: self.id.clone(),
            mullion_depth: fit(mullion, self.mullion_depth, "stijl")?,
            transom_depth: fit(transom, self.transom_depth, "regel")?,
        })
    }

    pub fn profile(&self, member: &str, depth: f64) -> ProfileRef {
        ProfileRef { id: format!("{}-{member}", self.id), name: format!("{} {member} {}x{depth}", self.name, self.face_width) }
    }
}

/// Where everything is behind the outside face, in mm. The 3D view has the
/// same rules in `facadeLayers` (ui/src/components/viewer3d/facadeGroup.js).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layers {
    /// Cover cap and pressure plate, up to the gasket; only of a known system
    pub clamp: Option<f64>,
    pub glass: f64,
    most: f64,
    /// The front of the members; 0 without a system, where they fill the whole depth
    pub member: f64,
    /// Of the whole wall
    pub depth: f64,
}

impl Layers {
    pub fn thickness(&self, panel: &CurtainPanel) -> f64 {
        thickness(panel).min(self.most)
    }
}

fn thickness(panel: &CurtainPanel) -> f64 {
    panel.glazing.as_ref().filter(|_| panel.panel_type.is_glazed()).map_or(PANEL_MM, |g| g.thickness_mm)
}

pub fn depth_of(profile: &ProfileRef, own: &[ProfileDefinition]) -> f64 {
    own.iter().find(|p| p.id == profile.id).map(|p| p.depth)
        .or_else(|| parse_cross_section_mm(&profile.name).map(|(_, depth)| depth))
        .filter(|d| *d > 0.).unwrap_or(DEPTH_MM)
}

impl Vliesgevel {
    pub fn known_system(&self) -> Option<&'static FacadeSystem> {
        self.system.as_ref().and_then(|s| find(&s.id))
    }

    pub fn layers(&self, own: &[ProfileDefinition]) -> Layers {
        if let (Some(system), Some(chosen)) = (self.known_system(), &self.system) {
            let thickest = self.panels.iter().map(thickness).fold(0., f64::max);
            let member = system.glass_front + thickest + system.inner_gasket;
            return Layers {
                clamp: Some(system.gasket_front),
                glass: system.glass_front,
                most: f64::MAX,
                member,
                depth: member + chosen.mullion_depth.max(chosen.transom_depth),
            };
        }
        let depths: Vec<f64> = self.mullions.iter().filter_map(|m| m.profile.as_ref())
            .chain(self.transoms.iter().filter_map(|t| t.profile.as_ref()))
            .chain([&self.mullion_profile, &self.transom_profile])
            .map(|p| depth_of(p, own)).collect();
        let least = depths.iter().copied().fold(f64::MAX, f64::min);
        Layers {
            clamp: None,
            glass: (least / 5.).min(24.),
            most: least * 0.6,
            member: 0.,
            depth: depths.iter().copied().fold(0., f64::max),
        }
    }

    /// Put the wall in a system, or take it out of one.
    pub(super) fn set_system(&mut self, id: Option<&str>, mullion: Option<f64>, transom: Option<f64>) -> Result<(), String> {
        let Some(id) = id else {
            if self.system.take().is_some() {
                self.mullion_profile = ProfileRef::default_frame();
                self.transom_profile = ProfileRef::default_frame();
            }
            return Ok(());
        };
        let system = find(id).ok_or("Dit vliesgevelsysteem is niet bekend.")?;
        let chosen = system.choose(mullion, transom)?;
        self.mullion_profile = system.profile("stijl", chosen.mullion_depth);
        self.transom_profile = system.profile("regel", chosen.transom_depth);
        for own in self.mullions.iter_mut().map(|m| &mut m.profile).chain(self.transoms.iter_mut().map(|t| &mut t.profile)) {
            *own = None;
        }
        (self.mullion_width, self.transom_width) = (system.face_width, system.face_width);
        if !system.is_wood() {
            self.material = Material::Aluminum;
        } else if !matches!(self.material, Material::Wood(_)) {
            self.material = Material::Wood(crate::kozijn::WoodType::Meranti);
        }
        self.system = Some(chosen);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vliesgevel::grid;

    #[test]
    fn every_system_is_complete_and_its_layers_follow_each_other() {
        assert!(systems().len() >= 2);
        for s in systems() {
            let mut vg = grid::template_shopfront(6000., 3600.);
            vg.set_system(Some(&s.id), None, None).unwrap();
            let l = vg.layers(&[]);
            let clamp = l.clamp.unwrap();
            assert!(0. < clamp && clamp < l.glass && l.glass < l.member && l.member < l.depth, "{l:?}");
            // two panes and the screw channel fit behind one plate
            assert!(2. * s.glass_bite < s.face_width - 10., "{}", s.id);
            // the depth can be read back from the name, as the saw list and IFCX do
            assert_eq!(depth_of(&vg.mullion_profile, &[]), s.default_depth);
            assert_eq!(matches!(vg.material, Material::Wood(_)), s.is_wood());
        }
    }

    #[test]
    fn the_layers_of_cw_50_with_24_mm_glass() {
        let mut vg = grid::template_shopfront(6000., 3600.);
        vg.set_system(Some("reynaers-cw50"), Some(105.), Some(62.5)).unwrap();
        for p in &mut vg.panels { p.glazing.as_mut().unwrap().thickness_mm = 24.; }
        let l = vg.layers(&[]);
        // the same numbers as in facadeGroup.test.js
        assert_eq!((l.glass, l.member, l.depth), (23.5, 53.9, 158.9));
    }

    #[test]
    fn a_depth_that_is_not_made_is_refused() {
        let s = find("reynaers-cw50").unwrap();
        assert_eq!(s.choose(Some(300.), None).unwrap_err(), "Een stijl van Reynaers CW 50 is 42 tot 230 mm diep.");
        assert!(s.choose(Some(230.), Some(5.)).is_ok());
    }
}
