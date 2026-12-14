use serde::{Deserialize, Serialize};

/// Edge configuration — how the kozijn connects to the wall at each side
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", from = "EdgeConfigRead")]
pub struct EdgeConfig {
    /// Randsponning type machined into the kozijn edge
    pub randsponning_type: RandsponningType,
    /// Randsponning depth in mm
    #[serde(default = "default_randsponning_depth")]
    pub randsponning_depth: f64,
    /// Randsponning width in mm
    #[serde(default = "default_randsponning_width")]
    pub randsponning_width: f64,
    /// The battens fixed to this side of the frame: a spouwlat, a stellat,
    /// more than one where the wall asks for it. They stand beside each other
    /// across the depth of the frame.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub latten: Vec<EdgeLat>,
    /// Seal type between kozijn and wall
    #[serde(default)]
    pub seal_type: SealType,
    /// Interior membrane type
    #[serde(default)]
    pub folie_binnen: FolieType,
    /// Exterior membrane type
    #[serde(default)]
    pub folie_buiten: FolieType,
    /// Anchor spacing in mm (KVT: max 500mm)
    #[serde(default = "default_anchor_spacing")]
    pub anchor_spacing_mm: f64,
    /// Reveal finishing (dagafwerking)
    #[serde(default)]
    pub dagafwerking: Option<String>,
    /// How deep the frame sits in the wall (inbouwdiepte)
    #[serde(default)]
    pub inbouwdiepte_mm: Option<f64>,
}

fn default_randsponning_depth() -> f64 { 5.0 }
fn default_randsponning_width() -> f64 { 46.0 }
fn default_anchor_spacing() -> f64 { 500.0 }

impl Default for EdgeConfig {
    fn default() -> Self {
        Self {
            randsponning_type: RandsponningType::Haaks,
            randsponning_depth: 5.0,
            randsponning_width: 46.0,
            latten: vec![EdgeLat::default()],
            seal_type: SealType::Compriband,
            folie_binnen: FolieType::Dampremmend,
            folie_buiten: FolieType::Dampopen,
            anchor_spacing_mm: 500.0,
            dagafwerking: None,
            inbouwdiepte_mm: None,
        }
    }
}

/// Randsponning type — groove machined into the edge of the kozijn
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RandsponningType {
    /// Haakse sponning — simple right-angle step. Most common for masonry.
    Haaks,
    /// Kalksponning — V-groove in center for mortar bond. HSB construction.
    Kalksponning,
    /// Renovatiesponning — rebate for installing into existing openings.
    Renovatie,
    /// Vlak — no groove. Requires careful positioning of wall strips.
    Vlak,
}

impl Default for RandsponningType {
    fn default() -> Self { Self::Haaks }
}

impl RandsponningType {
    pub fn label_nl(&self) -> &'static str {
        match self {
            Self::Haaks => "Haakse sponning",
            Self::Kalksponning => "Kalksponning",
            Self::Renovatie => "Renovatiesponning",
            Self::Vlak => "Vlak (geen sponning)",
        }
    }
}

/// An edge as it is read: as it is written now, or as it was written when a
/// side had one `spouwlat` and no list of battens.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EdgeConfigRead {
    randsponning_type: RandsponningType,
    #[serde(default = "default_randsponning_depth")]
    randsponning_depth: f64,
    #[serde(default = "default_randsponning_width")]
    randsponning_width: f64,
    #[serde(default)]
    latten: Vec<EdgeLat>,
    #[serde(default)]
    spouwlat: Option<SpouwlatConfig>,
    #[serde(default)]
    seal_type: SealType,
    #[serde(default)]
    folie_binnen: FolieType,
    #[serde(default)]
    folie_buiten: FolieType,
    #[serde(default = "default_anchor_spacing")]
    anchor_spacing_mm: f64,
    #[serde(default)]
    dagafwerking: Option<String>,
    #[serde(default)]
    inbouwdiepte_mm: Option<f64>,
}

