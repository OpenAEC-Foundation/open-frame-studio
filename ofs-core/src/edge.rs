//! The connection of a frame to the wall.
//!
//! Per side of the frame: what carries it (one carrier: a spouwlat, a rekje, a
//! stelkozijn, what is already in the wall), where the water goes (one
//! water-shedding line), where the air stops (a seal per plane), and the parts
//! that belong to that side. Per frame: the wall it stands in and who delivers
//! what. The rules of KVT katern 11 and BRL 0801 are findings, not refusals:
//! the maker decides.

use serde::{Deserialize, Serialize};

use crate::profile::ProfileRef;

/// The most loose timber parts on one side of a frame, beside the carrier.
pub const MAX_LATTEN: usize = 6;
/// The most other parts (waterslag, lood, …) on one side of a frame.
pub const MAX_PARTS: usize = 12;
/// A batten wider than this is no longer a batten but a rekje.
pub const REKJE_FROM_MM: f64 = 100.0;
/// BRL 0801: the carrier against a stone or concrete inner leaf.
pub const MIN_THICKNESS_STONE_MM: f64 = 38.0;
/// BRL 0801: the carrier against a timber inner leaf, thickness and width.
pub const MIN_THICKNESS_WOOD_MM: f64 = 27.0;
pub const MIN_WIDTH_WOOD_MM: f64 = 44.0;
/// BRL 0801: anchors at most this far apart.
pub const MAX_ANCHOR_SPACING_MM: f64 = 700.0;
/// KVT 11.6.3: nails at most this far apart.
pub const MAX_NAIL_SPACING_MM: f64 = 300.0;
/// KVT 11.7.2: the least width of the water-shedding layer at the jambs, the
/// head and the sill.
pub const MIN_WATER_MM: [f64; 4] = [80.0, 80.0, 150.0, 100.0];

/// Edge configuration — how the kozijn connects to the wall at one side.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", from = "EdgeConfigRead")]
pub struct EdgeConfig {
    /// The form machined into the wall side of the frame.
    pub randsponning_type: RandsponningType,
    pub randsponning_depth: f64,
    pub randsponning_width: f64,
    /// Old files contain unused width/depth defaults. Only opt in explicitly.
    pub custom_rebate: bool,
    #[serde(skip_serializing_if="Option::is_none")]
    pub dts_article: Option<String>,
    #[serde(skip_serializing_if="Option::is_none")]
    pub sill_fastener: Option<String>,
    pub slide_left: bool,
    pub extra_locks: bool,
    #[serde(skip_serializing_if="Option::is_none")]
    pub hs_study: Option<crate::hs_study::Input>,
    /// Section design intent only. Does not designate a certified sill or alter CNC data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timber_detail: Option<TimberDetail>,
    /// What carries the frame on this side; `None` where it stands straight
    /// against the structure (a timber stud, an existing opening).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub carrier: Option<Carrier>,
    /// Other timber on this side that is not the carrier: an aftimmerlat, a
    /// filler, a strip.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub overig: Vec<EdgeLat>,
    /// The water-shedding line on the cavity side.
    pub water: WaterLine,
    /// The seal in each plane of the joint between frame and wall.
    pub seals: Seals,
    /// Interior membrane type
    pub folie_binnen: FolieType,
    /// Exterior membrane type
    pub folie_buiten: FolieType,
    /// The parts that belong to this side: a waterslag, lead, a kopschot.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<EdgePart>,
    /// The room left for setting the frame, in mm.
    pub stelruimte_mm: f64,
    /// Anchor spacing in mm (BRL 0801: at most 700).
    pub anchor_spacing_mm: f64,
    /// Reveal finishing (dagafwerking)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dagafwerking: Option<String>,
    /// How deep the frame sits in the wall (inbouwdiepte)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbouwdiepte_mm: Option<f64>,
}

fn default_randsponning_depth() -> f64 { 5.0 }
fn default_randsponning_width() -> f64 { 46.0 }
fn default_anchor_spacing() -> f64 { MAX_ANCHOR_SPACING_MM }
fn default_stelruimte() -> f64 { 5.0 }
fn default_nail_spacing() -> f64 { MAX_NAIL_SPACING_MM }
fn default_true() -> bool { true }

impl Default for EdgeConfig {
    fn default() -> Self {
        Self {
            randsponning_type: RandsponningType::Vlak,
            randsponning_depth: default_randsponning_depth(),
            randsponning_width: default_randsponning_width(),
            custom_rebate: false,
            dts_article: None,
            sill_fastener: None,
            slide_left: false,
            extra_locks: false,
            hs_study: None,
            timber_detail: None,
            carrier: Some(Carrier::default()),
            overig: Vec::new(),
            water: WaterLine::default(),
            seals: Seals::default(),
            folie_binnen: FolieType::Dampremmend,
            folie_buiten: FolieType::Dampopen,
            parts: Vec::new(),
            stelruimte_mm: default_stelruimte(),
            anchor_spacing_mm: default_anchor_spacing(),
            dagafwerking: None,
            inbouwdiepte_mm: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimberDetail {
    /// Measured hanging gaps per leaf, independent of the profile overlap.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub measured_gaps: std::collections::BTreeMap<String, f64>,
    pub gap: f64,
    pub stops: f64,
    pub slope: f64,
    pub channel: Channel,
    pub sill: DetailSill,
    pub base: f64,
    pub above_water: Option<f64>,
    pub ventilation: Ventilation,
    pub protected_head: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Channel { None, Small, Large }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DetailSill { Wood, Composite, Stone, Plastic }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ventilation { Slots, Holes, None }

impl EdgeConfig {
    /// A side on which nothing is fixed to the frame.
    pub fn bare() -> Self {
        Self { carrier: None, ..Self::default() }
    }

    /// How far the timber of this side stands out from the frame, in mm: the
    /// parts stand beside each other across its depth, so the thickest counts.
    pub fn outward_mm(&self) -> f64 {
        let carrier = self.carrier.as_ref().map_or(0.0, |c| c.height);
        self.overig.iter().map(|lat| lat.height).fold(carrier, f64::max)
    }
}

/// The form of the wall side of the frame. A square ("haakse") side is a flat
/// one: older projects that say `haaks` open as `vlak`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RandsponningType {
    /// Vlak — no rebate.
    #[default]
    #[serde(alias = "haaks")]
    Vlak,
    /// Kalksponning — takes the plaster or masonry, and the carrier.
    Kalksponning,
    /// Renovatiesponning — rebate for installing into existing openings.
    Renovatie,
}

impl RandsponningType {
    pub fn label_nl(&self) -> &'static str {
        match self {
            Self::Vlak => "Vlak (geen sponning)",
            Self::Kalksponning => "Kalksponning",
            Self::Renovatie => "Renovatiesponning",
        }
    }
}

/// What carries the frame on one side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CarrierKind {
    /// Spouwlat: one batten that bridges the cavity, at most 100 mm wide.
    #[default]
    Spouwlat,
    /// Rekje: what a batten wider than 100 mm becomes.
    Rekje,
    /// Stelkozijn: a sub-frame the frame is set in later.
    Stelkozijn,
    /// The spouwlat that is already in the wall (renovation).
    BestaandeLat,
    /// The old frame, kept as the carrier (renovation).
    BestaandKozijn,
    /// A strip, of plywood for instance, against what is there.
    Strook,
    /// A steel angle on the inner leaf.
    StalenHoek,
}

impl CarrierKind {
    pub fn label_nl(self) -> &'static str {
        match self {
            Self::Spouwlat => "Spouwlat",
            Self::Rekje => "Rekje",
            Self::Stelkozijn => "Stelkozijn",
            Self::BestaandeLat => "Bestaande spouwlat",
            Self::BestaandKozijn => "Bestaand kozijn",
            Self::Strook => "Strook",
            Self::StalenHoek => "Stalen hoek",
        }
    }

    /// A carrier the maker saws: it has a section and a timber.
    pub fn is_made(self) -> bool {
        matches!(self, Self::Spouwlat | Self::Rekje | Self::Stelkozijn | Self::Strook)
    }
}

/// How the carrier meets the frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CarrierJoint {
    /// Flat against the wall side, glued and nailed or stapled.
    #[default]
    VlakVerlijmd,
    /// A tongue in a groove of the frame, glued.
    NokInGroef,
    /// Flat and only screwed, so it can still come off on site.
    VlakGeschroefd,
    /// Not fixed to the frame: a setting room between them.
    Los,
}

