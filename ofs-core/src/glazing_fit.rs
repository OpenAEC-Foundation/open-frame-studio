use crate::geometry::Rect2D;
use crate::glaslat::GlaslatPosition;
use crate::kozijn::{Cell, Frame, Material, OpeningDirection, PanelType};
use crate::layout::Vakvulling;
use crate::profile::{norm_glasinval, norm_glaslat_hoogte, ProfileSnapshot};
use serde::{Deserialize, Serialize};

/// Front-elevation assembly, all measured in the same coordinate system as
/// the opening. The day line is the fixed stop; the rebate is its pocket.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GlazingFit {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system_seals: Option<SystemSeals>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contours: Option<crate::curved_contour::FitContours>,
    pub sash_outer: Option<Rect2D>,
    pub day: Rect2D,
    pub rebate: Rect2D,
    pub glass: Rect2D,
    pub glass_thickness: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_glass_thickness: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_glass_thickness: Option<f64>,
    /// Measured build-direction depth of the receiving glazing pocket, if known.
    pub rebate_depth: Option<f64>,
    /// Modelled compressed bedding thickness on each face of the pane.
    pub seal_thickness: f64,
    pub bead_height: f64,
    pub bead_width: f64,
    #[serde(default)]
    pub bead_material: String,
    pub bead_mitered: bool,
    pub bead_position: GlaslatPosition,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemSeals {
    pub profile_id: String,
    pub profile_name: String,
    pub hinged: bool,
    pub sealing_levels: Option<u8>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub closing_seals: Vec<ClosingSeal>,
    pub sash_overlap_mm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unmet_required_overlap_mm: Option<f64>,
    pub sash_clearance_mm: Option<f64>,
    pub meeting_gap_mm: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SealPosition { Inner, Middle, Outer }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClosingSeal {
    pub position: SealPosition,
    pub article_number: String,
}

pub(crate) fn compatible_profile(id: &str, material: &Material) -> bool {
    if !material.is_profile_system() {
        return true;
    }
    // Older templates stored a generic timber sash/sill even on a system frame.
    if id == "deur-meranti-67x114" || id.starts_with("raamhout-") || id.starts_with("wood-") {
        return false;
    }
    let Some((_, expected, _)) = catalog_entry(id) else {
        return true;
    };
    matches!(
        (material, *expected),
        (Material::Pvc, "pvc") | (Material::Aluminum, "aluminum")
    )
}

impl Rect2D {
    /// Positive values move the boundary inward; negative values expand it.
    pub(crate) fn inset(&self, offset: f64) -> Self {
        let dx = offset.min(self.width.max(0.0) / 2.0);
        let dy = offset.min(self.height.max(0.0) / 2.0);
        Self {
            x: self.x + dx,
            y: self.y + dy,
            width: (self.width - 2.0 * dx).max(0.0),
            height: (self.height - 2.0 * dy).max(0.0),
        }
    }
}

/// The least day of a sash of a verticaal schuifraam, in mm.
pub const SASH_WINDOW_MIN_DAY_MM: f64 = 100.0;

/// A leaf of a folding door is seldom wider than this.
const FOLDING_LEAF_MM: f64 = 900.0;

fn folding_leaves(chosen: Option<u8>, width: f64) -> usize {
    chosen.map_or_else(|| (width / FOLDING_LEAF_MM).ceil() as usize, usize::from).clamp(2, 8)
}

impl crate::geometry::CellRect {
    /// Of each leaf or pane, from the left.
    pub fn fits(&self) -> impl Iterator<Item = &GlazingFit> {
        self.fit.iter().chain(&self.second_fit).chain(&self.more_fits)
    }
}

#[derive(Default)]
struct SashSpec {
    door: bool,
    pair: bool,
    /// The leaves of a folding door, else 0.
    folds: usize,
    hinged: bool,
    outward: bool,
    /// A verticaal schuifraam: two sashes, one above the other, that meet
    /// at this height above the bottom of the opening (None = halfway), with
    /// meeting rails of this face width.
    stacked: Option<(Option<f64>, f64)>,
}

pub(crate) struct SashMount {
    pub clearance: f64,
    pub seat_depth: Option<f64>,
    pub outward: bool,
    pub pair: bool,
    pub timber: bool,
}

/// The profile index and its dimensions are compiled into the binary for the
/// desktop and WASM. The lookup never opens files or parses JSON at runtime.
pub(crate) fn catalog_snapshot(id: &str, material: &Material) -> Option<&'static ProfileSnapshot> {
    let material_key = match material {
        Material::Wood(_) => "wood",
        Material::WoodAluminum => "wood_aluminum",
        Material::Aluminum => "aluminum",
        Material::Pvc => "pvc",
    };
    let (_, catalog_material, snapshot) = catalog_entry(id)?;
    (*catalog_material == material_key).then_some(snapshot)
}

fn catalog_system_id(id: &str) -> Option<&'static str> {
    static SYSTEMS: &[(&str, &str)] =
        include!(concat!(env!("OUT_DIR"), "/profile_system_ids.rs"));
    SYSTEMS.binary_search_by(|row| row.0.cmp(id)).ok().map(|i| SYSTEMS[i].1)
}

/// Reference frame used for the documented inward-opening sash assembly.
type InwardPair = (&'static str, &'static str, &'static [(SealPosition, &'static str)]);
fn inward_window_pair(sash_id: &str) -> Option<&'static InwardPair> {
    static PAIRS: &[InwardPair] = include!(concat!(env!("OUT_DIR"), "/inward_window_frames.rs"));
    PAIRS.binary_search_by_key(&sash_id, |row| row.0).ok().map(|i| &PAIRS[i])
}

pub(crate) fn inward_window_frame(sash_id: &str) -> Option<&'static str> {
    inward_window_pair(sash_id).map(|pair| pair.1)
}