impl From<EdgeConfigRead> for EdgeConfig {
    fn from(read: EdgeConfigRead) -> Self {
        let mut latten = read.latten;
        // the single batten of an older project is the first batten of the side
        if latten.is_empty() {
            if let Some(old) = read.spouwlat {
                latten.push(EdgeLat {
                    kind: LatKind::Spouwlat,
                    profile: None,
                    width: old.width,
                    height: old.height,
                    material: old.material,
                    glued: old.glued,
                    nail_spacing_mm: old.nail_spacing_mm,
                    offset_mm: 0.0,
                });
            }
        }
        Self {
            randsponning_type: read.randsponning_type,
            randsponning_depth: read.randsponning_depth,
            randsponning_width: read.randsponning_width,
            latten,
            seal_type: read.seal_type,
            folie_binnen: read.folie_binnen,
            folie_buiten: read.folie_buiten,
            anchor_spacing_mm: read.anchor_spacing_mm,
            dagafwerking: read.dagafwerking,
            inbouwdiepte_mm: read.inbouwdiepte_mm,
        }
    }
}

/// The most battens on one side of a frame.
pub const MAX_LATTEN: usize = 6;

/// What a batten on the side of a frame is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LatKind {
    /// Spouwlat: bridges the cavity of the wall.
    #[default]
    Spouwlat,
    /// Stellat: the frame is set and fixed against it.
    Stellat,
    /// Any other batten on the side of the frame.
    Overig,
}

impl LatKind {
    pub fn label_nl(self) -> &'static str {
        match self {
            Self::Spouwlat => "Spouwlat",
            Self::Stellat => "Stellat",
            Self::Overig => "Lat",
        }
    }
}

/// A batten fixed to one side of a frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EdgeLat {
    #[serde(default)]
    pub kind: LatKind,
    /// The section it has, when it was drawn in the profile editor or picked
    /// from the library; without one it is a plain batten of `width` by `height`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<crate::profile::ProfileRef>,
    /// Its width in mm, into the wall (a spouwlat is 100, 120, 140 or 160).
    pub width: f64,
    /// Its thickness in mm, out from the side of the frame (at least 27
    /// against wood, 38 against other).
    pub height: f64,
    pub material: String,
    /// Glued as well as nailed or stapled.
    #[serde(default = "default_true")]
    pub glued: bool,
    /// Nail or staple spacing in mm (at most 300 for nails, 200 for staples).
    #[serde(default = "default_nail_spacing")]
    pub nail_spacing_mm: f64,
    /// Where it stands across the depth of the frame: the distance of its
    /// outer face from the outer face of the frame, in mm.
    #[serde(default)]
    pub offset_mm: f64,
}

impl Default for EdgeLat {
    fn default() -> Self {
        Self {
            kind: LatKind::Spouwlat,
            profile: None,
            width: 100.0,
            height: 27.0,
            material: "vuren".into(),
            glued: true,
            nail_spacing_mm: 300.0,
            offset_mm: 0.0,
        }
    }
}

impl EdgeLat {
    /// A batten that can be made: a size and a nail spacing that are positive
    /// numbers within reason, a place and a timber.
    pub fn check(&self) -> Result<(), String> {
        let sized = |v: f64, most: f64| v.is_finite() && v > 0.0 && v <= most;
        if !sized(self.width, 600.0) || !sized(self.height, 300.0) {
            return Err(format!("{}: geef een breedte en dikte groter dan nul", self.kind.label_nl()));
        }
        if !sized(self.nail_spacing_mm, 2000.0) {
            return Err(format!("{}: geef een nagelafstand groter dan nul", self.kind.label_nl()));
        }
        if !(self.offset_mm.is_finite() && (-1000.0..=1000.0).contains(&self.offset_mm)) {
            return Err(format!("{}: de plaats van de lat is geen bruikbaar getal", self.kind.label_nl()));
        }
        if self.material.trim().is_empty() {
            return Err(format!("{}: geef het hout van de lat op", self.kind.label_nl()));
        }
        Ok(())
    }
}

impl EdgeConfig {
    /// How far the battens of this side stand out from the frame, in mm: they
    /// stand beside each other across its depth, so the thickest one counts.
    pub fn outward_mm(&self) -> f64 {
        self.latten.iter().map(|lat| lat.height).fold(0.0, f64::max)
    }
}