impl CarrierJoint {
    /// A glued carrier counts as airtight against the frame (BRL 0801).
    pub fn is_glued(self) -> bool {
        matches!(self, Self::VlakVerlijmd | Self::NokInGroef)
    }
}

/// How the timber of a carrier is treated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Finish {
    #[default]
    Gegrond,
    Ongegrond,
    Verduurzaamd,
}

/// The carrier of one side of a frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Carrier {
    #[serde(default)]
    pub kind: CarrierKind,
    /// The section it has, when it was drawn in the profile editor or picked
    /// from the library; without one it is plain, `width` by `height`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<ProfileRef>,
    /// Its width in mm, into the wall.
    pub width: f64,
    /// Its thickness in mm, out from the side of the frame. Free to the
    /// maker: it follows the project and the timber in stock.
    pub height: f64,
    #[serde(default = "default_timber")]
    pub material: String,
    #[serde(default)]
    pub finish: Finish,
    #[serde(default)]
    pub joint: CarrierJoint,
    /// Nail or staple spacing in mm.
    #[serde(default = "default_nail_spacing")]
    pub nail_spacing_mm: f64,
    /// Where it stands across the depth of the frame: the distance of its
    /// outer face from the outer face of the frame, in mm.
    #[serde(default)]
    pub offset_mm: f64,
}

fn default_timber() -> String { "vuren".into() }

impl Default for Carrier {
    fn default() -> Self {
        Self {
            kind: CarrierKind::Spouwlat,
            profile: None,
            width: 100.0,
            height: MIN_THICKNESS_STONE_MM,
            material: default_timber(),
            finish: Finish::Gegrond,
            joint: CarrierJoint::VlakVerlijmd,
            nail_spacing_mm: default_nail_spacing(),
            offset_mm: 0.0,
        }
    }
}

fn sized(value: f64, most: f64) -> bool {
    value.is_finite() && value > 0.0 && value <= most
}

impl Carrier {
    /// A carrier that can be made or pointed at: numbers within reason, and a
    /// timber where it is sawn.
    pub fn check(&self) -> Result<(), String> {
        let name = self.kind.label_nl();
        if !sized(self.width, 1000.0) || !sized(self.height, 400.0) {
            return Err(format!("{name}: geef een breedte en dikte groter dan nul"));
        }
        if !sized(self.nail_spacing_mm, 2000.0) {
            return Err(format!("{name}: geef een nagelafstand groter dan nul"));
        }
        if !(self.offset_mm.is_finite() && (-1000.0..=1000.0).contains(&self.offset_mm)) {
            return Err(format!("{name}: de plaats is geen bruikbaar getal"));
        }
        if self.kind.is_made() && self.material.trim().is_empty() {
            return Err(format!("{name}: geef het materiaal op"));
        }
        Ok(())
    }
}

/// What a loose batten on the side of a frame is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LatKind {
    #[default]
    Spouwlat,
    Stellat,
    Aftimmerlat,
    Overig,
}

impl LatKind {
    pub fn label_nl(self) -> &'static str {
        match self {
            Self::Spouwlat => "Spouwlat",
            Self::Stellat => "Stellat",
            Self::Aftimmerlat => "Aftimmerlat",
            Self::Overig => "Lat",
        }
    }
}

/// A timber part on one side of a frame that is not its carrier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EdgeLat {
    #[serde(default)]
    pub kind: LatKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<ProfileRef>,
    /// Its width in mm, into the wall.
    pub width: f64,
    /// Its thickness in mm, out from the side of the frame.
    pub height: f64,
    pub material: String,
    #[serde(default = "default_true")]
    pub glued: bool,
    #[serde(default = "default_nail_spacing")]
    pub nail_spacing_mm: f64,
    #[serde(default)]
    pub offset_mm: f64,
}

impl Default for EdgeLat {
    fn default() -> Self {
        Self {
            kind: LatKind::Overig,
            profile: None,
            width: 45.0,
            height: 18.0,
            material: default_timber(),
            glued: true,
            nail_spacing_mm: default_nail_spacing(),
            offset_mm: 0.0,
        }
    }
}

impl EdgeLat {
    pub fn check(&self) -> Result<(), String> {
        let name = self.kind.label_nl();
        if !sized(self.width, 600.0) || !sized(self.height, 300.0) {
            return Err(format!("{name}: geef een breedte en dikte groter dan nul"));
        }
        if !sized(self.nail_spacing_mm, 2000.0) {
            return Err(format!("{name}: geef een nagelafstand groter dan nul"));
        }
        if !(self.offset_mm.is_finite() && (-1000.0..=1000.0).contains(&self.offset_mm)) {
            return Err(format!("{name}: de plaats van de lat is geen bruikbaar getal"));
        }
        if self.material.trim().is_empty() {
            return Err(format!("{name}: geef het hout van de lat op"));
        }
        Ok(())
    }

    /// The carrier this batten is, for a project that kept battens in a list.
    fn into_carrier(self) -> Carrier {
        Carrier {
            kind: if self.kind == LatKind::Spouwlat { CarrierKind::Spouwlat } else { CarrierKind::Strook },
            profile: self.profile,
            width: self.width,
            height: self.height,
            material: self.material,
            finish: Finish::default(),
            joint: if self.glued { CarrierJoint::VlakVerlijmd } else { CarrierJoint::VlakGeschroefd },
            nail_spacing_mm: self.nail_spacing_mm,
            offset_mm: self.offset_mm,
        }
    }
}

/// What the water-shedding layer is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WaterMaterial {
    #[default]
    Dpc,
    Epdm,
    Pvc,
    Lood,
    Loodvervanger,
    Geen,
}

/// How a membrane is held to the carrier or the frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fixing {
    /// Stapled on the carrier.
    #[default]
    Geniet,
    Gelijmd,
    Zelfklevend,
    /// A keder in a groove of the frame.
    Keder,
    /// Clamped between carrier and frame.
    Geklemd,
    Los,
}

/// The water-shedding line of one side.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WaterLine {
    #[serde(default)]
    pub material: WaterMaterial,
    /// The width of the strip in mm (the roll it is cut from).
    #[serde(default = "default_water_width")]
    pub width_mm: f64,
    #[serde(default)]
    pub fixing: Fixing,
}

fn default_water_width() -> f64 { 150.0 }

impl Default for WaterLine {
    fn default() -> Self {
        Self { material: WaterMaterial::Dpc, width_mm: default_water_width(), fixing: Fixing::Geniet }
    }
}

/// Seal type between kozijn and wall
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SealType {
    /// Compriband / cellenband — expanding foam tape
    Compriband,
    /// Kit — sealant on a backing rod
    Kit,
    /// PUR-schuim
    Pur,
    /// Luchtdichtingstape or -folie
    Tape,
    #[default]
    Geen,
}

/// The seal in each of the three planes of the joint: rain outside, filling
/// in the middle, air inside.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Seals {
    #[serde(default)]
    pub buiten: SealType,
    #[serde(default)]
    pub midden: SealType,
    #[serde(default)]
    pub binnen: SealType,
}

impl Default for Seals {
    fn default() -> Self {
        Self { buiten: SealType::Compriband, midden: SealType::Geen, binnen: SealType::Geen }
    }
}

/// Folie (membrane) type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FolieType {
    /// Dampremmend — vapour-retarding (warm side / interior)
    Dampremmend,
    /// Dampopen — vapour-permeable (cold side / exterior)
    Dampopen,
    /// Vochtvariabel — its resistance follows the humidity; used on both sides
    Vochtvariabel,
    #[default]
    Geen,
}