/// System frame and sash articles may only be paired when their manufacturer
/// and series are verified to match. Legacy/custom entries without a known
/// series are accepted only when they are the same selected article.
pub fn system_profile_pair_compatible(
    material: &Material,
    frame_id: &str,
    frame_snapshot: Option<&ProfileSnapshot>,
    sash_id: &str,
    sash_snapshot: Option<&ProfileSnapshot>,
) -> bool {
    if let Some(frame) = inward_window_frame(sash_id) {
        return frame_id == frame && catalog_snapshot(sash_id, material).is_some();
    }
    if !material.is_profile_system() || frame_id == sash_id {
        return true;
    }
    let frame_catalog = catalog_snapshot(frame_id, material);
    let sash_catalog = catalog_snapshot(sash_id, material);
    let frame_system = frame_snapshot
        .and_then(|s| s.system_id.as_deref())
        .or_else(|| frame_catalog.and_then(|s| s.system_id.as_deref()))
        .or_else(|| catalog_system_id(frame_id));
    let sash_system = sash_snapshot
        .and_then(|s| s.system_id.as_deref())
        .or_else(|| sash_catalog.and_then(|s| s.system_id.as_deref()))
        .or_else(|| catalog_system_id(sash_id));
    frame_system.is_some() && frame_system == sash_system
}

fn catalog_entry(id: &str) -> Option<&'static (&'static str, &'static str, ProfileSnapshot)> {
    static TABLE: &[(&str, &str, ProfileSnapshot)] =
        include!(concat!(env!("OUT_DIR"), "/profile_snapshots.rs"));
    TABLE
        .binary_search_by(|row| row.0.cmp(id))
        .ok()
        .map(|i| &TABLE[i])
}

/// Older snapshots store one range for the whole series. Apply any more
/// restrictive frame/vent limit for the same article while retaining narrower
/// saved limits. An explicitly saved role-specific range takes precedence.
fn glazing_limits(
    saved: Option<&ProfileSnapshot>,
    catalog: Option<&ProfileSnapshot>,
    vent: bool,
) -> (Option<f64>, Option<f64>) {
    let role = |s: &ProfileSnapshot| if vent {
        (s.min_glass_thickness_vent, s.max_glass_thickness_vent)
    } else {
        (s.min_glass_thickness_fixed, s.max_glass_thickness_fixed)
    };
    let (saved_min, saved_max) = saved.map(role).unwrap_or_default();
    let (article_min, article_max) = catalog.map(role).unwrap_or_default();
    let min = saved.and_then(|s| s.min_glass_thickness)
        .or_else(|| catalog.and_then(|s| s.min_glass_thickness));
    let max = saved.and_then(|s| s.max_glass_thickness)
        .or_else(|| catalog.and_then(|s| s.max_glass_thickness));
    (
        saved_min.or_else(|| min.into_iter().chain(article_min).reduce(f64::max)),
        saved_max.or_else(|| max.into_iter().chain(article_max).reduce(f64::min)),
    )
}