/// The single batten a side had before it could take several. Only read.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpouwlatConfig {
    /// Width in mm (100, 120, 140, 160 standard)
    pub width: f64,
    /// Height/thickness in mm (min 27 against wood, 38 against other)
    pub height: f64,
    /// Material
    pub material: String,
    /// Attachment: glued + nailed/stapled
    #[serde(default = "default_true")]
    pub glued: bool,
    /// Nail/staple spacing in mm (max 300 nails, 200 staples)
    #[serde(default = "default_nail_spacing")]
    pub nail_spacing_mm: f64,
}

fn default_true() -> bool { true }
fn default_nail_spacing() -> f64 { 300.0 }

impl Default for SpouwlatConfig {
    fn default() -> Self {
        Self {
            width: 100.0,
            height: 27.0,
            material: "vuren".into(),
            glued: true,
            nail_spacing_mm: 300.0,
        }
    }
}

/// Seal type between kozijn and wall
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SealType {
    /// Compriband / cellenband — expanding PU foam tape
    Compriband,
    /// Kit — sealant
    Kit,
    /// Geen afdichting
    Geen,
}

impl Default for SealType {
    fn default() -> Self { Self::Compriband }
}

/// Folie (membrane) type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FolieType {
    /// Dampremmend — vapour-retarding (warm side / interior)
    Dampremmend,
    /// Dampopen — vapour-permeable (cold side / exterior)
    Dampopen,
    /// Geen folie
    Geen,
}

impl Default for FolieType {
    fn default() -> Self { Self::Geen }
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

impl crate::kozijn::Frame {
    pub fn set_edge_config(&mut self, index: usize, json: &str) -> Result<(), String> {
        if index >= 4 {
            return Err("Ongeldige kozijnzijde".into());
        }
        let edge: EdgeConfig = serde_json::from_str(json).map_err(|e| format!("Ongeldig edge JSON: {e}"))?;
        if edge.latten.len() > MAX_LATTEN {
            return Err(format!("Ten hoogste {MAX_LATTEN} latten per kozijnzijde"));
        }
        for lat in &edge.latten {
            lat.check()?;
        }
        while self.edges.len() < 4 {
            self.edges.push(EdgeConfig { latten: Vec::new(), ..EdgeConfig::default() });
        }
        self.edges[index] = edge;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kozijn::Kozijn;

    fn lat(kind: LatKind, width: f64, height: f64) -> EdgeLat {
        EdgeLat { kind, width, height, ..EdgeLat::default() }
    }

    #[test]
    fn setting_one_batten_leaves_other_sides_empty_after_reload() {
        let mut k = Kozijn::new("Raam", "K01", 1000.0, 1500.0);
        assert!(k.frame.edges.is_empty());
        let edge = EdgeConfig::default();
        k.frame.set_edge_config(1, &serde_json::to_string(&edge).unwrap()).unwrap();
        let mut restored: Kozijn = serde_json::from_str(&serde_json::to_string(&k).unwrap()).unwrap();
        let edges = &restored.frame.edges;
        assert_eq!(edges[1].latten[0].width, 100.0);
        assert!([0, 2, 3].iter().all(|i| edges[*i].latten.is_empty()));
        let removed = EdgeConfig { latten: Vec::new(), ..edges[1].clone() };
        restored.frame.set_edge_config(1, &serde_json::to_string(&removed).unwrap()).unwrap();
        assert!(restored.frame.edges.iter().all(|edge| edge.latten.is_empty()));
        assert_eq!(restored.frame.edges[1].folie_binnen, edge.folie_binnen);
    }

    /// A side takes more than one batten: a spouwlat and a stellat, each with
    /// its own size, timber and, when it was drawn, its profile.
    #[test]
    fn a_side_takes_several_battens_each_with_its_own_profile() {
        let mut k = Kozijn::new("Raam", "K01", 1000.0, 1500.0);
        let json = r#"{"randsponningType":"haaks","folieBinnen":"dampremmend","folieBuiten":"dampopen","latten":[
            {"kind":"spouwlat","width":121,"height":33,"material":"vuren","profile":{"id":"custom-spouwlat-33x121","name":"Spouwlat 33x121 met nok"}},
            {"kind":"stellat","width":45,"height":18,"material":"vuren","offsetMm":70}]}"#;
        k.frame.set_edge_config(0, json).unwrap();
        let edge = &k.frame.edges[0];
        assert_eq!(edge.latten.len(), 2);
        assert_eq!((edge.latten[0].kind, edge.latten[1].kind), (LatKind::Spouwlat, LatKind::Stellat));
        assert_eq!(edge.latten[0].profile.as_ref().unwrap().id, "custom-spouwlat-33x121");
        assert!(edge.latten[1].profile.is_none());
        assert_eq!(edge.latten[1].offset_mm, 70.0);
        // what was not said is the default: glued, nailed every 300 mm
        assert!(edge.latten[0].glued && edge.latten[0].nail_spacing_mm == 300.0);
        // the battens stand beside each other across the frame: in elevation the thickest shows
        assert_eq!(edge.outward_mm(), 33.0);
        let value = serde_json::to_value(&k).unwrap();
        assert_eq!(value["frame"]["edges"][0]["latten"][1]["kind"], "stellat");
        assert!(value["frame"]["edges"][0].get("spouwlat").is_none(), "the old single batten is no longer written");
        let back: Kozijn = serde_json::from_value(value).unwrap();
        assert_eq!(back.frame.edges[0].latten, k.frame.edges[0].latten);
    }