/// A part that belongs to one side of the frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PartKind {
    Waterslag,
    Raamdorpelsteen,
    Dorpelafdekker,
    Kopschot,
    Slabbe,
    Lood,
    #[default]
    Overig,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EdgePart {
    #[serde(default)]
    pub kind: PartKind,
    /// Its width in mm, where it has one (lead comes 100, 150, 225 or 300 wide).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width_mm: Option<f64>,
    /// The weight of lead, in ponds (15 or 18).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ponds: Option<u8>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

impl EdgePart {
    pub fn check(&self) -> Result<(), String> {
        if self.width_mm.is_some_and(|w| !sized(w, 2000.0)) {
            return Err("Onderdeel: geef een breedte groter dan nul".into());
        }
        if self.note.chars().count() > 200 {
            return Err("Onderdeel: de omschrijving is te lang".into());
        }
        Ok(())
    }
}

/// An edge as it is read: as it is written now, as it was when a side had a
/// list of `latten`, or as it was when a side had one `spouwlat`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EdgeConfigRead {
    #[serde(default)]
    randsponning_type: RandsponningType,
    #[serde(default = "default_randsponning_depth")]
    randsponning_depth: f64,
    #[serde(default = "default_randsponning_width")]
    randsponning_width: f64,
    #[serde(default)]
    custom_rebate: bool,
    #[serde(default)]
    dts_article: Option<String>,
    #[serde(default)]
    sill_fastener: Option<String>,
    #[serde(default)]
    slide_left: bool,
    #[serde(default)]
    extra_locks: bool,
    #[serde(default)]
    hs_study: Option<crate::hs_study::Input>,
    #[serde(default)]
    timber_detail: Option<TimberDetail>,
    #[serde(default)]
    carrier: Option<Carrier>,
    #[serde(default)]
    overig: Vec<EdgeLat>,
    #[serde(default)]
    latten: Vec<EdgeLat>,
    #[serde(default)]
    spouwlat: Option<SpouwlatConfig>,
    #[serde(default)]
    water: Option<WaterLine>,
    #[serde(default)]
    seals: Option<Seals>,
    #[serde(default)]
    seal_type: Option<SealType>,
    #[serde(default)]
    folie_binnen: FolieType,
    #[serde(default)]
    folie_buiten: FolieType,
    #[serde(default)]
    parts: Vec<EdgePart>,
    #[serde(default = "default_stelruimte")]
    stelruimte_mm: f64,
    #[serde(default)]
    anchor_spacing_mm: Option<f64>,
    #[serde(default)]
    dagafwerking: Option<String>,
    #[serde(default)]
    inbouwdiepte_mm: Option<f64>,
}

impl From<EdgeConfigRead> for EdgeConfig {
    fn from(read: EdgeConfigRead) -> Self {
        let mut carrier = read.carrier;
        let mut overig = read.overig;
        // The battens of an older project: the first spouwlat (or else the
        // first batten) is the carrier, the others stay as loose timber.
        if carrier.is_none() && !read.latten.is_empty() {
            let mut latten = read.latten;
            let at = latten.iter().position(|lat| lat.kind == LatKind::Spouwlat).unwrap_or(0);
            carrier = Some(latten.remove(at).into_carrier());
            overig.extend(latten);
        } else if carrier.is_none() {
            carrier = read.spouwlat.map(|old| Carrier {
                width: old.width,
                height: old.height,
                material: old.material,
                joint: if old.glued { CarrierJoint::VlakVerlijmd } else { CarrierJoint::VlakGeschroefd },
                nail_spacing_mm: old.nail_spacing_mm,
                ..Carrier::default()
            });
        }
        // One seal used to stand for the whole joint: it is the outer one.
        let seals = read.seals.unwrap_or(Seals {
            buiten: read.seal_type.unwrap_or(SealType::Compriband),
            ..Seals::default()
        });
        Self {
            randsponning_type: read.randsponning_type,
            randsponning_depth: read.randsponning_depth,
            randsponning_width: read.randsponning_width,
            custom_rebate: read.custom_rebate,
            dts_article: read.dts_article,
            sill_fastener: read.sill_fastener,
            slide_left: read.slide_left,
            extra_locks: read.extra_locks,
            hs_study: read.hs_study,
            timber_detail: read.timber_detail,
            carrier,
            overig,
            water: read.water.unwrap_or_default(),
            seals,
            folie_binnen: read.folie_binnen,
            folie_buiten: read.folie_buiten,
            parts: read.parts,
            stelruimte_mm: read.stelruimte_mm,
            // what the maker set stays; what was never set follows the rule
            anchor_spacing_mm: read.anchor_spacing_mm.unwrap_or_else(default_anchor_spacing),
            dagafwerking: read.dagafwerking,
            inbouwdiepte_mm: read.inbouwdiepte_mm,
        }
    }
}

/// The single batten a side had at first. Only read.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SpouwlatConfig {
    width: f64,
    height: f64,
    material: String,
    #[serde(default = "default_true")]
    glued: bool,
    #[serde(default = "default_nail_spacing")]
    nail_spacing_mm: f64,
}

/// Edge position on the frame
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgePosition {
    Left,
    Right,
    Top,
    Bottom,
}

// ── The frame as a whole: its wall, and who delivers what ───────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildKind {
    #[default]
    Nieuwbouw,
    Renovatie,
}

/// What the inner leaf is made of; the least thickness of the carrier follows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InnerLeaf {
    #[default]
    Steen,
    Beton,
    Hout,
    Bestaand,
}

/// The wall around the frame in three zones, without modelling it. A size
/// that was not given is not guessed.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WallContext {
    #[serde(default)]
    pub build: BuildKind,
    #[serde(default)]
    pub inner_leaf: InnerLeaf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outer_leaf_mm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub negge_mm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cavity_mm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub insulation_mm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inner_leaf_mm: Option<f64>,
}

/// Who delivers a kind of part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Delivery {
    /// Fitted in the factory.
    Fabriek,
    /// Delivered loose with the frame.
    Los,
    /// By others: drawn, not counted.
    Derden,
    /// Does not occur.
    Nvt,
}

impl Delivery {
    /// The maker's own delivery: it is counted in the lists.
    pub fn is_counted(self) -> bool {
        matches!(self, Self::Fabriek | Self::Los)
    }
}

fn fabriek() -> Delivery { Delivery::Fabriek }
fn derden() -> Delivery { Delivery::Derden }

/// Who delivers what, per kind of part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Supply {
    /// Spouwlat, rekje or stelkozijn.
    #[serde(default = "fabriek")]
    pub drager: Delivery,
    /// DPC and slabben.
    #[serde(default = "fabriek")]
    pub folie: Delivery,
    /// Band, kit and foam.
    #[serde(default = "derden")]
    pub afdichting: Delivery,
    #[serde(default = "derden")]
    pub ankers: Delivery,
    /// Waterslag and dorpelafdekker.
    #[serde(default = "derden")]
    pub waterslag: Delivery,
    #[serde(default = "derden")]
    pub lood: Delivery,
}

impl Default for Supply {
    fn default() -> Self {
        Self {
            drager: Delivery::Fabriek,
            folie: Delivery::Fabriek,
            afdichting: Delivery::Derden,
            ankers: Delivery::Derden,
            waterslag: Delivery::Derden,
            lood: Delivery::Derden,
        }
    }
}

/// Where the stile of a hinged window stands in the rebate of the frame, as
/// the section draws it. The figures are those of the maker's drawing (C-101,
/// C-103); each can be set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RaamDetail {
    /// Draw the stile of the window beside the jamb.
    #[serde(default = "default_true")]
    pub show: bool,
    /// The room between the sash and the floor of the rebate, at the outside
    /// end of the sash edge and at the inside end (the edge has a draft).
    #[serde(default = "default_clearance_out")]
    pub clearance_out_mm: f64,
    #[serde(default = "default_clearance_in")]
    pub clearance_in_mm: f64,
    /// A sash in a rebate from the outside stands this far behind the outside
    /// face of the frame.
    #[serde(default = "default_behind_outside")]
    pub behind_outside_mm: f64,
    /// A door leaf in a rebate from the outside stands this far behind it.
    #[serde(default = "default_door_behind_outside")]
    pub door_behind_outside_mm: f64,
    /// The room between a door leaf and its threshold, at the outside end of
    /// the edge and at the inside end (the threshold falls outward).
    #[serde(default = "default_door_sill_out")]
    pub door_sill_clearance_out_mm: f64,
    #[serde(default = "default_door_sill_in")]
    pub door_sill_clearance_in_mm: f64,
    /// A door leaf in a rebate from the inside has its inside face this far
    /// behind the inside face of the frame.
    #[serde(default = "default_door_inside_recess")]
    pub door_inside_recess_mm: f64,
    /// The room between the flat bottom of an inward opening door and the
    /// highest point of its threshold.
    #[serde(default = "default_door_bi_clearance")]
    pub door_bi_clearance_mm: f64,
    /// A sash in a rebate from the inside stands this far inside the inside
    /// face of the frame.
    #[serde(default = "default_inside_recess")]
    pub inside_recess_mm: f64,
}

fn default_clearance_out() -> f64 { 3.1 }
fn default_clearance_in() -> f64 { 4.9 }
fn default_behind_outside() -> f64 { 22.0 }
fn default_door_behind_outside() -> f64 { 24.0 }
fn default_door_sill_out() -> f64 { 10.2 }
fn default_door_sill_in() -> f64 { 6.1 }
fn default_door_inside_recess() -> f64 { 7.0 }
fn default_door_bi_clearance() -> f64 { 4.0 }
fn default_inside_recess() -> f64 { 1.3 }