/// Resolve the layout leaf first. A grid cell supplies saved profile and bead
/// settings only when the caller has established that its index matches.
pub(crate) fn glazing_fits(
    opening: &Rect2D,
    frame: &Frame,
    cell: Option<&Cell>,
    vulling: Option<&Vakvulling>,
    article_overlap_limit: Option<f64>,
) -> (Option<GlazingFit>, Option<GlazingFit>, Vec<GlazingFit>, Option<SashMount>) {
    let (sash, bead_side) = match vulling {
        Some(Vakvulling::Glas { glaslat, .. }) => (None, glaslat.as_deref()),
        Some(Vakvulling::Raam {
            open_type,
            opens_outward,
            glaslat,
            ..
        }) => (
            Some(SashSpec {
                hinged: !matches!(
                    open_type.as_str(),
                    "schuif" | "hefschuif" | "taats" | "tuimel" | "verticaalschuif"
                ),
                // a verticaal schuifraam in the free layout: the wisseldorpel halfway up
                stacked: (open_type == "verticaalschuif").then(|| {
                    let spec = vulling.and_then(Vakvulling::sash_window).or(cell.and_then(|c| c.sash_window.as_ref()));
                    (spec.and_then(|s| s.meeting_rail_mm), spec.and_then(|s| s.meeting_rail_width_mm).unwrap_or(crate::kozijn::SASH_WINDOW_MEETING_RAIL_MM))
                }),
                outward: opens_outward.unwrap_or(open_type == "uitzet"),
                ..Default::default()
            }),
            glaslat.as_deref(),
        ),
        Some(Vakvulling::Deur {
            door_kind,
            leaves,
            opens_outward,
            glaslat,
            ..
        }) => (
            Some(SashSpec {
                door: true,
                pair: door_kind == "dubbel",
                folds: if door_kind == "vouw" { folding_leaves(*leaves, opening.width) } else { 0 },
                hinged: !matches!(
                    door_kind.as_str(),
                    "schuif" | "hefschuif" | "vouw" | "taats"
                ),
                outward: opens_outward.unwrap_or(false),
                stacked: None,
            }),
            glaslat.as_deref(),
        ),
        Some(_) => return (None, None, vec![], None),
        None => {
            let pt = cell.map_or(PanelType::FixedGlass, |c| c.panel_type);
            if pt != PanelType::FixedGlass && !pt.is_operable() {
                return (None, None, vec![], None);
            }
            let outward = match cell.and_then(|c| c.opening_direction) {
                Some(OpeningDirection::Outward) => true,
                Some(OpeningDirection::Inward) => false,
                _ => pt == PanelType::TopHung,
            };
            let sash = pt.is_operable().then_some(SashSpec {
                door: pt == PanelType::Door,
                stacked: (pt == PanelType::SashWindow).then(|| {
                    let spec = cell.and_then(|c| c.sash_window.as_ref());
                    (
                        spec.and_then(|s| s.meeting_rail_mm),
                        spec.and_then(|s| s.meeting_rail_width_mm).unwrap_or(crate::kozijn::SASH_WINDOW_MEETING_RAIL_MM),
                    )
                }),
                hinged: !matches!(
                    pt,
                    PanelType::Sliding
                        | PanelType::SashWindow
                        | PanelType::LiftSlide
                        | PanelType::Pivot
                        | PanelType::BottomHung
                ),
                outward,
                ..Default::default()
            });
            (sash, None)
        }
    };

    let system = frame.material.is_profile_system();
    let frame_ok = compatible_profile(&frame.profile.id, &frame.material);
    let frame_catalog = catalog_snapshot(&frame.profile.id, &frame.material);
    // Projects may have explicit system dimensions alongside a historic
    // stock reference. The saved dimensions describe the installed section.
    let frame_spec = frame.profile_snapshot.as_ref().or(frame_catalog);
    let sash_cell = cell.filter(|c| {
        c.sash_profile
            .as_ref()
            .is_none_or(|p| compatible_profile(&p.id, &frame.material))
    });
    let sash_id = sash_cell
        .and_then(|c| c.sash_profile.as_ref())
        .map(|p| p.id.as_str());
    let sash_catalog = sash_id.and_then(|id| catalog_snapshot(id, &frame.material));
    let sash_spec = sash_cell
        .and_then(|c| c.sash_profile_snapshot.as_ref())
        .or_else(|| {
            (system && sash_id.is_none_or(|id| id == frame.profile.id))
                .then_some(frame_spec)
                .flatten()
        })
        .or_else(|| {
            // Older timber templates use the frame stock as a door profile.
            let id = match sash_id {
                Some("deur-meranti-67x114") => "wood-meranti-67x114",
                Some(id) => id,
                None if system || sash.as_ref().is_some_and(|s| s.door) => &frame.profile.id,
                None => "raamhout-69x90",
            };
            catalog_snapshot(id, &frame.material)
        });
    let glazing_spec = if sash.is_some() {
        sash_spec.or(frame_spec)
    } else {
        frame_spec
    };
    let glazing_catalog = if sash.is_some() {
        sash_id.map_or(frame_catalog, |_| sash_catalog)
    } else {
        frame_catalog
    };
    let (min_glass_thickness, max_glass_thickness) =
        glazing_limits(glazing_spec, glazing_catalog, sash.is_some());
    let positive = |v: &f64| v.is_finite() && *v > 0.0;
    let carrier = if sash.is_some() {
        sash_spec
    } else {
        frame_spec
    };
    let rebate_depth = carrier.and_then(|s| s.sponning_diepte).filter(positive);
    let glass_thickness = cell.map_or_else(
        || crate::kozijn::Glazing::default().thickness_mm,
        |c| c.glazing.thickness_mm,
    );
    let glass_cover = glazing_spec.and_then(|s| s.glasinval).filter(positive);
    // An explicit Glaseinstand already excludes edge clearance (e.g. 20
    // inside a 28 mm Falz). Without it, allow 5 mm at each glass edge.
    let nominal_height = glazing_spec
        .and_then(|s| s.sponning_hoogte)
        .filter(positive)
        .unwrap_or_else(|| {
            glass_cover.map_or_else(|| norm_glasinval(&frame.material), |v| v + 5.0)
        });
    let system_width = sash_spec
        .and_then(|p| p.sash_face_width)
        .or_else(|| sash_catalog.and_then(|p| p.sash_face_width))
        .or_else(|| frame_spec.and_then(|p| p.sash_face_width))
        .or_else(|| frame_catalog.and_then(|p| p.sash_face_width))
        .filter(|n| system && positive(n));
    let sash_width = sash_cell
        .and_then(|c| c.sash_width)
        .filter(positive)
        .or(system_width)
        .unwrap_or(if system || sash.as_ref().is_some_and(|s| s.door) {
            frame.frame_width
        } else {
            69.0
        });
    let system_overlap = sash_spec
        .and_then(|s| s.sash_overlap)
        .or_else(|| sash_catalog.and_then(|s| s.sash_overlap))
        .or_else(|| frame_spec.and_then(|s| s.sash_overlap))
        .or_else(|| frame_catalog.and_then(|s| s.sash_overlap))
        .filter(|v| v.is_finite() && *v >= 0.0);
    let overlap = if let Some(s) = sash.as_ref().filter(|s| s.hinged) {
        let wood = matches!(frame.material, Material::Wood(_) | Material::WoodAluminum);
        // 69 mm stock with a 55 mm visible face gives a 14 mm interior
        // overlap. Pocket depth in the build direction cannot set this size.
        let fallback = match (wood, s.outward) {
            (true, true) => 17.0,
            (true, false) => 14.0,
            _ => 0.0,
        };
        system_overlap
            .unwrap_or(fallback)
            .min(article_overlap_limit.unwrap_or(frame.frame_width / 2.0).max(0.0))
            .min(sash_width)
    } else {
        0.0
    };
    let bead = cell
        .and_then(|c| c.glaslat.as_ref())
        .filter(|b| b.fits_carrier(&frame.material));
    let bead_position = match bead_side {
        Some("binnen") => GlaslatPosition::Binnen,
        Some("buiten") => GlaslatPosition::Buiten,
        _ => bead
            .map(|b| b.position)
            .or_else(|| glazing_spec.and_then(|s| s.bead_position))
            .unwrap_or(GlaslatPosition::Binnen),
    };
    let bead_height = bead
        .map(|b| b.height_mm)
        .filter(positive)
        .or_else(|| glazing_spec.and_then(|s| s.glaslat_hoogte).filter(positive))
        .unwrap_or_else(|| norm_glaslat_hoogte(&frame.material, nominal_height));
    let bead_width = bead
        .map(|b| b.width_mm)
        .filter(positive)
        .or_else(|| {
            glazing_spec
                .and_then(|s| s.glaslat_breedte)
                .filter(positive)
        })
        .or_else(|| {
            glazing_spec
                .and_then(|s| s.bead_width_base)
                .map(|base| base - glass_thickness)
                .filter(positive)
        })
        .unwrap_or(15.0);
    let known_clearance = frame_spec
        .and_then(|p| p.sash_clearance)
        .or_else(|| frame_catalog.and_then(|p| p.sash_clearance))
        .filter(positive);
    let known_gap = frame_spec
        .and_then(|p| p.meeting_gap)
        .or_else(|| frame_catalog.and_then(|p| p.meeting_gap))
        .filter(positive);
    let hinged = sash.as_ref().is_some_and(|s| s.hinged);
    let closing_seals: Vec<_> = sash_id.and_then(inward_window_pair)
        .filter(|pair| pair.1 == frame.profile.id
            && sash.as_ref().is_some_and(|s| s.hinged && !s.outward && !s.door))
        .into_iter().flat_map(|pair| pair.2.iter())
        .map(|&(position, article)| ClosingSeal { position, article_number: article.to_owned() })
        .collect();
    let system_seals = system.then(|| SystemSeals {
        profile_id: if frame_ok {
            frame.profile.id.clone()
        } else {
            String::new()
        },
        profile_name: if frame_ok {
            frame.profile.name.clone()
        } else {
            String::new()
        },
        hinged,
        sealing_levels: if !closing_seals.is_empty() { Some(closing_seals.len() as u8) } else { frame_spec
            .and_then(|p| p.sealing_levels)
            .or_else(|| frame_catalog.and_then(|p| p.sealing_levels))
            .filter(|v| {
                hinged && (1..=3).contains(v) && sash_id.is_none_or(|id| {
                    id == frame.profile.id || inward_window_frame(id) == Some(frame.profile.id.as_str())
                })
            }) },
        closing_seals,
        sash_overlap_mm: system_overlap.filter(|_| hinged).map(|_| overlap),
        unmet_required_overlap_mm: system_overlap.filter(|required| {
            hinged && article_overlap_limit.is_some() && *required > overlap + 1e-6
        }),
        sash_clearance_mm: known_clearance.filter(|_| hinged),
        meeting_gap_mm: known_gap.filter(|_| sash.as_ref().is_some_and(|s| s.pair)),
    });
    let make_fit = |host: Rect2D| {
        let day = if sash.is_some() {
            host.inset(sash_width)
        } else {
            host.clone()
        };
        let available = if sash.is_some() {
            (day.x - host.x).min(day.y - host.y)
        } else {
            frame.frame_width.max(0.0)
        };
        let height = nominal_height.min(available);
        let cover = glass_cover.unwrap_or(height - 5.0).min(height);
        GlazingFit {
            system_seals: system_seals.clone(),
            contours: None,
            sash_outer: sash.is_some().then_some(host),
            rebate: day.inset(-height),
            glass: day.inset(-cover),
            day,
            glass_thickness,
            min_glass_thickness,
            max_glass_thickness,
            rebate_depth,
            seal_thickness: 2.0,
            bead_height,
            bead_width,
            bead_material: bead
                .map(|b| b.material.trim())
                .filter(|name| !name.is_empty())
                .unwrap_or(frame.material.label_nl())
                .to_owned(),
            bead_mitered: bead.map_or(true, |b| b.mitered),
            bead_position,
        }
    };
    let outer = opening.inset(-overlap);
    let mount = sash.as_ref().map(|s| {
        // Older snapshots already contain the glazing data but not the
        // operating-sash shoulder dimensions. Recover those from its profile.
        let catalog = catalog_snapshot(&frame.profile.id, &frame.material);
        let clearance = known_clearance.unwrap_or(4.0);
        SashMount {
            clearance: clearance.min((frame.frame_width - overlap - 1.).max(0.)),
            seat_depth: frame_spec
                .and_then(|p| p.sash_seat_depth)
                .filter(positive)
                .or_else(|| catalog.and_then(|p| p.sash_seat_depth)),
            outward: s.outward,
            pair: s.pair,
            timber: matches!(frame.material, Material::Wood(_) | Material::WoodAluminum),
        }
    });
    let folds = sash.as_ref().map_or(0, |s| s.folds);
    if folds >= 2 {
        let gap = known_gap.unwrap_or(6.0);
        let width = ((outer.width - gap * (folds - 1) as f64) / folds as f64).max(0.0);
        let mut leaves = (0..folds).map(|i| make_fit(Rect2D { x: outer.x + i as f64 * (width + gap), width, ..outer }));
        (leaves.next(), leaves.next(), leaves.collect(), mount)
    } else if let Some((meeting, rail_width)) = sash.as_ref().and_then(|s| s.stacked) {
        // Two sashes that slide past each other: the upper one outside, the
        // lower one inside. Their meeting rails stand one behind the other,
        // so in the elevation the two overlap by one rail.
        // the wisseldorpels are slimmer than the other rails
        let rail = rail_width.min(sash_width).min(outer.height / 4.0);
        let slimmer = (sash_width - rail).max(0.0);
        let least = 2.0 * rail + SASH_WINDOW_MIN_DAY_MM;
        let up = meeting
            .filter(|m| m.is_finite())
            .unwrap_or(outer.height / 2.0)
            .clamp(least.min(outer.height / 2.0), (outer.height - least).max(outer.height / 2.0));
        let middle = outer.y + outer.height - up;
        let upper = Rect2D { height: middle + rail / 2.0 - outer.y, ..outer };
        let lower = Rect2D { y: middle - rail / 2.0, height: outer.y + outer.height - (middle - rail / 2.0), ..outer };
        // the day, the rebate and the glass of each sash reach that much
        // further toward the wisseldorpel
        let mut above = make_fit(upper);
        for r in [&mut above.day, &mut above.rebate, &mut above.glass] {
            r.height += slimmer;
        }
        let mut below = make_fit(lower);
        for r in [&mut below.day, &mut below.rebate, &mut below.glass] {
            r.y -= slimmer;
            r.height += slimmer;
        }
        (Some(above), Some(below), vec![], mount)
    } else if sash.as_ref().map_or(false, |s| s.pair) {
        // Two independent leaves meet at the centre; the frame overlap
        // applies only at the jambs. A 6 mm meeting gap is the model default.
        let gap = known_gap.unwrap_or(6.0).min(outer.width);
        let half = (outer.width - gap) / 2.0;
        let left = Rect2D {
            width: half,
            ..outer
        };
        let right = Rect2D {
            x: left.x + half + gap,
            ..left
        };
        (Some(make_fit(left)), Some(make_fit(right)), vec![], mount)
    } else {
        (Some(make_fit(outer)), None, vec![], mount)
    }
}

