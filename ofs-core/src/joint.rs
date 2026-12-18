use serde::{Deserialize, Serialize};

/// Joint type at connection points between frame members
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JointType {
    /// Pen/slis (mortise & tenon) — traditional wood joint
    PenSlis,
    /// Verstek (miter) — 45° cut, typical for aluminum/PVC
    Verstek,
    /// Contramal — counter-profile joint
    Contramal,
    /// Stomp (butt joint) — flat against flat
    Stomp,
    /// Finger joint (sormiliitos): slot-and-tenon layers interleave across
    /// the depth. Both members run over the corner square; the joint planes
    /// come from the through member's profile (`ProfileDefinition::joint_planes`).
    Finger,
}

impl Default for JointType {
    fn default() -> Self {
        Self::PenSlis
    }
}

/// Which member runs through (determines cut lengths)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThroughMember {
    /// Stijl (vertical) runs through — standard for draaiende delen
    /// (raam-/deurvleugels), where the stiles run full height.
    Stijl,
    /// Dorpel (horizontal) runs through — standard for houten kozijnen
    /// (NL-timmerpraktijk: dorpels doorlopend, stijlen ertussen gepend).
    Dorpel,
}

impl Default for ThroughMember {
    fn default() -> Self {
        Self::Stijl
    }
}

/// A joint configuration at a connection point
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Joint {
    pub joint_type: JointType,
    pub through_member: ThroughMember,
    /// Cut angle in degrees (90 = square, 45 = miter)
    #[serde(default = "default_angle")]
    pub angle: f64,
    /// Pen length in mm (for pen/slis joints, typically 20mm)
    #[serde(default = "default_pen_length")]
    pub pen_length: f64,
    /// Shoulders and end deduction of a finger joint. `None` = zero shoulders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finger: Option<FingerSpec>,
}

/// Production numbers of a finger joint (ADR-0018 of the WinMaster
/// configurator): the tenoning length (tapitusmitta) of a member is its cut
/// length minus `shoulder − end deduction` at every finger end.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FingerSpec {
    /// Tenon shoulder (tapituksen olka) of the member that carries the tenons,
    /// measured from the ring's outer edge.
    #[serde(default)]
    pub tenon_shoulder_mm: f64,
    /// Tenon shoulder of the through member, measured from the outer edge.
    #[serde(default)]
    pub through_shoulder_mm: f64,
    /// The tenon member ends this far short of the outer edge, where the
    /// through member's lip runs over the corner (päätyvähennys).
    #[serde(default)]
    pub end_deduction_mm: f64,
}

impl Joint {
    /// A finger joint with zero shoulders and the given through member.
    pub fn finger(through_member: ThroughMember) -> Self {
        Self {
            joint_type: JointType::Finger,
            through_member,
            angle: 90.0,
            pen_length: 0.0,
            finger: None,
        }
    }

    /// Finger numbers, zeros when none were entered.
    pub fn finger_spec(&self) -> FingerSpec {
        let clean = |v: f64| if v.is_finite() && v > 0.0 { v } else { 0.0 };
        let spec = self.finger.clone().unwrap_or_default();
        FingerSpec {
            tenon_shoulder_mm: clean(spec.tenon_shoulder_mm),
            through_shoulder_mm: clean(spec.through_shoulder_mm),
            end_deduction_mm: clean(spec.end_deduction_mm),
        }
    }

    /// How far a member's cut end lies from the ring's outer edge, and how far
    /// its tenon shoulder lies from that cut end, at a finger end.
    /// `through` tells whether the member runs through at this corner.
    /// Returns `None` for every other joint type.
    pub fn finger_end(&self, through: bool) -> Option<FingerEnd> {
        if self.joint_type != JointType::Finger {
            return None;
        }
        let spec = self.finger_spec();
        Some(if through {
            FingerEnd { cut_setback_mm: 0.0, shoulder_from_cut_mm: spec.through_shoulder_mm }
        } else {
            FingerEnd {
                cut_setback_mm: spec.end_deduction_mm,
                shoulder_from_cut_mm: (spec.tenon_shoulder_mm - spec.end_deduction_mm).max(0.0),
            }
        })
    }
}