impl Default for RaamDetail {
    fn default() -> Self {
        Self {
            show: true,
            clearance_out_mm: default_clearance_out(),
            clearance_in_mm: default_clearance_in(),
            behind_outside_mm: default_behind_outside(),
            door_behind_outside_mm: default_door_behind_outside(),
            door_sill_clearance_out_mm: default_door_sill_out(),
            door_sill_clearance_in_mm: default_door_sill_in(),
            door_inside_recess_mm: default_door_inside_recess(),
            door_bi_clearance_mm: default_door_bi_clearance(),
            inside_recess_mm: default_inside_recess(),
        }
    }
}

/// What a door stands on, where the frame has no timber sill of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Threshold {
    /// The sill of the frame, from the library.
    #[default]
    Geen,
    /// Premax BU: the plastic threshold of an outward opening door (C-310).
    PremaxBu,
    /// Premax BI: the plastic threshold of an inward opening door (C-313).
    PremaxBi,
    /// Holonite, with the bottom of an inward opening door, as C-324 draws it.
    Holonite,
    /// DTS, with the bottom of an outward opening door, as C-336 draws it.
    Dts,
}

/// How the sill of a timber frame is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DorpelMake {
    /// All timber: a rebate on the inside, with the stop in front of it.
    #[default]
    Hout,
    /// Stepped and flat inside, with aluminium profiles (see `timber_sill`).
    Aluminium,
}

impl DorpelMake {
    fn is_timber(&self) -> bool {
        *self == Self::Hout
    }
}

/// The connection of a frame as a whole.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Aansluiting {
    /// How the timber sill is made. A frame that does not say so has the one
    /// with a timber rebate: its glass was measured for that.
    #[serde(default, skip_serializing_if = "DorpelMake::is_timber")]
    pub dorpel: DorpelMake,
    /// The threshold under a door; the sill of the frame where there is none.
    #[serde(default)]
    pub threshold: Threshold,
    /// The manchet round the foot of the stijl of a door on a Premax BU.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub manchet: bool,
    #[serde(default)]
    pub wall: WallContext,
    #[serde(default)]
    pub raam: RaamDetail,
    #[serde(default)]
    pub supply: Supply,
    /// The air-tightness asked of the connection, as the order words it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub air_class: String,
}

impl Aansluiting {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    pub fn check(&self) -> Result<(), String> {
        let wall = &self.wall;
        if wall.negge_mm.is_some_and(|v| !(-2000.0..=2000.0).contains(&v)){return Err("Negge buiten bereik".into())}
        for size in [wall.outer_leaf_mm, wall.cavity_mm, wall.insulation_mm, wall.inner_leaf_mm] {
            if size.is_some_and(|v| !(v.is_finite() && (0.0..=2000.0).contains(&v))) {
                return Err("Wand: een maat is geen bruikbaar getal".into());
            }
        }
        if self.air_class.chars().count() > 120 {
            return Err("Luchtdichtheid: de omschrijving is te lang".into());
        }
        let raam = &self.raam;
        for size in [raam.clearance_out_mm, raam.clearance_in_mm, raam.behind_outside_mm, raam.door_behind_outside_mm, raam.door_sill_clearance_out_mm, raam.door_sill_clearance_in_mm, raam.door_inside_recess_mm, raam.door_bi_clearance_mm, raam.inside_recess_mm] {
            if !(size.is_finite() && (0.0..=100.0).contains(&size)) {
                return Err("Raam: een speling of maat is geen bruikbaar getal".into());
            }
        }
        Ok(())
    }
}

/// Something about the connection the maker should look at. It refuses
/// nothing.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    /// 0 left, 1 right, 2 top, 3 bottom.
    pub side: usize,
    /// The rule, for the translation of the message.
    pub code: &'static str,
    /// The value found and the limit of the rule.
    pub found: f64,
    pub limit: f64,
    /// The message in Dutch, for lists and print.
    pub text: String,
}

const SIDE_NL: [&str; 4] = ["Links", "Rechts", "Boven", "Onder"];

impl crate::kozijn::Frame {
    pub fn set_edge_config(&mut self, index: usize, json: &str) -> Result<(), String> {
        if index >= 4 {
            return Err("Ongeldige kozijnzijde".into());
        }
        let edge: EdgeConfig = serde_json::from_str(json).map_err(|e| format!("Ongeldig edge JSON: {e}"))?;
        if edge.dts_article.as_deref().is_some_and(|id| index!=3 || crate::dts::profile(id).is_none()){
            return Err("Ongeldige onderdorpel of onjuiste kozijnzijde".into());
        }
        if edge.sill_fastener.as_deref().is_some_and(|s|index!=3 || !matches!(s,"MaxFix"|"Lamellenplug"|"Plug 140")){
            return Err("Onbekende dorpelbevestiging".into());
        }
        if let Some(detail) = &edge.timber_detail {
            if detail.measured_gaps.values().any(|v| !(0.0..=50.0).contains(v))
                || !(0.0..=5.0).contains(&detail.gap) || !(5.0..=40.0).contains(&detail.stops)
                || !(0.0..=25.0).contains(&detail.slope) || !(5.0..=150.0).contains(&detail.base)
                || detail.above_water.is_some_and(|v| !(-200.0..=2000.0).contains(&v))
            {
                return Err("Controleer de detailmaten van het bewegende deel en de dorpel".into());
            }
        }
        if edge.custom_rebate && edge.randsponning_type != RandsponningType::Vlak {
            let (points, _) = self.member_outline(index);
            let depth = points.iter().map(|p| p[1]).fold(0.0, f64::max);
            if !(edge.randsponning_depth > 0.0 && edge.randsponning_width > 0.0
                && edge.randsponning_width < depth)
                || points.iter().any(|p| p[0] > 0.0 && p[0] <= edge.randsponning_depth)
            {
                return Err("Randsponning past niet in de doorsnede".into());
            }
        }
        if let Some(carrier) = &edge.carrier {
            carrier.check()?;
        }
        if edge.overig.len() > MAX_LATTEN {
            return Err(format!("Ten hoogste {MAX_LATTEN} losse latten per kozijnzijde"));
        }
        for lat in &edge.overig {
            lat.check()?;
        }
        if edge.parts.len() > MAX_PARTS {
            return Err(format!("Ten hoogste {MAX_PARTS} onderdelen per kozijnzijde"));
        }
        for part in &edge.parts {
            part.check()?;
        }
        let numbers = [edge.water.width_mm, edge.stelruimte_mm, edge.anchor_spacing_mm];
        if numbers.iter().any(|v| !(v.is_finite() && (0.0..=5000.0).contains(v))) {
            return Err("Een maat van de aansluiting is geen bruikbaar getal".into());
        }
        while self.edges.len() < 4 {
            self.edges.push(EdgeConfig::bare());
        }
        self.edges[index] = edge;
        Ok(())
    }

    pub fn set_aansluiting(&mut self, json: &str) -> Result<(), String> {
        let given: serde_json::Value = serde_json::from_str(json).map_err(|e| format!("Ongeldige aansluiting: {e}"))?;
        // the make of the sill sets the size of the glass: it only changes when it is named
        let named = given.get("dorpel").is_some();
        let mut aansluiting: Aansluiting = serde_json::from_value(given).map_err(|e| format!("Ongeldige aansluiting: {e}"))?;
        if !named {
            aansluiting.dorpel = self.aansluiting.dorpel;
        }
        aansluiting.check()?;
        self.aansluiting = aansluiting;
        Ok(())
    }