#[cfg(test)]
mod glass_range_tests {
    use super::*;
    use crate::{kozijn::Kozijn, production::compute_production_data};

    #[test]
    fn fixed_and_opening_glass_follow_their_own_catalog_limits() {
        let mut k = Kozijn::new("Glasbereik", "AL1", 1200., 1500.);
        k.frame.material = Material::Aluminum;
        k.frame.profile.id = "schuco-aws70hi".into();
        // Projects from before the split stored the common 11–62 mm range.
        k.frame.profile_snapshot = serde_json::from_str(r#"{"minGlassThickness":11,"maxGlassThickness":62}"#).unwrap();
        for (thickness, fixed, vent) in [(11., true, false), (21., true, true),
            (52., true, true), (53., false, true), (62., false, true), (63., false, false)] {
            for (kind, expected) in [(PanelType::FixedGlass, fixed), (PanelType::TurnTilt, vent)] {
                k.cells[0].change_panel_type(kind, &k.frame);
                k.cells[0].glazing.thickness_mm = thickness;
                let row = compute_production_data(&k).glass_list.remove(0);
                assert_eq!(row.production_ready, expected, "{kind:?}, {thickness} mm: {:?}", row.production_issue);
            }
        }
    }

    #[test]
    fn saved_narrower_article_and_explicit_role_ranges_survive_reopening() {
        let catalog = catalog_snapshot("reynaers-masterline8", &Material::Aluminum);
        let saved: ProfileSnapshot = serde_json::from_str(r#"{"maxGlassThickness":48}"#).unwrap();
        assert_eq!(glazing_limits(Some(&saved), catalog, false).1, Some(48.));
        let mut own = saved;
        own.max_glass_thickness_fixed = Some(40.);
        own.max_glass_thickness_vent = Some(46.);
        let reopened = serde_json::from_value(serde_json::to_value(own).unwrap()).unwrap();
        assert_eq!(glazing_limits(Some(&reopened), None, false).1, Some(40.));
        assert_eq!(glazing_limits(Some(&reopened), None, true).1, Some(46.));
        assert_eq!(glazing_limits(None, catalog, false).1, Some(62.));
        assert_eq!(glazing_limits(None, catalog, true).1, Some(72.));
    }
}

#[cfg(test)]
mod sash_window_tests {
    use crate::geometry::compute_2d_geometry;
    use crate::kozijn::{Kozijn, PanelType};
    use crate::production::compute_production_data;

    fn window() -> Kozijn {
        let mut k = Kozijn::new("Schuifraam", "K50", 1000.0, 1800.0);
        k.change_cell_opening(0, PanelType::SashWindow, None).unwrap();
        k
    }

    #[test]
    fn a_verticaal_schuifraam_is_two_sashes_that_overlap_by_their_meeting_rail() {
        let k = window();
        let g = compute_2d_geometry(&k);
        let fw = k.frame.frame_width;
        let cell = &g.cell_rects[0];
        let (upper, lower) = (cell.fit.as_ref().expect("the upper sash"), cell.second_fit.as_ref().expect("the lower sash"));
        let (up, low) = (upper.sash_outer.as_ref().unwrap(), lower.sash_outer.as_ref().unwrap());
        // both between the jambs, the upper one under the head, the lower one on the sill
        for sash in [up, low] {
            assert!((sash.x - fw).abs() < 1e-6 && (sash.width - (1000.0 - 2.0 * fw)).abs() < 1e-6, "{sash:?}");
        }
        assert!((up.y - fw).abs() < 1e-6 && (low.y + low.height - (1800.0 - fw)).abs() < 1e-6);
        // their meeting rails stand one behind the other, halfway up
        let rail = up.y + up.height - low.y;
        assert!((rail - 40.0).abs() < 1e-6, "one wisseldorpel of overlap: {rail}");
        // the wisseldorpel is slimmer than the top rail: 40 against the 69 of the raamhout
        assert!((upper.day.y - up.y - 69.0).abs() < 1e-6 && (up.y + up.height - (upper.day.y + upper.day.height) - 40.0).abs() < 1e-6);
        assert!((lower.day.y - low.y - 40.0).abs() < 1e-6 && (low.y + low.height - (lower.day.y + lower.day.height) - 69.0).abs() < 1e-6);
        let middle = (up.y + up.height + low.y) / 2.0;
        assert!((middle - 900.0).abs() < 1e-6, "{middle}");
        // each has its own glass, inside its own wood
        for (fit, sash) in [(upper, up), (lower, low)] {
            assert!(fit.day.height > 500.0 && fit.glass.height > fit.day.height && fit.glass.y > sash.y);
        }
        assert!(upper.day.y + upper.day.height < lower.day.y, "wood between the two panes");
        let prod = compute_production_data(&k);
        assert_eq!(prod.glass_list.iter().map(|p| p.quantity).sum::<u32>(), 2, "{:?}", prod.glass_list.iter().map(|p| (&p.piece_id, p.quantity)).collect::<Vec<_>>());
    }

    #[test]
    fn the_wisseldorpel_is_set_by_its_height_and_keeps_glass_in_both_sashes() {
        let mut k = window();
        k.set_cell_sash_window(0, Some(1100.0), true).unwrap();
        let g = compute_2d_geometry(&k);
        let (up, low) = (g.cell_rects[0].fit.as_ref().unwrap().sash_outer.clone().unwrap(), g.cell_rects[0].second_fit.as_ref().unwrap().sash_outer.clone().unwrap());
        let middle = (up.y + up.height + low.y) / 2.0;
        assert!((1800.0 - k.frame.frame_width - middle - 1100.0).abs() < 1e-6, "{middle}");
        // saved and read again
        let json = serde_json::to_value(&k).unwrap();
        assert_eq!(json["cells"][0]["panelType"], "sash_window");
        assert_eq!(json["cells"][0]["sashWindow"]["meetingRailMm"], 1100.0);
        assert_eq!(json["cells"][0]["sashWindow"]["upperFixed"], true);
        let again: Kozijn = serde_json::from_value(json).unwrap();
        assert_eq!(again.cells[0].sash_window, k.cells[0].sash_window);
        // too high or too low: refused with the nearest height, and nothing changes
        let error = k.set_cell_sash_window(0, Some(1650.0), false).unwrap_err();
        assert!(error.contains("geen glas"), "{error}");
        assert_eq!(k.cells[0].sash_window.as_ref().unwrap().meeting_rail_mm, Some(1100.0));
        assert!(k.set_cell_sash_window(0, Some(-5.0), false).is_err());
        // back to halfway up, both sliding: nothing is kept
        k.set_cell_sash_window(0, None, false).unwrap();
        assert!(k.cells[0].sash_window.is_none());
        // another kind of window has no wisseldorpel
        let mut plain = Kozijn::new("Vast", "K51", 1000.0, 1800.0);
        assert!(plain.set_cell_sash_window(0, Some(900.0), false).is_err());
        assert!(serde_json::to_value(&plain).unwrap()["cells"][0].get("sashWindow").is_none());
    }
}

#[cfg(test)]
mod sash_window_list_tests {
    use crate::kozijn::{Kozijn, PanelType};

    #[test]
    fn the_sashes_are_listed_as_upper_and_lower_and_must_fit_one_behind_the_other() {
        let mut k = Kozijn::new("Schuifraam", "K52", 1000.0, 1800.0);
        k.change_cell_opening(0, PanelType::SashWindow, None).unwrap();
        let prod = crate::production::compute_production_data(&k);
        let glass: Vec<_> = prod.glass_list.iter().map(|p| p.piece_id.as_str()).collect();
        assert_eq!(glass, ["K52-V1-B", "K52-V1-O"]);
        assert!(prod.cut_list.iter().any(|c| c.piece_id.starts_with("K52-V1-B-")) && prod.cut_list.iter().any(|c| c.piece_id.starts_with("K52-V1-O-")));
        // the wisseldorpels are listed as such, and the strip between them
        let rails: Vec<_> = prod.cut_list.iter().filter(|c| c.profile_name.starts_with("Wisseldorpel 40x")).map(|c| c.piece_id.as_str()).collect();
        assert_eq!(rails, ["K52-V1-B-RDO", "K52-V1-O-RDB"]);
        // the sashes get the thickness that fits a frame of 114: (114 - 40) / 2, but no thinner than 38
        assert_eq!(k.cells[0].sash_depth, Some(38.0));
        let too_deep = |k: &Kozijn| crate::validation::validate(k).iter().any(|e| matches!(e, crate::validation::ValidationError::SashWindowTooDeep(0, ..)));
        assert!(too_deep(&k), "two sashes of 38 and 40 of stops ask 116");
        k.frame.frame_depth = 139.0;
        assert!(!too_deep(&k));
        assert_eq!(crate::kozijn::sash_window_depth(139.0), 49.0);
        assert_eq!(crate::kozijn::sash_window_depth(200.0), 56.0);
        k.cells[0].sash_depth = Some(56.0);
        assert!(too_deep(&k), "152 in a frame of 139");
        // a wisseldorpel of its own width
        k.set_cell_sash_window_with(0, None, false, Some(50.0)).unwrap();
        let g = crate::geometry::compute_2d_geometry(&k);
        let (up, low) = (g.cell_rects[0].fit.as_ref().unwrap().sash_outer.clone().unwrap(), g.cell_rects[0].second_fit.as_ref().unwrap().sash_outer.clone().unwrap());
        assert!((up.y + up.height - low.y - 50.0).abs() < 1e-6);
        assert!(k.set_cell_sash_window_with(0, None, false, Some(5.0)).is_err());
        // it is held and locked, like a sliding window
        assert!(k.cells[0].hardware_set.as_ref().is_some_and(|h| h.hinges.is_none() && h.locking.is_some()), "{:?}", k.cells[0].hardware_set);
    }
}

#[cfg(test)]
mod sash_window_section_tests {
    use crate::connection_section::{Lang, ShapeKind};
    use crate::edge::EdgeConfig;
    use crate::kozijn::{Kozijn, PanelType};

    fn window() -> Kozijn {
        let mut k = Kozijn::new("Schuifraam", "K53", 1000.0, 1800.0);
        k.frame.frame_depth = 139.0;
        k.change_cell_opening(0, PanelType::SashWindow, None).unwrap();
        for side in 0..4 {
            k.frame.set_edge_config(side, &serde_json::to_string(&EdgeConfig::default()).unwrap()).unwrap();
        }
        k.frame.set_aansluiting(r#"{"wall":{"outerLeafMm":100,"neggeMm":70,"cavityMm":140,"insulationMm":120,"innerLeafMm":150},"raam":{"show":true}}"#).unwrap();
        k
    }

    #[test]
    fn the_jamb_holds_two_sashes_one_behind_the_other_with_a_parting_bead_between() {
        let k = window();
        assert_eq!(k.cells[0].sash_depth, Some(49.0));
        let jamb = k.connection_section_in(0, Lang::Nl);
        let of = |kind: ShapeKind| jamb.shapes.iter().filter(|s| s.kind == kind && !s.line).collect::<Vec<_>>();
        let sashes = of(ShapeKind::Sash);
        assert_eq!(sashes.len(), 2, "the upper and the lower sash");
        let span = |s: &&crate::connection_section::SectionShape, axis: usize| {
            let v: Vec<f64> = s.points.iter().map(|p| p[axis]).collect();
            (v.iter().cloned().fold(f64::MAX, f64::min), v.iter().cloned().fold(f64::MIN, f64::max))
        };
        // along the depth: the upper sash outside, then 10 of parting bead, then the lower sash, then 15 of stop
        let (upper, lower) = (span(&sashes[0], 1), span(&sashes[1], 1));
        assert!((upper.1 - upper.0 - 48.0).abs() < 1e-6 && (lower.1 - lower.0 - 48.0).abs() < 1e-6, "49 less the play: {upper:?} {lower:?}");
        assert!((lower.0 - upper.1 - 11.0).abs() < 1e-6, "the scheidingslat and the play: {upper:?} {lower:?}");
        assert!((139.0 - 15.0 - lower.1 - 0.5).abs() < 1e-6);
        // both slide along the same face of the jamb
        assert_eq!(span(&sashes[0], 0), span(&sashes[1], 0));
        let mut hinged = k.clone();
        hinged.cells[0].change_panel_type(PanelType::FixedGlass, &hinged.frame);
        assert_eq!(of(ShapeKind::Lat).len() - hinged.connection_section_in(0, Lang::Nl).shapes.iter().filter(|s| s.kind == ShapeKind::Lat && !s.line).count(), 2, "the scheidingslat and the binnenaanslaglat");
        assert_eq!(of(ShapeKind::Glass).len(), 2);
        let legend: Vec<_> = jamb.legend.iter().map(|l| l.text.as_str()).collect();
        for word in ["Bovenraam 49 × 69", "Onderraam 49 × 69", "Scheidingslat", "Binnenaanslaglat"] {
            assert!(legend.iter().any(|t| t.contains(word)), "{word} in {legend:?}");
        }
        // the frame member has no rebate cut into it: a block with the outside stop left on
        let frame = of(ShapeKind::Frame);
        assert_eq!(frame.len(), 1);
        // at the head only the upper sash reaches the frame
        let head = k.connection_section_in(2, Lang::Nl);
        assert_eq!(head.shapes.iter().filter(|s| s.kind == ShapeKind::Sash).count(), 1);
        assert!(k.connection_section_in(0, Lang::En).legend.iter().any(|l| l.text.starts_with("Upper sash")));
        // on the sill stands the lower sash, behind the binnenaanslaglat; nothing of it in the wood of the sill
        let sill = k.connection_section_in(3, Lang::Nl);
        let on_sill: Vec<_> = sill.shapes.iter().filter(|s| s.kind == ShapeKind::Sash).collect();
        assert_eq!(on_sill.len(), 1);
        assert!(sill.legend.iter().any(|l| l.text.starts_with("Onderraam 49 × 69")), "{:?}", sill.legend.iter().map(|l| &l.text).collect::<Vec<_>>());
        assert!(sill.legend.iter().any(|l| l.text.starts_with("Binnenaanslaglat")));
    }

    #[test]
    fn the_wisseldorpels_have_a_section_of_their_own_with_a_schuine_sluitnaad() {
        use crate::connection_section::MEETING_RAILS;
        let k = window();
        assert_eq!(k.detail_sides(), [0, 1, 2, 3, MEETING_RAILS]);
        let section = k.connection_section_in(MEETING_RAILS, Lang::Nl);
        assert!(!section.is_plan() && section.notes.is_empty());
        let rails: Vec<_> = section.shapes.iter().filter(|s| s.kind == ShapeKind::Sash).collect();
        assert_eq!(rails.len(), 2);
        // on the sheet: the depth to the right, up is up. Frame 139, sashes of 49: the upper one from 16,
        // the lower one to 124; the sluitnaad runs from 67 at the top of the rails to 73 at their bottom
        let at = |s: &crate::connection_section::SectionShape, y: f64| -> Vec<f64> {
            let mut xs: Vec<f64> = s.points.iter().filter(|p| (p[1] - y).abs() < 1e-6).map(|p| p[0]).collect();
            xs.sort_by(f64::total_cmp);
            xs
        };
        assert_eq!(at(rails[0], -20.0), [16.5, 67.0], "the upper rail at its top");
        assert_eq!(at(rails[0], 20.0), [16.5, 73.0], "and at its bottom, where it is thickest");
        assert_eq!(at(rails[1], -20.0), [67.0, 123.5], "the lower rail at its top, where it is thickest");
        assert_eq!(at(rails[1], 20.0), [73.0, 123.5]);
        // the joint itself, and the faces of the frame for the place of it all
        let joint: Vec<_> = section.shapes.iter().filter(|s| s.kind == ShapeKind::Seal && s.line).collect();
        assert_eq!(joint[0].points, [[73.0, 20.0], [67.0, -20.0]]);
        assert_eq!(section.shapes.iter().filter(|s| s.kind == ShapeKind::Drawn && s.dash.is_some()).count(), 2);
        // the glass of the upper sash goes up, that of the lower one down
        let glass: Vec<_> = section.shapes.iter().filter(|s| s.kind == ShapeKind::Glass).collect();
        assert!(glass[0].points.iter().all(|p| p[1] <= -5.0 + 1e-6) && glass[1].points.iter().all(|p| p[1] >= 5.0 - 1e-6));
        let legend: Vec<_> = section.legend.iter().map(|l| l.text.as_str()).collect();
        for word in ["Wisseldorpel bovenraam 57 × 40", "Wisseldorpel onderraam 57 × 40", "Schuine sluitnaad"] {
            assert!(legend.iter().any(|t| t.contains(word)), "{word} in {legend:?}");
        }
        assert!(k.connection_section_in(MEETING_RAILS, Lang::De).legend.iter().any(|l| l.text.starts_with("Mittelriegel")));
        assert_eq!(crate::connection_section::side_name(MEETING_RAILS, Lang::Nl), "Wisseldorpel");
        // a wider wisseldorpel is drawn at its own height
        let mut wide = k.clone();
        wide.set_cell_sash_window_with(0, None, false, Some(50.0)).unwrap();
        assert!(wide.connection_section_in(MEETING_RAILS, Lang::Nl).legend.iter().any(|l| l.text.ends_with("57 × 50")));
        // the cut list names the rail at its thick edge
        let prod = crate::production::compute_production_data(&k);
        assert_eq!(prod.cut_list.iter().filter(|c| c.profile_name == "Wisseldorpel 40x57 mm, sluitnaad schuin").count(), 2);
        // a schuifraam in the free layout has the section too; a frame without one has not
        let mut free = Kozijn::new("Vrij", "K55", 1000.0, 1800.0);
        free.frame.frame_depth = 139.0;
        free.layout = Some(crate::layout::raam("verticaalschuif"));
        assert_eq!(free.detail_sides(), [MEETING_RAILS]);
        assert_eq!(free.connection_section_in(MEETING_RAILS, Lang::Nl).shapes.iter().filter(|s| s.kind == ShapeKind::Sash).count(), 2);
        let plain = Kozijn::new("Vast", "K56", 1000.0, 1800.0);
        assert!(plain.detail_sides().is_empty());
        assert!(plain.connection_section_in(MEETING_RAILS, Lang::Nl).shapes.is_empty());
    }

    #[test]
    fn a_frame_too_shallow_for_two_sashes_keeps_its_plain_section() {
        let mut k = window();
        k.cells[0].sash_depth = Some(70.0);
        let jamb = k.connection_section_in(0, Lang::Nl);
        assert_eq!(jamb.shapes.iter().filter(|s| s.kind == ShapeKind::Sash).count(), 0);
        assert!(crate::validation::validate(&k).iter().any(|e| matches!(e, crate::validation::ValidationError::SashWindowTooDeep(..))));
        if let Ok(keep) = std::env::var("OFS_KEEP_PDF") {
            let project = crate::kozijn::Project::new("P", "1");
            crate::export::pdf::generate_workshop_pdf(&window(), &project, &keep).unwrap();
        }
    }
}

#[cfg(test)]
mod sash_window_hardware_tests {
    use crate::kozijn::{Kozijn, PanelType};

    #[test]
    fn each_sliding_sash_hangs_on_two_spring_balances() {
        let mut k = Kozijn::new("Schuifraam", "K54", 1000.0, 1800.0);
        k.frame.frame_depth = 139.0;
        k.change_cell_opening(0, PanelType::SashWindow, None).unwrap();
        let balances = |k: &Kozijn| crate::production::compute_production_data(k).hardware_list.iter().filter(|h| h.component == "Veerbalans").map(|h| h.quantity).sum::<u32>();
        assert_eq!(balances(&k), 4, "both sashes slide");
        k.set_cell_sash_window(0, None, true).unwrap();
        assert_eq!(balances(&k), 2, "the upper sash is fixed");
        let list = crate::production::compute_production_data(&k).hardware_list;
        // each balance carries half of its sash: the lower sash of 866 x 900 with two panes of glass
        let lower = list.iter().find(|h| h.component == "Veerbalans").unwrap();
        assert_eq!(lower.piece_id.as_deref(), Some("K54-V1-O"));
        assert!(lower.description.starts_with("onderraam: geschat ") && lower.description.contains(" kg per balans"), "{}", lower.description);
        let kilos: f64 = lower.description.split("geschat ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
        assert!((15.0..45.0).contains(&kilos), "{kilos}");
        assert!(list.iter().all(|h| h.component != "Scharnier"), "no hinges on a sash that slides");
        assert!(list.iter().any(|h| h.component == "Sluiting"));
        // another window has none
        let plain = Kozijn::new("Vast", "K55", 1000.0, 1800.0);
        assert_eq!(balances(&plain), 0);
    }
}

#[cfg(test)]
mod sash_window_layout_tests {
    use crate::kozijn::Kozijn;

    #[test]
    fn a_verticaal_schuifraam_in_the_free_layout_has_its_two_sashes_too() {
        let mut k = Kozijn::new("Vrij", "K56", 1000.0, 1800.0);
        k.layout = Some(crate::layout::raam("verticaalschuif"));
        let g = crate::geometry::compute_2d_geometry(&k);
        let cell = &g.cell_rects[0];
        let (up, low) = (cell.fit.as_ref().unwrap().sash_outer.clone().expect("upper"), cell.second_fit.as_ref().expect("the lower sash").sash_outer.clone().unwrap());
        assert!((up.y + up.height - low.y - 40.0).abs() < 1e-6, "they overlap by the wisseldorpel");
        assert!((up.x - low.x).abs() < 1e-6 && (up.width - low.width).abs() < 1e-6);
        let prod = crate::production::compute_production_data(&k);
        let glass: Vec<_> = prod.glass_list.iter().map(|p| p.piece_id.as_str()).collect();
        assert_eq!(glass, ["K56-V1-B", "K56-V1-O"]);
        assert_eq!(prod.cut_list.iter().filter(|c| c.profile_name.starts_with("Wisseldorpel")).count(), 2);
        // a plain window in the free layout is one sash, as before
        let mut plain = Kozijn::new("Vrij", "K57", 1000.0, 1800.0);
        plain.layout = Some(crate::layout::raam("draai"));
        assert!(crate::geometry::compute_2d_geometry(&plain).cell_rects[0].second_fit.is_none());
    }

    #[test]
    fn the_wisseldorpels_of_the_free_layout_can_be_set_and_the_sashes_fit_the_frame() {
        let mut k = Kozijn::new("Vrij", "K58", 1000.0, 1800.0);
        k.frame.frame_depth = 139.0;
        k.layout = Some(crate::layout::raam("verticaalschuif"));
        let halfway = crate::geometry::compute_2d_geometry(&k).cell_rects[0].second_fit.as_ref().unwrap().sash_outer.clone().unwrap().y;
        // as the app sends it: the wisseldorpels 300 higher than halfway and 50 wide
        let json = serde_json::to_string(&k.layout).unwrap().replace(r#""openType":"verticaalschuif""#, r#""openType":"verticaalschuif","sashWindow":{"meetingRailMm":1133,"meetingRailWidthMm":50}"#);
        k.layout = serde_json::from_str(&json).unwrap();
        assert!(serde_json::to_string(&k.layout).unwrap().contains(r#""sashWindow":{"meetingRailMm":1133.0,"meetingRailWidthMm":50.0}"#));
        let g = crate::geometry::compute_2d_geometry(&k);
        let cell = &g.cell_rects[0];
        let (up, low) = (cell.fit.as_ref().unwrap().sash_outer.clone().unwrap(), cell.second_fit.as_ref().unwrap().sash_outer.clone().unwrap());
        assert!((up.y + up.height - low.y - 50.0).abs() < 1e-6, "they overlap by a wisseldorpel of 50");
        assert!((halfway + 20.0 - (low.y + 25.0) - 300.0).abs() < 1.0, "300 higher: {halfway} {}", low.y);
        // the cut list names the rails by their width and by the thickness that fits a frame of 139
        let prod = crate::production::compute_production_data(&k);
        assert_eq!(prod.cut_list.iter().filter(|c| c.profile_name == "Wisseldorpel 50x57 mm, sluitnaad schuin").count(), 2, "{:?}", prod.cut_list.iter().map(|c| &c.profile_name).collect::<Vec<_>>());
        assert!(k.connection_section_in(crate::connection_section::MEETING_RAILS, crate::connection_section::Lang::Nl).legend.iter().any(|l| l.text.ends_with("57 × 50")));
        // a plain window never writes the field
        assert!(!serde_json::to_string(&crate::layout::raam("draai")).unwrap().contains("sashWindow"));
    }
}