/// One member end at a finger joint.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FingerEnd {
    /// The cut end lies this far in from the ring's outer edge.
    pub cut_setback_mm: f64,
    /// The tenon shoulder lies this far in from the cut end.
    pub shoulder_from_cut_mm: f64,
}

fn default_angle() -> f64 {
    90.0
}

fn default_pen_length() -> f64 {
    20.0
}

impl Default for Joint {
    fn default() -> Self {
        Self {
            joint_type: JointType::PenSlis,
            through_member: ThroughMember::Stijl,
            angle: 90.0,
            pen_length: 20.0,
            finger: None,
        }
    }
}

// ── Shared corner model ─────────────────────────────────────────────
//
// The saw list (`production.rs`) and the front-view drawing (`geometry.rs`)
// used to derive corners independently, so the picture and the cut list could
// disagree (issue 7). These helpers are the ONE place that decides, per corner,
// which member runs through and whether the corner is a verstek (miter) — both
// modules call them so they always agree.

use crate::kozijn::Material;

/// `Kozijn::new` auto-populates four `Joint::default()` entries (pen/slis,
/// stijl through, 90°, pen 20 mm) regardless of material. An untouched default
/// set therefore carries no user intent: treat it as "not configured" so
/// aluminium/PVC frames keep their verstek default and wood frames keep the
/// material's dorpel-through corner.
pub fn is_untouched_default_joint(j: &Joint) -> bool {
    j.joint_type == JointType::PenSlis
        && j.finger.is_none()
        && j.through_member == ThroughMember::Stijl
        && (j.angle - 90.0).abs() < 1e-6
        && (j.pen_length - 20.0).abs() < 1e-6
}

/// The four corner joints in [top-left, top-right, bottom-left, bottom-right]
/// order, or `None` when the stored joints are absent, incomplete, or — while
/// `configured` is false — still the untouched auto-populated default set, in
/// which case callers fall back to the material-based default.
///
/// `configured` is `Frame::joints_configured`: once the user has explicitly
/// saved corner joints the stored set always wins, even when it happens to
/// equal the auto-populated default — a deliberate "pen/slis, stijl
/// doorlopend" must not be mistaken for "never touched". Old .ofs files carry
/// `false` and keep the historic sentinel behaviour.
pub fn effective_corner_joints(corner_joints: &[Joint], configured: bool) -> Option<[&Joint; 4]> {
    if corner_joints.len() < 4 {
        return None;
    }
    if !configured && corner_joints[..4].iter().all(is_untouched_default_joint) {
        return None;
    }
    Some([
        &corner_joints[0],
        &corner_joints[1],
        &corner_joints[2],
        &corner_joints[3],
    ])
}

/// Drawing/joint model of one frame corner, shared by production and geometry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CornerModel {
    /// Mitered (45°) corner — both members stop on the diagonal.
    pub verstek: bool,
    /// Which member runs through (to the outer edge) at this corner.
    pub through: ThroughMember,
    /// Saw/draw angle at the corner (45° for verstek, else 90°).
    pub angle: f64,
}

/// Values shown in the corner editor and used for machining. Editing one
/// corner must preserve the effective settings of the other three.
pub fn resolved_frame_joints(material: &Material, corner_joints: &[Joint], configured: bool) -> [Joint; 4] {
    if let Some(joints) = effective_corner_joints(corner_joints, configured) {
        return joints.map(Clone::clone);
    }
    let miter = matches!(material, Material::Aluminum | Material::Pvc);
    std::array::from_fn(|_| Joint {
        joint_type: if miter { JointType::Verstek } else { JointType::PenSlis },
        through_member: ThroughMember::Dorpel,
        angle: if miter { 45.0 } else { 90.0 },
        pen_length: if miter { 0.0 } else { default_pen_length() },
        finger: None,
    })
}