    /// The value the NBvT ILS Houten Kozijnen asks for in `CPset_31.Onderdeel`
    /// for a line of the list: the carriers say whether they are fitted to the
    /// frame or delivered loose; everything else is a connection provision.
    pub fn aansluiting_onderdeel(&self, item: &AansluitingItem) -> &'static str {
        let factory = item.delivery == Delivery::Fabriek.label_nl();
        let kind = ["Links", "Rechts", "Boven", "Onder"].iter().position(|s| *s == item.side)
            .and_then(|side| self.edges.get(side)).and_then(|edge| edge.carrier.as_ref()).map(|c| c.kind);
        match (item.category.as_str(), kind) {
            ("Drager", Some(CarrierKind::Stelkozijn)) => "Stelkozijn los",
            ("Drager", Some(CarrierKind::Rekje)) => if factory { "Kozijnrek aan kozijn" } else { "Kozijnrek los" },
            ("Drager", _) => if factory { "Spouwlatten aan kozijn" } else { "Spouwlatten los" },
            _ => "Randaansluitingsvoorzieningen",
        }
    }

    /// Where the connection departs from KVT katern 11 and BRL 0801, and where
    /// a batten has become a rekje. Parts that others deliver are theirs to
    /// judge and are left alone.
    pub fn aansluiting_findings(&self) -> Vec<Finding> {
        let Aansluiting { wall, supply, .. } = &self.aansluiting;
        let mut found = Vec::new();
        for (side, edge) in self.edges.iter().enumerate().take(4) {
            let mut say = |code: &'static str, value: f64, limit: f64, text: String| {
                found.push(Finding { side, code, found: value, limit, text: format!("{}: {text}", SIDE_NL[side]) });
            };
            if let Some(carrier) = edge.carrier.as_ref().filter(|c| supply.drager.is_counted() && c.kind.is_made()) {
                let name = carrier.kind.label_nl();
                if carrier.kind == CarrierKind::Spouwlat && carrier.width > REKJE_FROM_MM {
                    say("rekje", carrier.width, REKJE_FROM_MM,
                        format!("een lat van {} mm breed is een rekje (breder dan {REKJE_FROM_MM} mm)", carrier.width));
                }
                if matches!(carrier.kind, CarrierKind::Spouwlat | CarrierKind::Rekje) {
                    match wall.inner_leaf {
                        InnerLeaf::Steen | InnerLeaf::Beton if carrier.height < MIN_THICKNESS_STONE_MM => say(
                            "thinStone", carrier.height, MIN_THICKNESS_STONE_MM,
                            format!("{name} van {} mm dik; BRL 0801 vraagt tegen steen of beton ten minste {MIN_THICKNESS_STONE_MM} mm", carrier.height),
                        ),
                        InnerLeaf::Hout if carrier.height < MIN_THICKNESS_WOOD_MM => say(
                            "thinWood", carrier.height, MIN_THICKNESS_WOOD_MM,
                            format!("{name} van {} mm dik; BRL 0801 vraagt tegen hout ten minste {MIN_THICKNESS_WOOD_MM} mm", carrier.height),
                        ),
                        InnerLeaf::Hout if carrier.width < MIN_WIDTH_WOOD_MM => say(
                            "narrowWood", carrier.width, MIN_WIDTH_WOOD_MM,
                            format!("{name} van {} mm breed; BRL 0801 vraagt ten minste {MIN_WIDTH_WOOD_MM} mm", carrier.width),
                        ),
                        _ => {}
                    }
                }
                if carrier.joint != CarrierJoint::Los && carrier.nail_spacing_mm > MAX_NAIL_SPACING_MM {
                    say("nails", carrier.nail_spacing_mm, MAX_NAIL_SPACING_MM,
                        format!("nagels om de {} mm; KVT 11.6.3 vraagt ten hoogste {MAX_NAIL_SPACING_MM} mm", carrier.nail_spacing_mm));
                }
            }
            if supply.ankers.is_counted() && edge.anchor_spacing_mm > MAX_ANCHOR_SPACING_MM {
                say("anchors", edge.anchor_spacing_mm, MAX_ANCHOR_SPACING_MM,
                    format!("ankers om de {} mm; BRL 0801 vraagt ten hoogste {MAX_ANCHOR_SPACING_MM} mm", edge.anchor_spacing_mm));
            }
            if supply.folie.is_counted() && edge.water.material != WaterMaterial::Geen && edge.water.width_mm < MIN_WATER_MM[side] {
                say("water", edge.water.width_mm, MIN_WATER_MM[side],
                    format!("waterkering van {} mm breed; KVT 11.7.2 vraagt hier ten minste {} mm", edge.water.width_mm, MIN_WATER_MM[side]));
            }
            if supply.afdichting.is_counted() && edge.carrier.is_some() && edge.seals.binnen == SealType::Geen {
                say("noInnerSeal", 0.0, 0.0, "geen luchtdichting aan de binnenzijde opgegeven".into());
            }
        }
        found
    }
}

// ── The connection in the lists ─────────────────────────────────────────

/// KVT 11.7.2: the water layer passes the frame by this much at head and sill.
pub const WATER_PAST_MM: f64 = 100.0;
/// KVT 11.7.2: the water layer of a jamb laps this far onto that of the sill.
pub const WATER_LAP_MM: f64 = 50.0;
/// BRL 0801 asks 100 to 200 mm of a slabbe past the frame on each side.
pub const SLABBE_PAST_MM: f64 = 150.0;
/// A membrane or tape takes this much extra at each corner.
pub const CORNER_EXTRA_MM: f64 = 50.0;
/// Compriband is cut 1 cm per metre long.
pub const COMPRIBAND_EXTRA: f64 = 0.01;
/// KVT 11.6.3: the first nail stands about this far from the end.
pub const FIRST_NAIL_MM: f64 = 100.0;
/// BRL 0801: the first anchor stands 80-120 mm from the end of a dorpel and
/// 150-200 mm from that of a stijl; the middle of each is taken.
pub const FIRST_ANCHOR_MM: [f64; 4] = [175.0, 175.0, 100.0, 100.0];

/// One line of what the connection asks of the maker: a carrier to saw, a
/// length of membrane, a number of anchors. Only what the maker delivers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AansluitingItem {
    pub piece_id: String,
    /// Links, Rechts, Boven, Onder.
    pub side: String,
    /// Drager, Los hout, Nagels, Waterkering, Folie, Afdichting,
    /// Ankers, Lood, Waterslag, Slabbe.
    pub category: String,
    pub description: String,
    pub material: String,
    /// Width into the wall or of the strip, thickness where it has one.
    pub width_mm: f64,
    pub thickness_mm: f64,
    /// The length of one piece; 0 for what is counted by the piece.
    pub length_mm: f64,
    pub quantity: u32,
    /// Af fabriek or Los meegeleverd.
    pub delivery: String,
}

impl AansluitingItem {
    /// Counted by the metre (a length that is cut) or by the piece.
    pub fn is_length(&self) -> bool {
        self.length_mm > 0.0
    }

    pub fn metres(&self) -> f64 {
        self.length_mm * f64::from(self.quantity) / 1000.0
    }
}

impl Delivery {
    pub fn label_nl(self) -> &'static str {
        match self {
            Self::Fabriek => "Af fabriek",
            Self::Los => "Los meegeleverd",
            Self::Derden => "Door derden",
            Self::Nvt => "N.v.t.",
        }
    }
}

impl SealType {
    pub fn label_nl(self) -> &'static str {
        match self {
            Self::Compriband => "Compriband",
            Self::Kit => "Kit",
            Self::Pur => "PUR-schuim",
            Self::Tape => "Tape",
            Self::Geen => "Geen",
        }
    }
}

impl WaterMaterial {
    pub fn label_nl(self) -> &'static str {
        match self {
            Self::Dpc => "DPC-folie",
            Self::Epdm => "EPDM",
            Self::Pvc => "PVC",
            Self::Lood => "Lood",
            Self::Loodvervanger => "Loodvervanger",
            Self::Geen => "Geen",
        }
    }
}

impl FolieType {
    pub fn label_nl(self) -> &'static str {
        match self {
            Self::Dampremmend => "dampremmend",
            Self::Dampopen => "dampopen",
            Self::Vochtvariabel => "vochtvariabel",
            Self::Geen => "geen",
        }
    }
}

/// How many fasteners a length takes: the first and the last stand first
/// from the ends, the others at most spacing apart.
pub fn fasteners_along(length_mm: f64, first_mm: f64, spacing_mm: f64) -> u32 {
    if !(length_mm > 0.0 && spacing_mm > 0.0) {
        return 0;
    }
    let between = (length_mm - 2.0 * first_mm).max(0.0);
    (between / spacing_mm).ceil() as u32 + 1
}