    /// A project from before had one `spouwlat` per side: it opens as the
    /// first batten of that side.
    #[test]
    fn the_single_batten_of_an_older_project_becomes_the_first_batten() {
        let old = r#"{"randsponningType":"kalksponning","spouwlat":{"width":140,"height":27,"material":"vuren","glued":false,"nailSpacingMm":200},"folieBinnen":"geen"}"#;
        let edge: EdgeConfig = serde_json::from_str(old).unwrap();
        assert_eq!(edge.latten.len(), 1);
        let first = &edge.latten[0];
        assert_eq!((first.kind, first.width, first.height, first.glued, first.nail_spacing_mm), (LatKind::Spouwlat, 140.0, 27.0, false, 200.0));
        assert_eq!(edge.randsponning_type, RandsponningType::Kalksponning);
        // an older side without a batten has none, and both forms together keep the new one
        let none: EdgeConfig = serde_json::from_str(r#"{"randsponningType":"haaks","spouwlat":null}"#).unwrap();
        assert!(none.latten.is_empty());
        let both: EdgeConfig = serde_json::from_str(
            r#"{"randsponningType":"haaks","spouwlat":{"width":140,"height":27,"material":"vuren"},"latten":[{"kind":"stellat","width":45,"height":18,"material":"vuren"}]}"#,
        ).unwrap();
        assert_eq!(both.latten.len(), 1);
        assert_eq!(both.latten[0].kind, LatKind::Stellat);
    }

    /// A batten that cannot be made is refused, and the side stays as it was.
    #[test]
    fn a_batten_that_cannot_be_made_is_refused() {
        let mut k = Kozijn::new("Raam", "K01", 1000.0, 1500.0);
        k.frame.set_edge_config(0, &serde_json::to_string(&EdgeConfig::default()).unwrap()).unwrap();
        let with = |latten: Vec<EdgeLat>| serde_json::to_string(&EdgeConfig { latten, ..EdgeConfig::default() }).unwrap();
        for bad in [
            with(vec![lat(LatKind::Spouwlat, 0.0, 27.0)]),
            with(vec![lat(LatKind::Spouwlat, 100.0, f64::NAN)]),
            with(vec![EdgeLat { material: " ".into(), ..EdgeLat::default() }]),
            with(vec![EdgeLat { nail_spacing_mm: 0.0, ..EdgeLat::default() }]),
            with(vec![EdgeLat::default(); MAX_LATTEN + 1]),
        ] {
            // a size that is no number is already refused when it is read
            assert!(k.frame.set_edge_config(0, &bad).is_err(), "{bad}");
            assert_eq!(k.frame.edges[0].latten.len(), 1);
        }
        assert!(k.frame.set_edge_config(0, &with(vec![EdgeLat::default(); MAX_LATTEN])).is_ok());
        assert!(k.frame.set_edge_config(4, &with(Vec::new())).is_err());
    }
}