/// Resolve the four corners [TL, TR, BL, BR] from material + stored joints.
/// Falls back to the material default when the joints are untouched/absent:
/// wood & wood-aluminium → dorpel-through square (butt); aluminium & PVC →
/// verstek 45°. `configured` is `Frame::joints_configured` — see
/// `effective_corner_joints`. This is exactly the decision production's saw
/// list uses, so the front-view picture and the cut list always agree (issue 7).
pub fn frame_corner_model(
    material: &Material,
    corner_joints: &[Joint],
    configured: bool,
) -> [CornerModel; 4] {
    resolved_frame_joints(material, corner_joints, configured).map(|joint| {
        let verstek = joint.joint_type == JointType::Verstek;
        let angle = if !verstek { 90.0 } else if joint.angle > 0.0 && joint.angle < 90.0 {
            joint.angle
        } else { 45.0 };
        CornerModel { verstek, through: joint.through_member, angle }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kozijn::{Material, WoodType};

    fn defaults() -> Vec<Joint> {
        vec![Joint::default(), Joint::default(), Joint::default(), Joint::default()]
    }

    #[test]
    fn untouched_defaults_use_material_fallback() {
        // Wood default → dorpel-through butt (NL-timmerpraktijk, KVT katern
        // 15: dorpels doorlopend, stijlen ertussen gepend), no verstek.
        let m = frame_corner_model(&Material::Wood(WoodType::Meranti), &defaults(), false);
        assert!(m.iter().all(|c| !c.verstek && c.through == ThroughMember::Dorpel));
        // Aluminium / PVC default → verstek 45° everywhere.
        for mat in [Material::Aluminum, Material::Pvc] {
            let m = frame_corner_model(&mat, &defaults(), false);
            assert!(m.iter().all(|c| c.verstek && (c.angle - 45.0).abs() < 1e-6));
        }
        // The untouched default set is treated as "not configured".
        assert!(effective_corner_joints(&defaults(), false).is_none());
    }

    #[test]
    fn configured_flag_makes_default_set_win() {
        // joints_configured=true: the stored set always wins, even when it
        // equals the auto-populated sentinel — a deliberate "pen/slis, stijl
        // doorlopend" on aluminium beats the material verstek default.
        assert!(effective_corner_joints(&defaults(), true).is_some());
        let m = frame_corner_model(&Material::Aluminum, &defaults(), true);
        assert!(m.iter().all(|c| !c.verstek && c.through == ThroughMember::Stijl));
        // Incomplete sets stay unconfigured regardless of the flag.
        assert!(effective_corner_joints(&defaults()[..2], true).is_none());
    }

    #[test]
    fn configured_verstek_beats_material_default_on_wood() {
        let verstek = Joint {
            joint_type: JointType::Verstek,
            through_member: ThroughMember::Stijl,
            angle: 45.0,
            pen_length: 0.0,
            finger: None,
        };
        let joints = vec![verstek.clone(), verstek.clone(), verstek.clone(), verstek];
        let m = frame_corner_model(&Material::Wood(WoodType::Meranti), &joints, false);
        assert!(m.iter().all(|c| c.verstek && (c.angle - 45.0).abs() < 1e-6));
        assert!(effective_corner_joints(&joints, false).is_some());
    }

    #[test]
    fn configured_dorpel_through_is_honored() {
        let dorpel = Joint {
            joint_type: JointType::PenSlis,
            through_member: ThroughMember::Dorpel,
            angle: 90.0,
            pen_length: 20.0,
            finger: None,
        };
        let joints = vec![dorpel.clone(), dorpel.clone(), dorpel.clone(), dorpel];
        let m = frame_corner_model(&Material::Aluminum, &joints, false);
        // Explicit config wins over the material verstek default.
        assert!(m.iter().all(|c| !c.verstek && c.through == ThroughMember::Dorpel));
    }
}