impl crate::kozijn::Frame {
    /// What the connection asks of the maker, side by side. The head and sill
    /// carriers run through and the jamb carriers stand between them, so a
    /// head or sill carrier is as long as the frame is wide plus the
    /// thickness of the carriers beside it. What others deliver is left out.
    pub fn aansluiting_items(&self, mark: &str) -> Vec<AansluitingItem> {
        let supply = &self.aansluiting.supply;
        let made = |side: usize| self.edges.get(side).and_then(|e| e.carrier.as_ref()).filter(|c| c.kind.is_made());
        // round an arch, a circle or a free contour each side is as long as
        // the outline is there
        let shaped = crate::edge_runs::runs(self, 0.0);
        let beside = made(0).map_or(0.0, |c| c.height) + made(1).map_or(0.0, |c| c.height);
        let mut items: Vec<AansluitingItem> = Vec::new();
        for (side, edge) in self.edges.iter().enumerate().take(4) {
            let along = match &shaped {
                Some(runs) => runs[side].length(),
                None if side < 2 => self.outer_height,
                None => self.outer_width,
            };
            let bend = shaped.as_ref().and_then(|runs| runs[side].radius()).map_or_else(String::new, |r| format!(", gebogen, straal {} mm", r.round()));
            if !(along.is_finite() && along > 0.0) {
                continue;
            }
            let mut add = |category: &str, description: String, material: &str, size: [f64; 3], quantity: u32, who: Delivery| {
                if quantity == 0 || !who.is_counted() {
                    return;
                }
                items.push(AansluitingItem {
                    piece_id: String::new(),
                    side: SIDE_NL[side].to_string(),
                    category: category.to_string(),
                    description,
                    material: material.trim().to_string(),
                    width_mm: size[0],
                    thickness_mm: size[1],
                    length_mm: size[2].round(),
                    quantity,
                    delivery: who.label_nl().to_string(),
                });
            };

            if let Some(carrier) = made(side) {
                // a carrier round a shaped frame is measured along its outer face
                let length = match crate::edge_runs::runs(self, carrier.height) {
                    Some(runs) => runs[side].length(),
                    None if side < 2 => along,
                    None => along + beside,
                };
                let name = carrier.profile.as_ref().map_or_else(|| carrier.kind.label_nl().to_string(), |p| p.name.clone());
                add("Drager", format!("{name}{bend}"), &carrier.material, [carrier.width, carrier.height, length], 1, supply.drager);
                if carrier.joint != CarrierJoint::Los {
                    let nails = fasteners_along(length, FIRST_NAIL_MM, carrier.nail_spacing_mm);
                    let fastener = if carrier.joint == CarrierJoint::VlakGeschroefd { "Schroef" } else { "Nagel" };
                    add("Nagels", format!("{fastener} {} mm", (2.0 * carrier.height).round()), "", [0.0; 3], nails, supply.drager);
                }
            }
            for lat in &edge.overig {
                let name = lat.profile.as_ref().map_or_else(|| lat.kind.label_nl().to_string(), |p| p.name.clone());
                add("Los hout", format!("{name}{bend}"), &lat.material, [lat.width, lat.height, along], 1, supply.drager);
            }

            let water = &edge.water;
            if water.material != WaterMaterial::Geen {
                // jambs lap onto the sill; head and sill pass the frame on both sides
                let length = if side < 2 { along + WATER_LAP_MM } else { along + 2.0 * WATER_PAST_MM };
                let who = if water.material == WaterMaterial::Lood { supply.lood } else { supply.folie };
                add("Waterkering", format!("{} {} mm", water.material.label_nl(), water.width_mm.round()), water.material.label_nl(),
                    [water.width_mm, 0.0, length], 1, who);
            }
            for (place, folie) in [("binnen", edge.folie_binnen), ("buiten", edge.folie_buiten)] {
                if folie != FolieType::Geen {
                    add("Folie", format!("Folie {place}, {}", folie.label_nl()), folie.label_nl(),
                        [0.0, 0.0, along + 2.0 * CORNER_EXTRA_MM], 1, supply.folie);
                }
            }
            for (plane, seal) in [("buiten", edge.seals.buiten), ("midden", edge.seals.midden), ("binnen", edge.seals.binnen)] {
                if seal != SealType::Geen {
                    let length = if seal == SealType::Compriband { along * (1.0 + COMPRIBAND_EXTRA) } else { along };
                    add("Afdichting", format!("{} {plane}", seal.label_nl()), seal.label_nl(), [0.0, 0.0, length], 1, supply.afdichting);
                }
            }
            if edge.anchor_spacing_mm > 0.0 {
                let anchors = fasteners_along(along, FIRST_ANCHOR_MM[side], edge.anchor_spacing_mm);
                add("Ankers", format!("Kozijnanker, h.o.h. {} mm", edge.anchor_spacing_mm.round()), "", [0.0; 3], anchors, supply.ankers);
            }
            for part in &edge.parts {
                let width = part.width_mm.unwrap_or(0.0);
                match part.kind {
                    PartKind::Lood => {
                        let ponds = part.ponds.map_or_else(String::new, |p| format!("{p} ponds, "));
                        let length = if side < 2 { along } else { along + 2.0 * WATER_PAST_MM };
                        add("Lood", format!("Lood {ponds}{} mm breed", width.round()), "Lood", [width, 0.0, length], 1, supply.lood);
                    }
                    PartKind::Slabbe => add("Slabbe", "Slabbe".into(), "", [width, 0.0, along + 2.0 * SLABBE_PAST_MM], 1, supply.folie),
                    PartKind::Waterslag => add("Waterslag", "Waterslag".into(), "", [width, 0.0, along], 1, supply.waterslag),
                    PartKind::Dorpelafdekker => add("Waterslag", "Dorpelafdekker".into(), "", [width, 0.0, along], 1, supply.waterslag),
                    PartKind::Kopschot => add("Waterslag", "Kopschot".into(), "", [0.0; 3], 2, supply.waterslag),
                    // a sill brick is the builder's; what has no kind has no rule
                    PartKind::Raamdorpelsteen | PartKind::Overig => {}
                }
            }
        }
        for (number, item) in items.iter_mut().enumerate() {
            item.piece_id = format!("{mark}-A{}", number + 1);
        }
        items
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kozijn::Kozijn;

    fn frame() -> Kozijn {
        Kozijn::new("Raam", "K01", 1000.0, 1500.0)
    }

    fn put(k: &mut Kozijn, side: usize, edge: &EdgeConfig) {
        k.frame.set_edge_config(side, &serde_json::to_string(edge).unwrap()).unwrap();
    }

    #[test]
    fn timber_details_round_trip_and_refuse_invalid_dimensions() {
        let mut k = frame();
        let json = r#"{"timberDetail":{"gap":0.8,"stops":16,"slope":10,"channel":"large","sill":"composite","base":25,"aboveWater":5,"ventilation":"holes","protectedHead":false}}"#;
        k.frame.set_edge_config(3, json).unwrap();
        let saved = serde_json::to_string(&k).unwrap();
        let restored: Kozijn = serde_json::from_str(&saved).unwrap();
        let detail = restored.frame.edges[3].timber_detail.as_ref().unwrap();
        assert_eq!(detail.sill, DetailSill::Composite);
        assert_eq!(detail.ventilation, Ventilation::Holes);
        assert_eq!(detail.above_water, Some(5.0));
        assert!(k.frame.set_edge_config(3, &json.replace("0.8", "99")).is_err());
        assert_eq!(k.frame.edges[3].timber_detail.as_ref(), Some(detail));
    }

    #[test]
    fn a_side_has_one_carrier_two_lines_and_its_parts_and_survives_reload() {
        let mut k = frame();
        assert!(k.frame.edges.is_empty());
        let json = r#"{"randsponningType":"kalksponning",
            "carrier":{"kind":"rekje","width":141,"height":44,"joint":"nok_in_groef","profile":{"id":"custom-rekje","name":"Rekje 44x141"}},
            "overig":[{"kind":"aftimmerlat","width":56,"height":12,"material":"meranti"}],
            "water":{"material":"dpc","widthMm":150,"fixing":"geniet"},
            "seals":{"buiten":"compriband","midden":"pur","binnen":"kit"},
            "folieBinnen":"vochtvariabel",
            "parts":[{"kind":"lood","widthMm":100,"ponds":18}]}"#;
        k.frame.set_edge_config(3, json).unwrap();
        let back: Kozijn = serde_json::from_str(&serde_json::to_string(&k).unwrap()).unwrap();
        let edge = &back.frame.edges[3];
        assert_eq!(edge, &k.frame.edges[3]);
        let carrier = edge.carrier.as_ref().unwrap();
        assert_eq!((carrier.kind, carrier.joint, carrier.finish), (CarrierKind::Rekje, CarrierJoint::NokInGroef, Finish::Gegrond));
        assert_eq!(carrier.material, "vuren", "the timber of a carrier is vuren unless said");
        assert_eq!(edge.overig[0].kind, LatKind::Aftimmerlat);
        assert_eq!((edge.seals.midden, edge.seals.binnen), (SealType::Pur, SealType::Kit));
        assert_eq!(edge.parts[0].ponds, Some(18));
        // what was not said follows the maker's practice
        assert_eq!((edge.anchor_spacing_mm, edge.stelruimte_mm), (700.0, 5.0));
        assert_eq!(edge.outward_mm(), 44.0);
        // the sides nothing was said about carry nothing
        assert!([0, 1, 2].iter().all(|i| back.frame.edges[*i].carrier.is_none()));
    }

    /// A project that kept a list of battens: the spouwlat is the carrier, the
    /// rest stays loose timber.
    #[test]
    fn a_list_of_battens_opens_as_a_carrier_and_loose_timber() {
        let old = r#"{"randsponningType":"haaks","sealType":"kit","anchorSpacingMm":500,"latten":[
            {"kind":"stellat","width":45,"height":18,"material":"vuren","offsetMm":70},
            {"kind":"spouwlat","width":121,"height":33,"material":"vuren","glued":false,"profile":{"id":"p","name":"Spouwlat 33x121"}}]}"#;
        let edge: EdgeConfig = serde_json::from_str(old).unwrap();
        let carrier = edge.carrier.as_ref().unwrap();
        assert_eq!((carrier.kind, carrier.width, carrier.height), (CarrierKind::Spouwlat, 121.0, 33.0));
        assert_eq!(carrier.joint, CarrierJoint::VlakGeschroefd);
        assert_eq!(carrier.profile.as_ref().unwrap().id, "p");
        assert_eq!(edge.overig.len(), 1);
        assert_eq!((edge.overig[0].kind, edge.overig[0].offset_mm), (LatKind::Stellat, 70.0));
        // square is flat; the one seal was the outer one; a spacing that was set stays
        assert_eq!(edge.randsponning_type, RandsponningType::Vlak);
        assert_eq!((edge.seals.buiten, edge.seals.binnen), (SealType::Kit, SealType::Geen));
        assert_eq!(edge.anchor_spacing_mm, 500.0);
        // only battens that are no spouwlat: the first carries, as a strip
        let strips: EdgeConfig = serde_json::from_str(
            r#"{"latten":[{"kind":"stellat","width":45,"height":18,"material":"vuren"},{"kind":"overig","width":30,"height":10,"material":"vuren"}]}"#,
        ).unwrap();
        assert_eq!(strips.carrier.as_ref().unwrap().kind, CarrierKind::Strook);
        assert_eq!(strips.overig.len(), 1);
        let written = serde_json::to_value(&edge).unwrap();
        assert!(written.get("latten").is_none() && written.get("sealType").is_none());
    }

    /// The first form: one `spouwlat` per side.
    #[test]
    fn the_single_batten_of_the_first_projects_is_the_carrier() {
        let old = r#"{"randsponningType":"kalksponning","spouwlat":{"width":140,"height":27,"material":"vuren","glued":false,"nailSpacingMm":200},"folieBinnen":"geen"}"#;
        let edge: EdgeConfig = serde_json::from_str(old).unwrap();
        let carrier = edge.carrier.unwrap();
        assert_eq!((carrier.width, carrier.height, carrier.nail_spacing_mm), (140.0, 27.0, 200.0));
        assert_eq!(edge.randsponning_type, RandsponningType::Kalksponning);
        assert_eq!(edge.anchor_spacing_mm, 700.0);
        let none: EdgeConfig = serde_json::from_str(r#"{"randsponningType":"haaks","spouwlat":null}"#).unwrap();
        assert!(none.carrier.is_none() && none.overig.is_empty());
        // a carrier that is written wins over what an older form left behind
        let both: EdgeConfig = serde_json::from_str(
            r#"{"carrier":{"kind":"stelkozijn","width":83,"height":39},"spouwlat":{"width":140,"height":27,"material":"vuren"}}"#,
        ).unwrap();
        assert_eq!(both.carrier.unwrap().kind, CarrierKind::Stelkozijn);
    }

    #[test]
    fn what_cannot_be_made_is_refused_and_the_side_stays() {
        let mut k = frame();
        put(&mut k, 0, &EdgeConfig::default());
        let with = |change: &dyn Fn(&mut EdgeConfig)| {
            let mut edge = EdgeConfig::default();
            change(&mut edge);
            serde_json::to_string(&edge).unwrap()
        };
        for bad in [
            with(&|e| e.carrier.as_mut().unwrap().width = 0.0),
            with(&|e| e.carrier.as_mut().unwrap().material = " ".into()),
            with(&|e| e.carrier.as_mut().unwrap().nail_spacing_mm = 0.0),
            with(&|e| e.overig = vec![EdgeLat::default(); MAX_LATTEN + 1]),
            with(&|e| e.overig = vec![EdgeLat { height: -1.0, ..EdgeLat::default() }]),
            with(&|e| e.parts = vec![EdgePart { kind: PartKind::Lood, width_mm: Some(0.0), ponds: None, note: String::new() }]),
            with(&|e| e.water.width_mm = -5.0),
        ] {
            assert!(k.frame.set_edge_config(0, &bad).is_err(), "{bad}");
            assert_eq!(k.frame.edges[0], EdgeConfig::default());
        }
        // an existing batten in the wall needs no timber of ours
        let existing = with(&|e| {
            let c = e.carrier.as_mut().unwrap();
            c.kind = CarrierKind::BestaandeLat;
            c.material = String::new();
        });
        assert!(k.frame.set_edge_config(0, &existing).is_ok());
        assert!(k.frame.set_edge_config(4, &with(&|_| {})).is_err());
    }

    #[test]
    fn the_wall_and_who_delivers_are_kept_with_the_frame() {
        let mut k = frame();
        let fresh = serde_json::to_value(&k).unwrap();
        assert!(fresh["frame"].get("aansluiting").is_some());
        assert_eq!(k.frame.aansluiting.supply.drager, Delivery::Fabriek);
        assert_eq!(k.frame.aansluiting.supply.lood, Delivery::Derden);
        k.frame.set_aansluiting(r#"{"wall":{"build":"renovatie","innerLeaf":"hout","cavityMm":140},"supply":{"lood":"los"},"airClass":"klasse 2"}"#).unwrap();
        let back: Kozijn = serde_json::from_str(&serde_json::to_string(&k).unwrap()).unwrap();
        let a = &back.frame.aansluiting;
        assert_eq!((a.wall.build, a.wall.inner_leaf, a.wall.cavity_mm), (BuildKind::Renovatie, InnerLeaf::Hout, Some(140.0)));
        assert_eq!((a.supply.lood, a.supply.folie, a.supply.waterslag), (Delivery::Los, Delivery::Fabriek, Delivery::Derden));
        assert_eq!(a.air_class, "klasse 2");
        assert!(k.frame.set_aansluiting(r#"{"wall":{"cavityMm":-1}}"#).is_err());
        assert_eq!(k.frame.aansluiting, back.frame.aansluiting);
        // a frame from before has the usual wall and delivery
        let mut old = serde_json::to_value(&k).unwrap();
        old["frame"].as_object_mut().unwrap().remove("aansluiting");
        let opened: Kozijn = serde_json::from_value(old).unwrap();
        assert!(opened.frame.aansluiting.is_default());
    }

    #[test]
    fn the_rules_are_findings_that_refuse_nothing() {
        let mut k = frame();
        let codes = |k: &Kozijn| k.frame.aansluiting_findings().iter().map(|f| (f.side, f.code)).collect::<Vec<_>>();
        // the usual side departs from nothing
        put(&mut k, 0, &EdgeConfig::default());
        assert!(codes(&k).is_empty());
        // 27 mm against stone is accepted, and said
        let mut thin = EdgeConfig::default();
        thin.carrier.as_mut().unwrap().height = 27.0;
        put(&mut k, 0, &thin);
        let found = k.frame.aansluiting_findings();
        assert_eq!(codes(&k), [(0, "thinStone")]);
        assert_eq!((found[0].found, found[0].limit), (27.0, 38.0));
        assert!(found[0].text.starts_with("Links: Spouwlat van 27 mm dik"), "{}", found[0].text);
        // against a timber inner leaf the same batten is fine
        k.frame.set_aansluiting(r#"{"wall":{"innerLeaf":"hout"}}"#).unwrap();
        assert!(codes(&k).is_empty());
        // a batten wider than 100 mm is a rekje; called a rekje it is no finding
        let mut wide = EdgeConfig::default();
        wide.carrier.as_mut().unwrap().width = 141.0;
        put(&mut k, 1, &wide);
        assert_eq!(codes(&k), [(1, "rekje")]);
        wide.carrier.as_mut().unwrap().kind = CarrierKind::Rekje;
        put(&mut k, 1, &wide);
        assert!(codes(&k).is_empty());
        // the water layer has a least width per side: 80 beside, 150 above, 100 below
        let mut narrow = EdgeConfig::default();
        narrow.water.width_mm = 100.0;
        for side in 0..4 {
            put(&mut k, side, &narrow);
        }
        assert_eq!(codes(&k), [(2, "water")]);
        // what others deliver is theirs: anchors and seals only count once they are ours
        let mut far = EdgeConfig::default();
        far.anchor_spacing_mm = 900.0;
        for side in 0..4 {
            put(&mut k, side, &far);
        }
        assert!(codes(&k).is_empty());
        k.frame.set_aansluiting(r#"{"supply":{"ankers":"los","afdichting":"fabriek","drager":"derden"}}"#).unwrap();
        let all = codes(&k);
        assert_eq!(all.iter().filter(|(_, code)| *code == "anchors").count(), 4);
        assert_eq!(all.iter().filter(|(_, code)| *code == "noInnerSeal").count(), 4);
    }

    /// What the maker delivers comes in a list: the carriers with their
    /// lengths, the membranes by the metre, the fasteners by the piece.
    #[test]
    fn the_connection_comes_in_a_list_of_what_the_maker_delivers() {
        let mut k = frame(); // 1000 wide, 1500 high
        assert!(k.frame.aansluiting_items("K01").is_empty(), "a frame nothing was said about asks nothing");
        for side in 0..4 {
            put(&mut k, side, &EdgeConfig::default()); // spouwlat 100 x 38, DPC 150, compriband outside, both membranes
        }
        let items = k.frame.aansluiting_items("K01");
        let of = |side: &str, category: &str| items.iter().filter(|i| i.side == side && i.category == category).collect::<Vec<_>>();
        // head and sill run through: 1000 + 2 x 38; the jambs stand between them
        assert_eq!(of("Boven", "Drager")[0].length_mm, 1076.0);
        assert_eq!(of("Onder", "Drager")[0].length_mm, 1076.0);
        assert_eq!(of("Links", "Drager")[0].length_mm, 1500.0);
        let lat = of("Links", "Drager")[0];
        assert_eq!((lat.width_mm, lat.thickness_mm, lat.material.as_str(), lat.delivery.as_str()), (100.0, 38.0, "vuren", "Af fabriek"));
        // nails twice the thickness long, the first 100 from the end, then every 300
        let nails = of("Links", "Nagels")[0];
        assert_eq!((nails.description.as_str(), nails.quantity), ("Nagel 76 mm", 6));
        assert_eq!(of("Boven", "Nagels")[0].quantity, 4);
        // the water layer: jambs lap 50 onto the sill, head and sill pass the frame by 100
        assert_eq!(of("Links", "Waterkering")[0].length_mm, 1550.0);
        assert_eq!(of("Boven", "Waterkering")[0].length_mm, 1200.0);
        assert_eq!(of("Onder", "Waterkering")[0].description, "DPC-folie 150 mm");
        // membranes take 50 extra at each corner
        assert_eq!(of("Boven", "Folie").len(), 2);
        assert_eq!(of("Boven", "Folie")[0].length_mm, 1100.0);
        // band, anchors, lead and waterslag are by others unless said
        assert!(items.iter().all(|i| !["Afdichting", "Ankers", "Lood", "Waterslag"].contains(&i.category.as_str())));
        assert_eq!(items[0].piece_id, "K01-A1");
        assert_eq!(items.last().unwrap().piece_id, format!("K01-A{}", items.len()));

        // once they are the maker's they are counted
        k.frame.set_aansluiting(r#"{"supply":{"afdichting":"los","ankers":"los","lood":"los","waterslag":"fabriek"}}"#).unwrap();
        let mut head = EdgeConfig::default();
        head.parts = vec![EdgePart { kind: PartKind::Lood, width_mm: Some(150.0), ponds: Some(18), note: String::new() }];
        put(&mut k, 2, &head);
        let mut sill = EdgeConfig::default();
        sill.parts = vec![
            EdgePart { kind: PartKind::Waterslag, width_mm: None, ponds: None, note: String::new() },
            EdgePart { kind: PartKind::Kopschot, width_mm: None, ponds: None, note: String::new() },
            EdgePart { kind: PartKind::Raamdorpelsteen, width_mm: None, ponds: None, note: String::new() },
        ];
        put(&mut k, 3, &sill);
        let items = k.frame.aansluiting_items("K01");
        let of = |side: &str, category: &str| items.iter().filter(|i| i.side == side && i.category == category).collect::<Vec<_>>();
        // compriband 1 cm per metre long; anchors every 700 from 175 (jamb) or 100 (dorpel)
        assert_eq!(of("Links", "Afdichting")[0].length_mm, 1515.0);
        assert_eq!(of("Links", "Afdichting")[0].delivery, "Los meegeleverd");
        assert_eq!(of("Links", "Ankers")[0].quantity, 3);
        assert_eq!(of("Boven", "Ankers")[0].quantity, 3);
        let lead = of("Boven", "Lood")[0];
        assert_eq!((lead.description.as_str(), lead.length_mm), ("Lood 18 ponds, 150 mm breed", 1200.0));
        let sill_parts = of("Onder", "Waterslag");
        assert_eq!(sill_parts.len(), 2, "the sill brick is the builder's");
        assert_eq!((sill_parts[0].length_mm, sill_parts[1].quantity), (1000.0, 2));

        // what others deliver is not counted, and a carrier already in the wall is not sawn
        k.frame.set_aansluiting(r#"{"supply":{"drager":"derden","folie":"nvt"}}"#).unwrap();
        assert!(k.frame.aansluiting_items("K01").is_empty());
        k.frame.set_aansluiting("{}").unwrap();
        let mut existing = EdgeConfig::default();
        existing.carrier.as_mut().unwrap().kind = CarrierKind::BestaandeLat;
        put(&mut k, 0, &existing);
        let items = k.frame.aansluiting_items("K01");
        assert!(items.iter().all(|i| !(i.side == "Links" && (i.category == "Drager" || i.category == "Nagels"))));
        // the head no longer runs over a left carrier of ours
        assert_eq!(items.iter().find(|i| i.side == "Boven" && i.category == "Drager").unwrap().length_mm, 1038.0);
    }

    /// The list reaches the production data, the bill of materials (membranes
    /// by the metre, carriers per size) and the CSV export; a frame without a
    /// connection has none of it.
    #[cfg(feature = "export")]
    #[test]
    fn the_connection_is_in_the_bill_of_materials_and_the_csv() {
        let mut k = frame();
        // the profiles on a stepped sill are in the same list
        k.frame.aansluiting.dorpel = DorpelMake::Hout;
        let plain = crate::production::compute_production_data(&k);
        assert!(plain.aansluiting_list.is_empty());
        assert!(plain.bom.iter().all(|b| !b.category.starts_with("Aansluiting")));
        for side in 0..4 {
            put(&mut k, side, &EdgeConfig::default());
        }
        let prod = crate::production::compute_production_data(&k);
        assert_eq!(prod.aansluiting_list.len(), k.frame.aansluiting_items("K01").len());
        let line = |category: &str| prod.bom.iter().filter(|b| b.category == category).collect::<Vec<_>>();
        let water = line("Aansluiting: Waterkering");
        assert_eq!(water.len(), 1);
        assert_eq!((water[0].description.as_str(), water[0].unit.as_str()), ("DPC-folie 150 mm", "m"));
        assert!((water[0].quantity - 5.5).abs() < 1e-9, "{}", water[0].quantity);
        let carriers = line("Aansluiting: Drager");
        assert_eq!(carriers[0].description, "Spouwlat 38 x 100 mm, vuren");
        assert!((carriers[0].quantity - 5.152).abs() < 1e-9);
        assert_eq!(line("Aansluiting: Nagels")[0].quantity, 20.0);

        let dir = std::env::temp_dir().join(format!("ofs_aansluiting_csv_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        crate::export::csv_production::generate_production_csv(&[prod], dir.to_str().unwrap()).unwrap();
        let text = std::fs::read_to_string(dir.join("aansluiting.csv")).unwrap();
        assert!(text.lines().next().unwrap().contains("Zijde") && text.contains("K01-A1") && text.contains("Af fabriek"), "{text}");
        crate::export::csv_production::generate_production_csv(&[plain], dir.to_str().unwrap()).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fasteners_stand_from_the_ends_and_no_further_apart_than_asked() {
        assert_eq!(fasteners_along(1500.0, 100.0, 300.0), 6);
        assert_eq!(fasteners_along(1100.0, 100.0, 300.0), 4);
        assert_eq!(fasteners_along(150.0, 100.0, 300.0), 1);
        assert_eq!(fasteners_along(0.0, 100.0, 300.0), 0);
        assert_eq!(fasteners_along(1000.0, 100.0, 0.0), 0);
    }
}
