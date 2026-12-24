//! The section of a connection, generated from the model: the member of the
//! frame, its carrier and other timber, the water layer, the foils, the seal
//! in each plane, and the wall as far as it is known. The same drawing the
//! editor shows; the workshop drawing prints it.
//!
//! Local coordinates are those of a profile: x from the wall side of the
//! member (0) to the daylight side, y from the outside face (0) to the inside
//! face (the depth). A side is turned the way it is built: a left jamb has its
//! wall on the left, a right jamb on the right, a head the wall above it and a
//! sill below it. In the plan sections outside is up, in the vertical ones it
//! is left. The sheet has y pointing down.

use crate::edge::{CarrierKind, Delivery, FolieType, Fixing, LatKind, RandsponningType, SealType, Threshold, WaterMaterial};
use crate::kozijn::Frame;
use serde::Serialize;

/// The language of the texts a document carries. Dutch is what the lists and
/// older exports have always been in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    Nl,
    En,
    De,
    Tr,
}

impl Lang {
    /// From the language code of the app (nl, en, de, tr). Nothing given is
    /// Dutch; a language that is not offered is English, as the app starts.
    pub fn from_code(code: Option<&str>) -> Self {
        match code.map(|c| c.trim().to_ascii_lowercase()) {
            None => Self::Nl,
            Some(c) if c.is_empty() || c.starts_with("nl") => Self::Nl,
            Some(c) if c.starts_with("de") => Self::De,
            Some(c) if c.starts_with("tr") => Self::Tr,
            Some(_) => Self::En,
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Nl => 0,
            Self::En => 1,
            Self::De => 2,
            Self::Tr => 3,
        }
    }
}

/// key: nl, en, de, tr
const TEXTS: &[(&str, [&str; 4])] = &[
    ("carrier.spouwlat", ["Spouwlat", "Cavity batten", "Hohlraumlatte", "Boşluk çıtası"]),
    ("carrier.rekje", ["Rekje", "Rack", "Gestell", "Izgara"]),
    ("carrier.stelkozijn", ["Stelkozijn", "Sub-frame", "Blindrahmen", "Kör kasa"]),
    ("carrier.bestaande_lat", ["Bestaande spouwlat", "Existing batten", "Bestehende Latte", "Mevcut çıta"]),
    ("carrier.bestaand_kozijn", ["Bestaand kozijn", "Existing frame", "Bestehender Rahmen", "Mevcut kasa"]),
    ("carrier.strook", ["Strook", "Strip", "Streifen", "Şerit"]),
    ("carrier.stalen_hoek", ["Stalen hoek", "Steel angle", "Stahlwinkel", "Çelik köşebent"]),
    ("lat.spouwlat", ["Spouwlat", "Cavity batten", "Hohlraumlatte", "Boşluk çıtası"]),
    ("lat.stellat", ["Stellat", "Setting batten", "Stelllatte", "Ayar çıtası"]),
    ("lat.aftimmerlat", ["Aftimmerlat", "Trim batten", "Abdeckleiste", "Kaplama çıtası"]),
    ("lat.overig", ["Lat", "Batten", "Latte", "Çıta"]),
    ("seal.compriband", ["Compriband", "Expanding tape", "Kompriband", "Genleşen bant"]),
    ("seal.kit", ["Kit", "Sealant", "Dichtstoff", "Mastik"]),
    ("seal.pur", ["PUR-schuim", "PU foam", "PU-Schaum", "PU köpük"]),
    ("seal.tape", ["Tape", "Tape", "Band", "Bant"]),
    ("water.dpc", ["DPC-folie", "DPC membrane", "DPC-Folie", "DPC membran"]),
    ("water.epdm", ["EPDM", "EPDM", "EPDM", "EPDM"]),
    ("water.pvc", ["PVC", "PVC", "PVC", "PVC"]),
    ("water.lood", ["Lood", "Lead", "Blei", "Kurşun"]),
    ("water.loodvervanger", ["Loodvervanger", "Lead substitute", "Bleiersatz", "Kurşun muadili"]),
    ("folie.dampremmend", ["dampremmend", "vapour-retarding", "dampfbremsend", "buhar kesici"]),
    ("folie.dampopen", ["dampopen", "vapour-permeable", "diffusionsoffen", "buhar geçirgen"]),
    ("folie.vochtvariabel", ["vochtvariabel", "humidity-variable", "feuchtevariabel", "nem değişkenli"]),
    ("fixing.geniet", ["geniet", "stapled", "getackert", "zımbalı"]),
    ("fixing.gelijmd", ["gelijmd", "glued", "geklebt", "yapıştırılmış"]),
    ("fixing.zelfklevend", ["zelfklevend", "self-adhesive", "selbstklebend", "kendinden yapışkanlı"]),
    ("fixing.keder", ["keder in groef", "keder in groove", "Keder in Nut", "kanalda keder"]),
    ("fixing.geklemd", ["geklemd", "clamped", "geklemmt", "sıkıştırılmış"]),
    ("fixing.los", ["los", "loose", "lose", "serbest"]),
    ("delivery.fabriek", ["Af fabriek", "Factory-fitted", "Ab Werk montiert", "Fabrikada takılı"]),
    ("delivery.los", ["Los meegeleverd", "Delivered loose", "Lose mitgeliefert", "Ayrı teslim"]),
    ("delivery.derden", ["Door derden", "By others", "Durch Dritte", "Başkaları tarafından"]),
    ("delivery.nvt", ["N.v.t.", "N/A", "Entfällt", "Yok"]),
    ("plane.buiten", ["buiten", "outside", "außen", "dış"]),
    ("plane.midden", ["midden", "middle", "Mitte", "orta"]),
    ("plane.binnen", ["binnen", "inside", "innen", "iç"]),
    ("leg.outer", ["Buitenblad", "Outer leaf", "Außenschale", "Dış duvar"]),
    ("leg.insulation", ["Isolatie", "Insulation", "Dämmung", "Yalıtım"]),
    ("leg.inner", ["Binnenblad", "Inner leaf", "Innenschale", "İç duvar"]),
    ("leg.frame", ["Kozijnhout", "Frame member", "Rahmenholz", "Kasa ahşabı"]),
    ("leg.folie", ["Folie", "Membrane", "Folie", "Membran"]),
    ("note.noWall", [
        "De wand is niet ingevuld; alleen het kozijn en de aansluiting zijn getekend.",
        "The wall is not filled in; only the frame and the connection are drawn.",
        "Die Wand ist nicht ausgefüllt; nur Rahmen und Anschluss sind gezeichnet.",
        "Duvar girilmedi; yalnızca kasa ve bağlantı çizildi.",
    ]),
    ("leg.sash", ["Raamhout", "Sash timber", "Flügelholz", "Kanat ahşabı"]),
    ("leg.upperSash", ["Bovenraam", "Upper sash", "Oberer Flügel", "Üst kanat"]),
    ("leg.lowerSash", ["Onderraam", "Lower sash", "Unterer Flügel", "Alt kanat"]),
    ("leg.meetingUpper", ["Wisseldorpel bovenraam", "Meeting rail of the upper sash", "Mittelriegel des oberen Flügels", "Üst kanadın orta kaydı"]),
    ("leg.meetingLower", ["Wisseldorpel onderraam", "Meeting rail of the lower sash", "Mittelriegel des unteren Flügels", "Alt kanadın orta kaydı"]),
    ("leg.meetingJoint", ["Schuine sluitnaad met tochtstrip", "Bevelled meeting joint with draught strip", "Schräge Schließfuge mit Dichtung", "Fitilli eğimli kapanma derzi"]),
    ("leg.frameFace", ["Buiten- en binnenkant van het kozijn", "Outside and inside face of the frame", "Außen- und Innenseite des Rahmens", "Kasanın dış ve iç yüzü"]),
    ("leg.partingBead", ["Scheidingslat", "Parting bead", "Trennleiste", "Ayırma çıtası"]),
    ("leg.innerStop", ["Binnenaanslaglat", "Inner stop bead", "Innere Anschlagleiste", "İç dayama çıtası"]),
    ("leg.door", ["Deurblad", "Door leaf", "Türblatt", "Kapı kanadı"]),
    ("leg.threshold", ["Dorpel", "Threshold", "Schwelle", "Eşik"]),
    ("leg.manchet", ["Manchet", "Collar sleeve", "Manschette", "Manşet"]),
    ("leg.glass", ["Glas", "Glass", "Glas", "Cam"]),
    ("leg.bead", ["Glaslat", "Glazing bead", "Glasleiste", "Cam çıtası"]),
    ("note.noRebate", [
        "Het kozijn heeft geen sponning waarin het raam kan staan; het raam is niet getekend.",
        "The frame has no rebate for the window to stand in; the window is not drawn.",
        "Der Rahmen hat keinen Falz für den Flügel; der Flügel ist nicht gezeichnet.",
        "Kasada kanadın duracağı lamba yok; kanat çizilmedi.",
    ]),
    ("note.beadOutside", [
        "Een glaslat aan de buitenzijde is niet getekend.",
        "A glazing bead on the outside is not drawn.",
        "Eine Glasleiste auf der Außenseite ist nicht gezeichnet.",
        "Dış taraftaki cam çıtası çizilmedi.",
    ]),
    ("note.negge", [
        "Zonder negge is het buitenblad vanaf de buitenkant van het kozijn getekend.",
        "Without a reveal the outer leaf is drawn from the outside face of the frame.",
        "Ohne Anschlag ist die Außenschale ab der Außenseite des Rahmens gezeichnet.",
        "Dış pervaz olmadan dış duvar kasanın dış yüzünden çizilir.",
    ]),
    ("side.0", ["Links", "Left", "Links", "Sol"]),
    ("side.1", ["Rechts", "Right", "Rechts", "Sağ"]),
    ("side.2", ["Boven", "Top", "Oben", "Üst"]),
    ("side.3", ["Onder", "Bottom", "Unten", "Alt"]),
    ("side.4", ["Wisseldorpel", "Meeting rails", "Mittelriegel", "Orta kayıt"]),
    ("pdf.title", ["Aansluiting op de wand", "Connection to the wall", "Anschluss an die Wand", "Duvara bağlantı"]),
    ("pdf.plan", ["horizontale doorsnede", "horizontal section", "Horizontalschnitt", "yatay kesit"]),
    ("pdf.vertical", ["verticale doorsnede", "vertical section", "Vertikalschnitt", "düşey kesit"]),
    ("pdf.outTop", ["buiten boven", "outside at the top", "außen oben", "dış üstte"]),
    ("pdf.outLeft", ["buiten links", "outside on the left", "außen links", "dış solda"]),
    ("pdf.footer", [
        "Schematisch, uit de gegevens van het kozijn. Gestippeld: wat er al zit of wat derden leveren. De nummers staan ook in de lijst Aansluiting.",
        "Schematic, from the data of the frame. Dashed: what is already there or what others deliver. The numbers are also in the Connection list.",
        "Schematisch, aus den Daten des Rahmens. Gestrichelt: was schon da ist oder was Dritte liefern. Die Nummern stehen auch in der Liste Anschluss.",
        "Kasanın verilerinden şematik. Kesikli: mevcut olan veya başkalarının teslim ettiği. Numaralar Bağlantı listesinde de yer alır.",
    ]),
];

/// A text in a language. A key that is not in the table is a mistake of the
/// program, not of the user: it is shown as the key.
pub fn text(lang: Lang, key: &str) -> &'static str {
    TEXTS.iter().find(|(k, _)| *k == key).map_or("?", |(_, values)| values[lang.index()])
}

fn carrier_key(kind: CarrierKind) -> &'static str {
    match kind {
        CarrierKind::Spouwlat => "carrier.spouwlat",
        CarrierKind::Rekje => "carrier.rekje",
        CarrierKind::Stelkozijn => "carrier.stelkozijn",
        CarrierKind::BestaandeLat => "carrier.bestaande_lat",
        CarrierKind::BestaandKozijn => "carrier.bestaand_kozijn",
        CarrierKind::Strook => "carrier.strook",
        CarrierKind::StalenHoek => "carrier.stalen_hoek",
    }
}

fn lat_key(kind: LatKind) -> &'static str {
    match kind {
        LatKind::Spouwlat => "lat.spouwlat",
        LatKind::Stellat => "lat.stellat",
        LatKind::Aftimmerlat => "lat.aftimmerlat",
        LatKind::Overig => "lat.overig",
    }
}

fn seal_key(seal: SealType) -> &'static str {
    match seal {
        SealType::Compriband => "seal.compriband",
        SealType::Kit => "seal.kit",
        SealType::Pur => "seal.pur",
        SealType::Tape | SealType::Geen => "seal.tape",
    }
}

fn water_key(material: WaterMaterial) -> &'static str {
    match material {
        WaterMaterial::Dpc | WaterMaterial::Geen => "water.dpc",
        WaterMaterial::Epdm => "water.epdm",
        WaterMaterial::Pvc => "water.pvc",
        WaterMaterial::Lood => "water.lood",
        WaterMaterial::Loodvervanger => "water.loodvervanger",
    }
}

fn folie_key(folie: FolieType) -> &'static str {
    match folie {
        FolieType::Dampremmend | FolieType::Geen => "folie.dampremmend",
        FolieType::Dampopen => "folie.dampopen",
        FolieType::Vochtvariabel => "folie.vochtvariabel",
    }
}

fn fixing_key(fixing: Fixing) -> &'static str {
    match fixing {
        Fixing::Geniet => "fixing.geniet",
        Fixing::Gelijmd => "fixing.gelijmd",
        Fixing::Zelfklevend => "fixing.zelfklevend",
        Fixing::Keder => "fixing.keder",
        Fixing::Geklemd => "fixing.geklemd",
        Fixing::Los => "fixing.los",
    }
}

fn delivery_key(delivery: Delivery) -> &'static str {
    match delivery {
        Delivery::Fabriek => "delivery.fabriek",
        Delivery::Los => "delivery.los",
        Delivery::Derden => "delivery.derden",
        Delivery::Nvt => "delivery.nvt",
    }
}

/// Outlines of the wood profiles of the library: id, name, section.
const WOOD_SECTIONS: &[(&str, &str, &[[f64; 2]])] = include!(concat!(env!("OUT_DIR"), "/wood_sections.rs"));

/// The part of a section a shape stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ShapeKind {
    /// What a door stands on, and the empty chamber in it.
    Threshold,
    Cavity,
    /// A line of the maker's drawing that is not a part of its own.
    Drawn,
    /// The stile of a hinged window, its glass and its glazing bead.
    Sash,
    Glass,
    Bead,
    OuterLeaf,
    Insulation,
    InnerLeaf,
    Frame,
    Carrier,
    /// A carrier that is already in the wall, or is not ours.
    Existing,
    Lat,
    Seal,
    Water,
    Folie,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionShape {
    pub kind: ShapeKind,
    /// The number of its legend line.
    pub n: Option<usize>,
    /// An open line; otherwise a closed outline.
    pub line: bool,
    /// Dash and gap in points, where the line is not solid.
    pub dash: Option<(i64, i64)>,
    pub points: Vec<[f64; 2]>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionLegend {
    pub n: usize,
    pub text: String,
    /// Who delivers it, where that is a question for this part.
    pub delivery: Option<&'static str>,
    /// The same as a code: fabriek, los, derden or nvt.
    pub delivery_code: Option<&'static str>,
}

/// The code of a delivery text in any of the languages.
fn delivery_code(label: &str) -> Option<&'static str> {
    ["fabriek", "los", "derden", "nvt"]
        .into_iter()
        .find(|code| TEXTS.iter().any(|(key, values)| key.strip_prefix("delivery.") == Some(*code) && values.contains(&label)))
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionSection {
    pub side: usize,
    pub shapes: Vec<SectionShape>,
    pub legend: Vec<SectionLegend>,
    /// What is missing for a complete drawing: `noWall`, `negge`.
    pub notes: Vec<&'static str>,
    /// x0, y0, x1, y1 on the sheet, with a margin.
    pub bounds: [f64; 4],
}

impl ConnectionSection {
    pub fn is_plan(&self) -> bool {
        self.side < 2
    }
}

/// Where a point of the local section stands on the sheet.
pub fn turn(side: usize, [x, y]: [f64; 2]) -> [f64; 2] {
    match side {
        0 => [x, y],
        1 => [-x, y],
        2 => [y, x],
        _ => [y, -x],
    }
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<[f64; 2]> {
    vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
}

fn mm(v: f64) -> f64 {
    let r = (v * 100.0).round() / 100.0;
    if r == 0.0 { 0.0 } else { r }
}

fn size(v: f64) -> String {
    if v.fract() == 0.0 { format!("{}", v as i64) } else { format!("{}", mm(v)) }
}

/// The wall sides of the library: a mortar groove takes 10 deep with 20 of
/// timber at each edge; a renovation rebate 13 deep behind a lip of 30 (the
/// "..40" and "..32" figures of the maker's catalogue).
const KALK_DEPTH: f64 = 10.0;
const KALK_EDGE: f64 = 20.0;
const RENOVATIE_DEPTH: f64 = 13.0;
const RENOVATIE_LIP: f64 = 30.0;

/// The member with the wall side that was chosen. Only a member whose wall
/// side is a flat face (the last point and the first stand on x = 0, at the
/// depth and at 0) takes it; a section that already has its own wall side
/// keeps it.
pub fn with_wall_side(points: Vec<[f64; 2]>, kind: RandsponningType) -> Vec<[f64; 2]> {
    wall_profile(points, kind, None)
}

fn wall_profile(points: Vec<[f64; 2]>, kind: RandsponningType, custom: Option<(f64, f64)>) -> Vec<[f64; 2]> {
    let depth = points.iter().map(|p| p[1]).fold(0.0, f64::max);
    let (d, w) = custom.unwrap_or_else(|| match kind {
        RandsponningType::Renovatie => (RENOVATIE_DEPTH, depth - RENOVATIE_LIP),
        _ => (KALK_DEPTH, depth - 2.0 * KALK_EDGE),
    });
    let lip = depth - w;
    let margin = lip / 2.0;
    if !(d > 0.0 && w > 0.0 && lip > 0.0) ||
        points.iter().any(|p| p[0] > 0.0 && p[0] <= d) {
        return points;
    }
    let n = points.len();
    let at = (0..n).find(|&i| {
        let (a, b) = (points[i], points[(i + 1) % n]);
        a[0] == 0.0 && a[1] == depth && b[0] == 0.0 && b[1] == 0.0
    });
    let cut: Vec<[f64; 2]> = match kind {
        RandsponningType::Kalksponning => vec![
            [0.0, depth - margin], [d, depth - margin], [d, margin], [0.0, margin],
        ],
        RandsponningType::Renovatie => vec![
            [d, depth], [d, lip], [0.0, lip],
        ],
        _ => return points,
    };
    let Some(at) = at else { return points };
    let mut out = points[..=at].to_vec();
    out.extend(cut);
    out.extend_from_slice(&points[at + 1..]);
    out
}

/// How far the wall side of a member lies from x = 0 over the stretch
/// `y0..y1`: the least that any part of the stretch is recessed. A carrier that
/// lies over a lip stays at the face; one that lies wholly in a rebate sits in
/// it. A stretch outside the member has none.
pub fn wall_seat(points: &[[f64; 2]], y0: f64, y1: f64) -> f64 {
    let depth = points.iter().map(|p| p[1]).fold(0.0, f64::max);
    let (from, to) = (y0.max(0.0), y1.min(depth));
    if !(to > from) {
        return 0.0;
    }
    let leftmost = |y: f64| -> f64 {
        let mut left = f64::INFINITY;
        for i in 0..points.len() {
            let [xa, ya] = points[i];
            let [xb, yb] = points[(i + 1) % points.len()];
            if ya == yb || y < ya.min(yb) || y >= ya.max(yb) {
                continue;
            }
            left = left.min(xa + (xb - xa) * (y - ya) / (yb - ya));
        }
        left
    };
    let mut seat = f64::INFINITY;
    let mut y = from;
    while y < to {
        seat = seat.min(leftmost(y + 0.01));
        y += 0.5;
    }
    if seat.is_finite() { mm(seat.max(0.0)) } else { 0.0 }
}

impl Frame {
    /// The member of one side: the outline of its profile, or a block of the
    /// frame's size where the profile is not one of the wood profiles.
    pub fn member_outline(&self, side: usize) -> (Vec<[f64; 2]>, Option<String>) {
        let reference = match side {
            0 => self.left_profile.as_ref(),
            1 => self.right_profile.as_ref(),
            2 => self.top_profile.as_ref(),
            _ => self.bottom_profile.as_ref().or(self.sill_profile.as_ref()),
        }
        .unwrap_or(&self.profile);
        if let Some(own) = self.member_profiles.get(&reference.id).filter(|p| p.cross_section.len() > 2) {
            return (own.cross_section.clone(), Some(own.name.clone()));
        }
        if let Some((_, name, points)) = WOOD_SECTIONS.iter().find(|(id, _, _)| *id == reference.id) {
            return (points.to_vec(), Some((*name).to_string()));
        }
        (rect(0.0, 0.0, self.frame_width, self.frame_depth), Some(reference.name.clone()).filter(|n| !n.is_empty()))
    }

    /// The section of one side, as shapes and a numbered legend.
    pub fn connection_section(&self, side: usize) -> ConnectionSection {
        self.connection_section_in(side, Lang::Nl)
    }

    /// The section of one side with its texts in `lang`, without a window.
    pub fn connection_section_in(&self, side: usize, lang: Lang) -> ConnectionSection {
        self.connection_section_with(side, lang, None)
    }

    /// The section of one side, with the stile of the window beside it where
    /// one is given.
    pub fn connection_section_with(&self, side: usize, lang: Lang, sash: Option<&SashCell>) -> ConnectionSection {
        let side = side.min(3);
        let supply = &self.aansluiting.supply;
        let wall = &self.aansluiting.wall;
        let edge = self.edges.get(side);
        // a door at the sill stands on its threshold where one is chosen, and the frame has no timber sill
        let threshold_on = side == 3 && self.aansluiting.threshold != Threshold::Geen && sash.is_some_and(|c| c.door);
        // Holonite and DTS come as the maker draws them: the product and the bottom of the leaf in one piece
        let assembly: Option<&'static crate::door_sills::Assembly> = match (threshold_on, self.aansluiting.threshold) {
            (true, Threshold::Holonite) => Some(&crate::door_sills::HOLONITE),
            (true, Threshold::Dts) => Some(&crate::door_sills::DTS),
            _ => None,
        };
        let threshold_bi = threshold_on && self.aansluiting.threshold == Threshold::PremaxBi;
        // a verticaal schuifraam at a jamb or the head: the member is made for two sashes
        let slide = sash
            .and_then(|c| c.stacked)
            .filter(|_| side < 3 && assembly.is_none() && !threshold_on && !self.material.is_profile_system())
            .and_then(|(thick, face)| Some((slide_member(self.frame_width, self.frame_depth, thick)?, thick, face)));
        let (outline, member_name) = if let Some(((points, _), ..)) = &slide {
            let outline = wall_profile(points.clone(), edge.map_or(RandsponningType::Vlak, |e| e.randsponning_type),
                edge.filter(|e| e.custom_rebate).map(|e| (e.randsponning_depth, e.randsponning_width)));
            (outline, Some(format!("{} × {}", size(self.frame_width), size(self.frame_depth))))
        } else if let Some(a) = assembly {
            // only the extent matters here: the wall and the seals are placed by it
            (vec![[0.0, 0.0], [a.height, 0.0], [a.height, 114.0], [0.0, 114.0]], Some(a.name.to_string()))
        } else if threshold_bi {
            (PREMAX_BI.to_vec(), Some("Premax BI".to_string()))
        } else if threshold_on {
            (PREMAX_BU.to_vec(), Some("Premax BU".to_string()))
        } else {
            let (outline, member_name) = self.member_outline(side);
            let outline = wall_profile(outline, edge.map_or(RandsponningType::Vlak, |e| e.randsponning_type),
                edge.filter(|e| e.custom_rebate).map(|e| (e.randsponning_depth, e.randsponning_width)));
            let (outline,member_name)=match edge.and_then(|e|e.dts_article.as_deref()).and_then(crate::dts::profile){
                Some((_,points)) if side==3 && edge.and_then(|e|e.dts_article.as_deref()).is_some_and(|id|self.frame_depth==crate::dts::profile_depth(id) && self.frame_width==crate::dts::jamb_width(id)) => (points,edge.and_then(|e|e.dts_article.clone())),
                _=>(outline,member_name)
            };
            (outline, member_name)
        };
        let member_outline = outline.clone();
        let width = outline.iter().map(|p| p[0]).fold(0.0, f64::max);
        let depth = outline.iter().map(|p| p[1]).fold(0.0, f64::max);

        let mut shapes: Vec<SectionShape> = Vec::new();
        let mut legend: Vec<SectionLegend> = Vec::new();
        let mut notes: Vec<&'static str> = Vec::new();
        let number = |text: String, delivery: Option<&'static str>, legend: &mut Vec<SectionLegend>| {
            let n = legend.len() + 1;
            legend.push(SectionLegend { n, text, delivery, delivery_code: delivery.and_then(delivery_code) });
            n
        };
        let who = |d: Delivery| Some(text(lang, delivery_key(d)));

        let carrier = edge.and_then(|e| e.carrier.as_ref());
        let made = carrier.is_some_and(|c| c.kind.is_made());
        let thickness = carrier.map_or(0.0, |c| c.height);
        let gap = edge.map_or(5.0, |e| e.stelruimte_mm.max(0.0));
        // the opening face of the wall: beyond the carrier and the setting room
        // where the member's wall side is over the stretch the carrier covers
        let seat = carrier.map_or(0.0, |c| wall_seat(&outline, c.offset_mm, c.offset_mm + c.width));
        let reveal = seat - (thickness + gap);

        // ── the wall, as far as it is known ──
        let outer = wall.outer_leaf_mm.unwrap_or(0.0);
        let cavity = wall.cavity_mm.unwrap_or(0.0);
        let insulation = wall.insulation_mm.unwrap_or(0.0);
        let inner = wall.inner_leaf_mm.unwrap_or(0.0);
        let negge = wall.negge_mm.unwrap_or(0.0);
        let reach = 70.0;
        if outer > 0.0 || cavity > 0.0 || inner > 0.0 {
            let inner_at = -negge + outer + cavity;
            if outer > 0.0 {
                let n = number(format!("{} {} mm", text(lang, "leg.outer"), size(outer)), None, &mut legend);
                shapes.push(SectionShape { kind: ShapeKind::OuterLeaf, n: Some(n), line: false, dash: None, points: rect(reveal - reach, -negge, reveal, -negge + outer) });
            }
            if insulation > 0.0 && cavity > 0.0 {
                let n = number(format!("{} {} mm", text(lang, "leg.insulation"), size(insulation)), None, &mut legend);
                shapes.push(SectionShape { kind: ShapeKind::Insulation, n: Some(n), line: false, dash: None, points: rect(reveal - reach, inner_at - insulation.min(cavity), reveal, inner_at) });
            }
            if inner > 0.0 {
                let n = number(format!("{} {} mm", text(lang, "leg.inner"), size(inner)), None, &mut legend);
                shapes.push(SectionShape { kind: ShapeKind::InnerLeaf, n: Some(n), line: false, dash: None, points: rect(reveal - reach, inner_at, reveal, inner_at + inner) });
            }
            if wall.negge_mm.is_none() && outer > 0.0 {
                notes.push("negge");
            }
        } else {
            notes.push("noWall");
        }

        // ── the member ──
        let detail = member_name.clone().unwrap_or_else(|| format!("{}×{}", size(width), size(depth)));
        if let Some(a) = assembly {
            let mut named = false;
            let mut leaf_named = false;
            for piece in a.pieces {
                let (kind, label) = if piece.leaf && !leaf_named {
                    leaf_named = true;
                    (ShapeKind::Sash, Some(format!("{} {}", text(lang, "leg.door"), size(DOOR_THICKNESS))))
                } else if piece.leaf {
                    (ShapeKind::Sash, None)
                } else if !named {
                    named = true;
                    (ShapeKind::Threshold, Some(format!("{} {}", text(lang, "leg.threshold"), a.name)))
                } else {
                    (ShapeKind::Threshold, None)
                };
                let delivery = if kind == ShapeKind::Threshold { who(supply.waterslag) } else { who(supply.drager) };
                let n = label.map(|l| number(l, delivery, &mut legend));
                shapes.push(SectionShape { kind, n, line: false, dash: None, points: piece.points.to_vec() });
            }
            for (index, line) in a.lines.iter().enumerate() {
                // a product that has no piece of its own to number is numbered on its first line
                let n = if !named && index == 0 {
                    named = true;
                    Some(number(format!("{} {}", text(lang, "leg.threshold"), a.name), who(supply.waterslag), &mut legend))
                } else {
                    None
                };
                shapes.push(SectionShape { kind: ShapeKind::Drawn, n, line: true, dash: None, points: line.to_vec() });
            }
        } else if threshold_on {
            let n = number(format!("{} {detail}", text(lang, "leg.threshold")), who(supply.waterslag), &mut legend);
            shapes.push(SectionShape { kind: ShapeKind::Threshold, n: Some(n), line: false, dash: None, points: outline });
            let cavity = if threshold_bi { PREMAX_BI_CAVITY } else { PREMAX_BU_CAVITY };
            shapes.push(SectionShape { kind: ShapeKind::Cavity, n: None, line: false, dash: None, points: cavity.to_vec() });
        } else {
            let n = number(format!("{} {detail}", text(lang, "leg.frame")), None, &mut legend);
            shapes.push(SectionShape { kind: ShapeKind::Frame, n: Some(n), line: false, dash: None, points: outline });
        }

        // ── the stile of a hinged window beside the jamb ──
        let mut sash_notes = false;
        let mut sash_shapes: Vec<(SectionShape, String, Option<&'static str>)> = Vec::new();
        if let (Some(cell), Some(((_, lip), thick, face))) = (sash, &slide) {
            use crate::kozijn::{SASH_WINDOW_INNER_STOP_MM as INNER, SASH_WINDOW_PARTING_MM as PARTING};
            let (thick, face, lip) = (*thick, *face, *lip);
            let jamb = self.frame_width - SLIDE_STOP;
            // 2 mm of play between the sash and the face it slides along
            let (x0, x1) = (jamb + 2.0, jamb + 2.0 + face);
            let glass = (if cell.glass_mm > 0.0 { cell.glass_mm } else { 24.0 }).min((thick - 12.0).max(4.0));
            let mut sash_at = |y0: f64, key: &str| {
                sash_shapes.push((
                    SectionShape { kind: ShapeKind::Sash, n: None, line: false, dash: None, points: rect(x0, y0 + 0.5, x1, y0 + thick - 0.5) },
                    format!("{} {} × {}", text(lang, key), size(thick), size(face)),
                    None,
                ));
                let v = y0 + (thick - glass) / 2.0;
                sash_shapes.push((
                    SectionShape { kind: ShapeKind::Glass, n: None, line: false, dash: None, points: rect(x1 - 15.0, v, x1 + 60.0, v + glass) },
                    if key == "leg.upperSash" { format!("{} ({} mm)", text(lang, "leg.glass"), size(glass)) } else { String::new() },
                    None,
                ));
            };
            sash_at(lip, "leg.upperSash");
            let parting = lip + thick;
            // at the head only the upper sash reaches the frame
            if side < 2 {
                sash_at(parting + PARTING, "leg.lowerSash");
            }
            sash_shapes.push((
                SectionShape { kind: ShapeKind::Lat, n: None, line: false, dash: None, points: rect(jamb - 5.0, parting, self.frame_width, parting + PARTING) },
                format!("{} {} × {}", text(lang, "leg.partingBead"), size(PARTING), size(SLIDE_STOP + 5.0)),
                None,
            ));
            sash_shapes.push((
                SectionShape { kind: ShapeKind::Lat, n: None, line: false, dash: None, points: rect(jamb, self.frame_depth - INNER, self.frame_width, self.frame_depth) },
                format!("{} {} × {}", text(lang, "leg.innerStop"), size(INNER), size(SLIDE_STOP)),
                None,
            ));
        } else if let (Some(cell), Some((thick, face)), true) = (sash, sash.and_then(|c| c.stacked), side == 3 && assembly.is_none() && !threshold_on && !self.material.is_profile_system()) {
            // the sill of a verticaal schuifraam: the lower sash stands on it, behind the binnenaanslaglat
            use crate::kozijn::SASH_WINDOW_INNER_STOP_MM as INNER;
            let y1 = depth - INNER;
            let y0 = y1 - thick;
            match floor_under(&member_outline, y0, y1).or_else(|| Some(mm(rightmost_at(&member_outline, (y0 + y1) / 2.0))).filter(|v| v.is_finite())) {
                Some(floor) if y0 > 0.0 => {
                    let x0 = floor + 1.0;
                    sash_shapes.push((
                        SectionShape { kind: ShapeKind::Sash, n: None, line: false, dash: None, points: rect(x0, y0 + 0.5, x0 + face, y1 - 0.5) },
                        format!("{} {} × {}", text(lang, "leg.lowerSash"), size(thick), size(face)),
                        None,
                    ));
                    let glass = (if cell.glass_mm > 0.0 { cell.glass_mm } else { 24.0 }).min((thick - 12.0).max(4.0));
                    let v = y0 + (thick - glass) / 2.0;
                    sash_shapes.push((
                        SectionShape { kind: ShapeKind::Glass, n: None, line: false, dash: None, points: rect(x0 + face - 15.0, v, x0 + face + 60.0, v + glass) },
                        format!("{} ({} mm)", text(lang, "leg.glass"), size(glass)),
                        None,
                    ));
                    let stop = floor_under(&member_outline, y1, depth - 0.5).unwrap_or(floor);
                    sash_shapes.push((
                        SectionShape { kind: ShapeKind::Lat, n: None, line: false, dash: None, points: rect(stop, y1, stop + SLIDE_STOP, depth) },
                        format!("{} {} × {}", text(lang, "leg.innerStop"), size(INNER), size(SLIDE_STOP)),
                        None,
                    ));
                }
                _ => notes.push("noRebate"),
            }
        } else if let Some(cell) = sash.filter(|_| assembly.is_none() && sash.is_some_and(|c| c.stacked.is_none())) {
            let raam = &self.aansluiting.raam;
            let (outside_rebate, inside_rebate) = rebates(&member_outline);
            let pick = if threshold_bi {
                // the leaf of an inward opening door stands against the inside of the frame
                Some((Rebate { floor: 0.0, shoulder: 0.0 }, false))
            } else if threshold_on {
                // the threshold of an outward opening door: the leaf stands in the rebate from the outside
                outside_rebate.map(|r| (r, true))
            } else {
                match (cell.outward, outside_rebate, inside_rebate) {
                    (Some(true), Some(r), _) => Some((r, true)),
                    (_, _, Some(r)) => Some((r, false)),
                    (_, Some(r), None) => Some((r, true)),
                    _ => None,
                }
            };
            match pick {
                None => notes.push("noRebate"),
                Some((rebate, from_outside)) => {
                    // from the outside the sash stands behind the face; from the inside its inside face
                    // is level with the frame, but a sash thicker than the rebate stands out beyond it
                    let thick = if cell.door { DOOR_THICKNESS } else { SASH_THICKNESS };
                    // a door that opens inward has its leaf the other way round across its thickness
                    let mirrored = cell.door && !from_outside;
                    let y0 = if from_outside {
                        if cell.door { raam.door_behind_outside_mm } else { raam.behind_outside_mm }
                    } else if cell.door {
                        depth - raam.door_inside_recess_mm - thick
                    } else {
                        (depth - raam.inside_recess_mm - thick).max(rebate.shoulder)
                    };
                    // the wall-side edge runs to 38.1 behind the outside face of a sash, to 36.1 of a door
                    let edge_end = if cell.door { DOOR_EDGE_END } else { 38.1 } + 0.1;
                    // The wall-side edge of the sash runs from 2.2 to 38.2 behind its outside face. The room
                    // is set at both ends of it, from the floor of the rebate as it is there: on a floor with
                    // a fall (a sill) the sash follows the fall, so there is no gap at its low end.
                    let width = member_outline.iter().map(|p| p[0]).fold(0.0, f64::max);
                    let floor_at = |v: f64| Some(rightmost_at(&member_outline, y0 + v)).filter(|x| x.is_finite() && *x < width - 1.0);
                    // the ends of the edge: where the room is set (the other way round on a mirrored leaf)
                    let (end_a, end_b) = if mirrored { (thick - 2.2, thick - edge_end) } else { (2.2, edge_end) };
                    let (floor_out, floor_in) = match (floor_at(end_a), floor_at(end_b)) {
                        (Some(out), Some(inside)) => (out, inside),
                        _ => {
                            let flat = floor_under(&member_outline, y0 + end_a.min(end_b), y0 + end_a.max(end_b)).unwrap_or(rebate.floor);
                            (flat, flat)
                        }
                    };
                    // the edge has a draft of 1.9 over its height of its own; the rest is what the floor and the room ask
                    // a door leaf on its threshold has the room of the drawing, which is more than a window's
                    let (room_out, room_in) = if threshold_on {
                        (raam.door_sill_clearance_out_mm, raam.door_sill_clearance_in_mm)
                    } else {
                        (raam.clearance_out_mm, raam.clearance_in_mm)
                    };
                    let draft = if threshold_bi { 0.0 } else { (floor_in - floor_out) + (room_in - room_out) - SASH_DRAFT };
                    let door_edge: Vec<[f64; 2]> = if threshold_bi {
                        DOOR_FLAT.to_vec()
                    } else if mirrored {
                        DOOR.iter().map(|p| [p[0], DOOR_THICKNESS - p[1]]).collect()
                    } else {
                        DOOR.to_vec()
                    };
                    // the head of the sash is the section of its stile; the sill is cut in three along the fall
                    let sash_pieces = |x0: f64| -> Vec<Vec<[f64; 2]>> {
                        let drafted = |p: &[f64; 2]| p[0] < 4.0 && if mirrored { p[1] <= thick - 30.0 } else { p[1] >= 30.0 };
                        let adjust = |p: &[f64; 2]| [x0 + if drafted(p) { p[0] + draft } else { p[0] }, y0 + p[1]];
                        if cell.door {
                            vec![door_edge.iter().map(adjust).collect()]
                        } else if side == 3 {
                            SASH_SILL.iter().map(|piece| piece.iter().map(adjust).collect()).collect()
                        } else {
                            vec![SASH.iter().map(adjust).collect()]
                        }
                    };
                    // The sash does not stand in the wood of the frame: where the fall of a sill and its lip
                    // would have it do so, it is set out until it clears.
                    let start = if threshold_bi {
                        // a flat bottom over the highest point of the threshold under the leaf
                        let mut top = f64::NEG_INFINITY;
                        let mut y = y0;
                        while y <= y0 + thick {
                            top = top.max(rightmost_at(&member_outline, y + 0.01));
                            y += 0.5;
                        }
                        top + raam.door_bi_clearance_mm
                    } else {
                        floor_out + room_out
                    };
                    let mut x0 = start;
                    while !threshold_bi && x0 - start < 15.0 && collides(&member_outline, &sash_pieces(x0)) {
                        x0 += 0.1;
                    }
                    let x0 = mm(x0);
                    let place = |u: f64, v: f64| [x0 + u, y0 + v];
                    let pieces = sash_pieces(x0);
                    for (index, outline) in pieces.into_iter().enumerate() {
                        let label = if index == 0 && cell.door {
                            format!("{} {}", text(lang, "leg.door"), size(DOOR_THICKNESS))
                        } else if index == 0 {
                            format!("{} {} × {}", text(lang, "leg.sash"), size(SASH_THICKNESS), size(SASH_FACE))
                        } else {
                            String::new()
                        };
                        sash_shapes.push((
                            SectionShape { kind: ShapeKind::Sash, n: None, line: false, dash: None, points: outline },
                            label,
                            None,
                        ));
                    }
                    if !cell.door {
                    // the glass stands 4 from the floor of the pocket, the bead 3 beyond it
                    let glass = if cell.glass_mm > 0.0 { cell.glass_mm } else { 23.8 };
                    let (outer, inner) = (
                        cell.panes.first().copied().unwrap_or(5.0).min(glass / 2.0),
                        cell.panes.last().copied().filter(|_| cell.panes.len() > 1).unwrap_or(4.0).min(glass / 2.0),
                    );
                    let cavity = (glass - outer - inner).max(0.0);
                    let rect_at = |v0: f64, v1: f64| vec![place(GLASS_U0, v0), place(GLASS_U1, v0), place(GLASS_U1, v1), place(GLASS_U0, v1)];
                    let glass_v0 = POCKET_V0 + 4.0;
                    sash_shapes.push((
                        SectionShape { kind: ShapeKind::Glass, n: None, line: false, dash: None, points: rect_at(glass_v0, glass_v0 + outer) },
                        format!("{} {}-{}-{} ({} mm)", text(lang, "leg.glass"), size(outer), size((cavity * 10.0).round() / 10.0), size(inner), size(glass)),
                        None,
                    ));
                    sash_shapes.push((
                        SectionShape { kind: ShapeKind::Glass, n: None, line: false, dash: None, points: rect_at(glass_v0 + glass - inner, glass_v0 + glass) },
                        String::new(),
                        None,
                    ));
                    if cell.bead_inside {
                        let (su, sv) = (cell.bead_u / BEAD_U, cell.bead_v / BEAD_V);
                        let bead_v0 = glass_v0 + glass + 3.0;
                        let bead: Vec<[f64; 2]> = BEAD
                            .iter()
                            .map(|&[u, v]| place(POCKET_U + (u - POCKET_U) * su, bead_v0 + v * sv))
                            .collect();
                        sash_shapes.push((
                            SectionShape { kind: ShapeKind::Bead, n: None, line: false, dash: None, points: bead },
                            format!("{} {} × {}", text(lang, "leg.bead"), size(cell.bead_v), size(cell.bead_u)),
                            None,
                        ));
                    } else {
                        sash_notes = true;
                    }
                    }
                }
            }
        }
        if sash_notes {
            notes.push("beadOutside");
        }
        // the manchet stands on the threshold the sheet draws it on
        if threshold_on && !threshold_bi && assembly.is_none() && self.aansluiting.manchet {
            for (index, line) in MANCHET.iter().enumerate() {
                let n = (index == 0).then(|| number(text(lang, "leg.manchet").to_string(), who(supply.waterslag), &mut legend));
                shapes.push(SectionShape { kind: ShapeKind::Drawn, n, line: true, dash: None, points: line.to_vec() });
            }
        }
        for (mut shape, label, delivery) in sash_shapes {
            if !label.is_empty() {
                shape.n = Some(number(label, delivery, &mut legend));
            }
            shapes.push(shape);
        }

        // ── the carrier and the other timber ──
        let loose = edge.map(|e| e.overig.as_slice()).unwrap_or(&[]);
        if let Some(c) = carrier {
            let label = c.profile.as_ref().map(|p| format!(", {}", p.name)).unwrap_or_default();
            let material = if c.material.is_empty() { String::new() } else { format!(" {}", c.material) };
            let described = format!("{} {} × {}{material}{label}", text(lang, carrier_key(c.kind)), size(c.height), size(c.width));
            let (kind, delivery, dash) = if made {
                (ShapeKind::Carrier, who(supply.drager), None)
            } else {
                (ShapeKind::Existing, Some(text(lang, "delivery.derden")), Some((3, 2)))
            };
            let n = number(described, delivery, &mut legend);
            shapes.push(SectionShape { kind, n: Some(n), line: false, dash, points: rect(seat - thickness, c.offset_mm, seat, c.offset_mm + c.width) });
        }
        for lat in loose {
            let material = if lat.material.is_empty() { String::new() } else { format!(" {}", lat.material) };
            let n = number(format!("{} {} × {}{material}", text(lang, lat_key(lat.kind)), size(lat.height), size(lat.width)), who(supply.drager), &mut legend);
            shapes.push(SectionShape { kind: ShapeKind::Lat, n: Some(n), line: false, dash: None, points: rect(seat - thickness - lat.height, lat.offset_mm, seat - thickness, lat.offset_mm + lat.width) });
        }
        let base = seat - thickness - loose.iter().map(|l| l.height).fold(0.0, f64::max);

        // ── the seal in each plane of the joint ──
        if let Some(e) = edge {
            let band = (depth / 4.0).min(12.0);
            let planes = [
                ("buiten", e.seals.buiten, [0.0, band]),
                ("midden", e.seals.midden, [depth / 2.0 - 6.0, depth / 2.0 + 6.0]),
                ("binnen", e.seals.binnen, [(depth - band).max(0.0), depth]),
            ];
            for (plane, seal, [y0, y1]) in planes {
                if seal == SealType::Geen {
                    continue;
                }
                let n = number(format!("{} {}", text(lang, seal_key(seal)), text(lang, &format!("plane.{plane}"))), who(supply.afdichting), &mut legend);
                shapes.push(SectionShape { kind: ShapeKind::Seal, n: Some(n), line: false, dash: None, points: rect(base - gap, y0, base, y1) });
            }

            // ── the water layer: along the face of the carrier, over its width ──
            let water = &e.water;
            if water.material != WaterMaterial::Geen {
                let strip = if water.width_mm > 0.0 { water.width_mm } else { 150.0 };
                let along = carrier.map_or(strip, |c| strip.min(if c.width > 0.0 { c.width } else { strip }));
                let start = carrier.map_or(0.0, |c| c.offset_mm);
                let delivery = if water.material == WaterMaterial::Lood { supply.lood } else { supply.folie };
                let n = number(format!("{} {} mm, {}", text(lang, water_key(water.material)), size(strip), text(lang, fixing_key(water.fixing))), who(delivery), &mut legend);
                shapes.push(SectionShape {
                    kind: ShapeKind::Water, n: Some(n), line: true, dash: None,
                    points: vec![[seat - thickness - 1.5, start + along], [seat - thickness - 1.5, start], [seat - 0.5, start]],
                });
            }

            // ── the foils across the joint, on the outside and the inside plane ──
            for (folie, y, place) in [(e.folie_buiten, -2.0, "buiten"), (e.folie_binnen, depth + 2.0, "binnen")] {
                if folie == FolieType::Geen {
                    continue;
                }
                let dash = match folie {
                    FolieType::Dampopen => Some((4, 2)),
                    FolieType::Vochtvariabel => Some((1, 2)),
                    _ => None,
                };
                let n = number(format!("{} {}, {}", text(lang, "leg.folie"), text(lang, folie_key(folie)), text(lang, &format!("plane.{place}"))), who(supply.folie), &mut legend);
                shapes.push(SectionShape { kind: ShapeKind::Folie, n: Some(n), line: true, dash, points: {
                    let end=if cavity>0.0 {outer-negge+if place=="buiten" {0.25*cavity} else {0.75*cavity}}
                        else if place=="buiten" {y+50.} else {y-50.};
                    let x=if place=="buiten" {reveal-2.} else {reveal-5.};
                    vec![[0.,y],[x,y],[x,end]]
                } });
            }
        }

        // ── what is put on the sheet ──
        for shape in &mut shapes {
            shape.points = shape.points.iter().map(|p| turn(side, *p).map(mm)).collect();
        }
        let all: Vec<[f64; 2]> = shapes.iter().flat_map(|s| s.points.iter().copied()).collect();
        let min = |i: usize| all.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min) - 12.0;
        let max = |i: usize| all.iter().map(|p| p[i]).fold(f64::NEG_INFINITY, f64::max) + 12.0;
        ConnectionSection { side, shapes, legend, notes, bounds: [min(0), min(1), max(0), max(1)] }
    }

    /// The sides that have something to show: a carrier, a part, a water layer
    /// or a seal that was asked for.
    pub fn connection_sides(&self) -> Vec<usize> {
        (0..4usize)
            .filter(|side| {
                self.edges.get(*side).is_some_and(|e| {
                    e.carrier.is_some() || !e.parts.is_empty() || !e.overig.is_empty()
                })
            })
            .collect()
    }
}

/// The name of a side for a title.
pub fn side_name(side: usize, lang: Lang) -> &'static str {
    text(lang, &format!("side.{}", side.min(MEETING_RAILS)))
}

/// What is missing for a complete drawing, as a sentence.
pub fn note_text(note: &str, lang: Lang) -> &'static str {
    text(lang, &format!("note.{note}"))
}


/// The stile of a hinged window as the maker's drawing has it (C-101,
/// "56X78"): thickness 56 through the wall, 78 across, with the pocket for the
/// glass on the daylight side. Local coordinates of the sash: u from the wall
/// side of the sash to the daylight side, v from its outside face to its
/// inside face. The arcs of the drawing are corners.
const SASH_THICKNESS: f64 = 56.0;
const SASH_FACE: f64 = 78.0;
const SASH_DRAFT: f64 = 1.9;
const SASH: [[f64; 2]; 15] = [
    [61.0, 54.0], [59.0, 56.0], [21.0, 56.0], [19.0, 54.0], [19.0, 45.0], [25.0, 45.0], [25.0, 40.0],
    [3.9, 40.0], [1.9, 38.2], [0.0, 2.2], [2.0, 0.0], [72.6, 0.0], [75.5, 2.5], [78.0, 13.0], [61.0, 13.0],
];
/// The sill of the sash (C-101, ONDERDORPEL): the same outline as the stile,
/// with the notch of the drip at its wall side and two saw cuts along the fall,
/// so that it comes in three pieces: the upper rail, the wedge between the cuts
/// and the lower piece with the nose.
const SASH_SILL: [&[[f64; 2]]; 3] = [
    &[
        [59.0, 56.0], [61.0, 54.0], [61.0, 27.0], [57.0, 27.0], [57.0, 26.8], [6.2, 14.7], [6.2, 14.8], [0.7, 14.8],
        [1.9, 38.1], [3.9, 40.0], [25.0, 40.0], [25.0, 45.0], [19.0, 45.0], [19.0, 54.0], [21.0, 56.0],
    ],
    &[[61.0, 26.8], [61.0, 21.0], [6.2, 8.5], [6.2, 14.7]],
    &[
        [57.0, 21.0], [61.0, 21.0], [61.0, 13.0], [78.0, 13.0], [75.4, 2.2], [72.5, 0.0], [2.0, 0.0], [0.0, 2.1],
        [0.3, 7.0], [6.2, 8.5],
    ],
];
/// The leaf of a door (C-310, "Kader 5500-S"): 54 thick, with the same edge as
/// the sash (the draft, the step of the draught strip) and no pocket for glass
/// in the stretch the section shows. The drawing breaks the leaf off; so does
/// this, at 90.
const DOOR_THICKNESS: f64 = 54.0;
const DOOR_CROP: f64 = 90.0;
const DOOR_EDGE_END: f64 = 36.1;
const DOOR: [[f64; 2]; 11] = [
    [0.0, 2.1], [2.0, 0.0], [DOOR_CROP, 0.0], [DOOR_CROP, 54.0], [21.0, 54.0], [19.0, 52.0], [19.0, 43.0],
    [25.0, 43.0], [25.0, 38.0], [3.9, 38.0], [1.9, 36.1],
];
/// The threshold of an outward opening door (C-310, "Premax BU"): 114 deep, a
/// slope of 10 degrees to the outside, the step the door leaf has its notch
/// for, and a chamber. Local coordinates of a sill: x from the wall side up,
/// y across the depth from the outside. The arcs of the drawing are corners.
const PREMAX_BU: [[f64; 2]; 9] = [
    [45.3, 114.0], [48.3, 111.0], [48.3, 69.0], [46.3, 67.0], [31.3, 67.0], [19.9, 2.5], [16.9, 0.0], [0.0, 0.0],
    [0.0, 114.0],
];
const PREMAX_BU_CAVITY: [[f64; 2]; 4] = [[7.6, 40.6], [19.3, 40.6], [19.3, 103.3], [7.6, 103.3]];
/// The leaf of an inward opening door (C-313) has the same edge, the other way
/// round across its thickness; the bottom of the leaf on a Premax BI is flat,
/// with a chamfer of 1.5.
const DOOR_FLAT: [[f64; 2]; 6] = [
    [0.0, 1.5], [1.5, 0.0], [DOOR_CROP, 0.0], [DOOR_CROP, 54.0], [1.5, 54.0], [0.0, 52.5],
];
/// The threshold of an inward opening door (C-313, "Premax BI"): 114 deep, a
/// slope of 7 degrees to the outside, a step and a ribbed top, and a chamber.
/// The shallow curves of the ribs are corners.
const PREMAX_BI: [[f64; 2]; 15] = [
    [0.0, 0.0], [9.1, 0.0], [12.1, 2.6], [20.9, 73.0], [35.7, 73.0], [38.7, 76.0], [38.7, 80.9], [35.7, 84.8],
    [38.7, 88.7], [38.7, 96.5], [35.7, 100.4], [38.7, 104.2], [38.7, 111.0], [35.7, 114.0], [0.0, 114.0],
];
const PREMAX_BI_CAVITY: [[f64; 2]; 4] = [[4.6, 44.5], [12.1, 44.5], [12.1, 98.7], [4.6, 98.7]];
/// The manchet round the foot of the stijl of a door on a Premax BU (C-310,
/// "Manchet"): a thin sleeve that rises from the nose of the threshold along
/// the outside and the inside of the frame to 78.3, with its top lips over the
/// stijl either side of the leaf. Drawn as the sheet has it, in lines.
const MANCHET: [[[f64; 2]; 2]; 8] = [
    [[16.9, 0.0], [73.3, 0.0]], [[73.3, 0.0], [76.3, 3.0]], [[76.3, 3.0], [76.3, 24.0]], [[78.3, 0.0], [78.3, 24.0]],
    [[76.3, 78.0], [76.3, 111.0]], [[78.3, 78.0], [78.3, 114.0]], [[73.3, 114.0], [76.3, 111.0]], [[45.3, 114.0], [73.3, 114.0]],
];
/// The pocket of the sash holds the glass from v = 13; the glass stands 4 from its floor.
const POCKET_V0: f64 = 13.0;
const POCKET_U: f64 = 61.0;
const GLASS_U0: f64 = 65.0;
const GLASS_U1: f64 = 106.3;
/// The glazing bead of the drawing, 15 by 17, with its nose.
const BEAD_U: f64 = 17.0;
const BEAD_V: f64 = 15.0;
const BEAD: [[f64; 2]; 8] = [
    [61.0, 0.0], [78.0, 0.0], [75.5, 12.6], [72.6, 15.0], [68.0, 15.0], [65.0, 12.0], [65.0, 11.0], [61.0, 11.0],
];

/// The window beside a jamb: what the section needs of its cell.
#[derive(Debug, Clone, PartialEq)]
pub struct SashCell {
    pub glass_mm: f64,
    /// The thickness of the panes, outermost first; empty where it is not known.
    pub panes: Vec<f64>,
    pub bead_v: f64,
    pub bead_u: f64,
    pub bead_inside: bool,
    /// Opens outward (`Some(true)`), inward, or it is not said.
    pub outward: Option<bool>,
    /// A door leaf and not a window: its edge only, no glass.
    pub door: bool,
    /// A verticaal schuifraam: the thickness and the face width of its two
    /// sashes, which stand one behind the other in the jamb.
    pub stacked: Option<(f64, f64)>,
}

/// The section over the wisseldorpels of a verticaal schuifraam is asked for
/// as a side of its own, after the four of the frame.
pub const MEETING_RAILS: usize = 4;

/// How far the stops of a verticaal schuifraam stand proud of the jamb.
const SLIDE_STOP: f64 = 15.0;

/// The jamb or head of a verticaal schuifraam: a block with the outside stop
/// left on it. The sashes slide along its face, kept apart by the
/// scheidingslat and held in by the binnenaanslaglat. `None` where the
/// frame is too shallow for two sashes of this thickness.
fn slide_member(width: f64, depth: f64, sash: f64) -> Option<(Vec<[f64; 2]>, f64)> {
    use crate::kozijn::{SASH_WINDOW_INNER_STOP_MM, SASH_WINDOW_PARTING_MM};
    let lip = depth - SASH_WINDOW_INNER_STOP_MM - SASH_WINDOW_PARTING_MM - 2.0 * sash;
    (lip >= 5.0 && width > 2.0 * SLIDE_STOP).then(|| {
        let face = width - SLIDE_STOP;
        (vec![[0.0, 0.0], [width, 0.0], [width, lip], [face, lip], [face, depth], [0.0, depth]], lip)
    })
}

/// How far the member goes toward the daylight side at depth `y`.
fn rightmost_at(points: &[[f64; 2]], y: f64) -> f64 {
    let mut right = f64::NEG_INFINITY;
    for i in 0..points.len() {
        let [xa, ya] = points[i];
        let [xb, yb] = points[(i + 1) % points.len()];
        if ya == yb || y < ya.min(yb) || y >= ya.max(yb) {
            continue;
        }
        right = right.max(xa + (xb - xa) * (y - ya) / (yb - ya));
    }
    right
}

/// How far a point is from the nearest edge of the outline.
fn edge_distance(polygon: &[[f64; 2]], p: [f64; 2]) -> f64 {
    let mut nearest = f64::INFINITY;
    for i in 0..polygon.len() {
        let (a, b) = (polygon[i], polygon[(i + 1) % polygon.len()]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let length2 = dx * dx + dy * dy;
        let t = if length2 == 0.0 { 0.0 } else { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / length2).clamp(0.0, 1.0) };
        nearest = nearest.min((p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy));
    }
    nearest
}

/// Whether a point lies in the outline, and not on its edge (ray casting).
fn inside(polygon: &[[f64; 2]], p: [f64; 2]) -> bool {
    if edge_distance(polygon, p) < 0.05 {
        return false;
    }
    let mut within = false;
    let mut j = polygon.len().wrapping_sub(1);
    for i in 0..polygon.len() {
        let (a, b) = (polygon[i], polygon[j]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            within = !within;
        }
        j = i;
    }
    within
}

/// Whether the pieces of a sash stand in the wood of the member: a corner of
/// one lies in the other.
fn collides(member: &[[f64; 2]], pieces: &[Vec<[f64; 2]>]) -> bool {
    pieces.iter().any(|piece| {
        piece.iter().any(|p| inside(member, *p)) || member.iter().any(|p| inside(piece, *p))
    })
}

/// The floor of the rebate under a sash standing over the stretch `y0..y1`:
/// the highest the member comes there, short of the full width. A floor with
/// a fall (a sill) is met at its high end, where the sash rests; a lip at the
/// shoulder is not part of it.
fn floor_under(points: &[[f64; 2]], y0: f64, y1: f64) -> Option<f64> {
    let width = points.iter().map(|p| p[0]).fold(0.0, f64::max);
    let mut floor = f64::NEG_INFINITY;
    let mut y = y0;
    while y <= y1 {
        let x = rightmost_at(points, y + 0.01);
        if x.is_finite() && x < width - 1.0 {
            floor = floor.max(x);
        }
        y += 0.5;
    }
    floor.is_finite().then_some(mm(floor))
}

/// The rebate of a member on the daylight side: where its floor is and where
/// it ends along the depth (its shoulder).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Rebate {
    floor: f64,
    shoulder: f64,
}

/// The rebate of a member on the daylight side, from the outside face and from
/// the inside face: where the member is cut back from its full width.
fn rebates(points: &[[f64; 2]]) -> (Option<Rebate>, Option<Rebate>) {
    let width = points.iter().map(|p| p[0]).fold(0.0, f64::max);
    let depth = points.iter().map(|p| p[1]).fold(0.0, f64::max);
    let rightmost = |y: f64| rightmost_at(points, y);
    let cut = |y: f64| rightmost(y) < width - 1.0;
    let scan = |start: f64, step: f64| -> Option<Rebate> {
        if !cut(start) {
            return None;
        }
        let (mut y, mut floor) = (start, f64::INFINITY);
        while y > 0.0 && y < depth && cut(y) {
            floor = floor.min(rightmost(y));
            y += step;
        }
        floor.is_finite().then(|| {
            // the shoulder is a corner of the outline: the one the scan stopped next to
            let at = points.iter().map(|p| p[1]).filter(|v| (v - y).abs() < 0.6).fold(f64::NAN, |best, v| if best.is_nan() || (v - y).abs() < (best - y).abs() { v } else { best });
            Rebate { floor: mm(floor), shoulder: mm(if at.is_nan() { y.clamp(0.0, depth) } else { at }) }
        })
    };
    (scan(0.01, 0.5), scan(depth - 0.01, -0.5))
}

impl crate::kozijn::Kozijn {
    /// The window beside a side of the frame: the hinged cell at the outer edge
    /// of the frame on that side. A window that is not at the frame stands
    /// against a divider.
    fn sash_beside(&self, side: usize) -> Option<SashCell> {
        use crate::kozijn::PanelType;
        use crate::layout::Vakvulling;
        let geometry = crate::geometry::compute_2d_geometry(self);
        let rects = &geometry.cell_rects;
        // in a free layout the vakken are the leaves of its tree, not the cells
        let vakken = self.vakken();
        let cell_of = |i: usize| vakken.iter().find(|(at, _)| *at == i).map(|(_, c)| c);
        // the cell that reaches furthest toward this side
        let edge = |cr: &crate::geometry::CellRect| match side {
            0 => cr.rect.x,
            1 => -(cr.rect.x + cr.rect.width),
            2 => cr.rect.y,
            _ => -(cr.rect.y + cr.rect.height),
        };
        let outermost = rects.iter().map(edge).fold(f64::INFINITY, f64::min);
        let cr = rects.iter().find(|cr| {
            edge(cr) <= outermost + 1.0
                && cell_of(cr.cell_index).is_some_and(|c| matches!(c.panel_type, PanelType::Turn | PanelType::TurnTilt | PanelType::Door | PanelType::SashWindow))
        })?;
        let cell = cell_of(cr.cell_index)?;
        let usual = |v: f64, fallback: f64| if v > 0.0 { v } else { fallback };
        let bead = cell.glaslat.as_ref();
        Some(SashCell {
            glass_mm: cell.glazing.thickness_mm,
            panes: cell.glazing.panes.iter().map(|p| p.thickness_mm).collect(),
            bead_v: usual(bead.map_or(0.0, |b| b.width_mm), BEAD_V),
            bead_u: usual(bead.map_or(0.0, |b| b.height_mm), BEAD_U),
            bead_inside: match &cr.vulling {
                Some(Vakvulling::Raam { glaslat: Some(at), .. } | Vakvulling::Deur { glaslat: Some(at), .. }) => at != "buiten",
                _ => bead.map_or(true, |b| b.position == crate::glaslat::GlaslatPosition::Binnen),
            },
            door: cell.panel_type == PanelType::Door,
            stacked: (cell.panel_type == PanelType::SashWindow).then(|| {
                let thick = cell.sash_depth.filter(|d| d.is_finite() && *d > 0.0).unwrap_or_else(|| crate::kozijn::sash_window_depth(self.frame.frame_depth));
                (thick, cell.sash_width.filter(|w| w.is_finite() && *w > 0.0).unwrap_or(69.0))
            }),
            outward: match cell.opening_direction {
                Some(crate::kozijn::OpeningDirection::Outward) => Some(true),
                Some(crate::kozijn::OpeningDirection::Inward) => Some(false),
                _ => None,
            },
        })
    }

    /// The verticaal schuifraam of the frame: the thickness of its sashes,
    /// the height of its wisseldorpels and its glass. The first one, where
    /// there are more.
    fn sash_window(&self) -> Option<(f64, f64, f64)> {
        use crate::kozijn::PanelType;
        let geometry = crate::geometry::compute_2d_geometry(self);
        let fitted = crate::kozijn::sash_window_depth(self.frame.frame_depth);
        geometry.cell_rects.iter().find_map(|cr| {
            let in_layout = matches!(&cr.vulling, Some(crate::layout::Vakvulling::Raam { open_type, .. }) if open_type == "verticaalschuif");
            let cell = self.cells.get(cr.cell_index).filter(|c| !in_layout && c.panel_type == PanelType::SashWindow);
            if !in_layout && cell.is_none() {
                return None;
            }
            let thick = cell.and_then(|c| c.sash_depth).filter(|d| d.is_finite() && *d > 0.0).unwrap_or(fitted);
            let rail = cr.vulling.as_ref().and_then(crate::layout::Vakvulling::sash_window).or(cell.and_then(|c| c.sash_window.as_ref())).and_then(|s| s.meeting_rail_width_mm).unwrap_or(crate::kozijn::SASH_WINDOW_MEETING_RAIL_MM);
            let glass = cell.map(|c| c.glazing.thickness_mm).filter(|g| g.is_finite() && *g > 0.0).unwrap_or(24.0);
            Some((thick, rail, glass))
        })
    }

    /// The sides that have a section to show: those of the frame with a
    /// connection, and the wisseldorpels of a verticaal schuifraam in timber.
    pub fn detail_sides(&self) -> Vec<usize> {
        let mut sides = self.frame.connection_sides();
        if !self.frame.material.is_profile_system() && self.sash_window().is_some() {
            sides.push(MEETING_RAILS);
        }
        sides
    }

    /// The vertical section over the two wisseldorpels of a verticaal
    /// schuifraam, the sashes closed: the bottom rail of the upper sash
    /// outside, the top rail of the lower one inside, and between them the
    /// schuine sluitnaad across the room of the scheidingslat. Local x goes
    /// up from the middle of the rails, y across the depth from the outside
    /// face of the frame. Empty where the frame has no such window.
    pub fn meeting_rail_section(&self, lang: Lang) -> ConnectionSection {
        use crate::kozijn::{SASH_WINDOW_INNER_STOP_MM as INNER, SASH_WINDOW_JOINT_INSET_MM as INSET, SASH_WINDOW_PARTING_MM as PARTING};
        let side = MEETING_RAILS;
        let mut shapes: Vec<SectionShape> = Vec::new();
        let mut legend: Vec<SectionLegend> = Vec::new();
        let mut notes: Vec<&'static str> = Vec::new();
        let Some((thick, rail, glass)) = self.sash_window().filter(|_| !self.frame.material.is_profile_system()) else {
            return ConnectionSection { side, shapes, legend, notes, bounds: [0.0, 0.0, 100.0, 100.0] };
        };
        let depth = self.frame.frame_depth;
        // the upper sash stands behind the outside stop of the jamb
        let lip = depth - INNER - PARTING - 2.0 * thick;
        if lip < 5.0 {
            notes.push("noRebate");
        }
        let upper = lip.max(0.0);
        let lower = upper + thick + PARTING;
        let (top, bottom) = (rail / 2.0, -rail / 2.0);
        // the sluitnaad: near the upper sash at the top, near the lower one at the bottom
        let (joint_top, joint_bottom) = (upper + thick + INSET, lower - INSET);
        let view = 45.0;
        let glass = glass.min((thick - 12.0).max(4.0));
        let mut push = |kind: ShapeKind, points: Vec<[f64; 2]>, line: Option<(i64, i64)>, text: Option<String>, is_line: bool| {
            let n = text.map(|text| {
                let n = legend.len() + 1;
                legend.push(SectionLegend { n, text, delivery: None, delivery_code: None });
                n
            });
            shapes.push(SectionShape { kind, n, line: is_line, dash: line, points });
        };
        let thick_edge = crate::kozijn::sash_window_meeting_rail_depth(thick);
        // the stiles of the two sashes beyond the rails, cut off
        push(ShapeKind::Glass, rect(top - 15.0, upper + (thick - glass) / 2.0, top + view, upper + (thick + glass) / 2.0),
            None, Some(format!("{} ({} mm)", text(lang, "leg.glass"), size(glass))), false);
        push(ShapeKind::Glass, rect(bottom - view, lower + (thick - glass) / 2.0, bottom + 15.0, lower + (thick + glass) / 2.0), None, None, false);
        push(ShapeKind::Sash, vec![[bottom, upper + 0.5], [top, upper + 0.5], [top, joint_top], [bottom, joint_bottom]],
            None, Some(format!("{} {} × {}", text(lang, "leg.meetingUpper"), size(thick_edge), size(rail))), false);
        push(ShapeKind::Sash, vec![[bottom, joint_bottom], [top, joint_top], [top, lower + thick - 0.5], [bottom, lower + thick - 0.5]],
            None, Some(format!("{} {} × {}", text(lang, "leg.meetingLower"), size(thick_edge), size(rail))), false);
        push(ShapeKind::Seal, vec![[bottom, joint_bottom], [top, joint_top]], None, Some(text(lang, "leg.meetingJoint").to_string()), true);
        push(ShapeKind::Drawn, vec![[bottom - view, 0.0], [top + view, 0.0]], Some((3, 2)), Some(text(lang, "leg.frameFace").to_string()), true);
        push(ShapeKind::Drawn, vec![[bottom - view, depth], [top + view, depth]], Some((3, 2)), None, true);
        for shape in &mut shapes {
            shape.points = shape.points.iter().map(|p| turn(side, *p).map(mm)).collect();
        }
        let all: Vec<[f64; 2]> = shapes.iter().flat_map(|s| s.points.iter().copied()).collect();
        let min = |i: usize| all.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min) - 12.0;
        let max = |i: usize| all.iter().map(|p| p[i]).fold(f64::NEG_INFINITY, f64::max) + 12.0;
        ConnectionSection { side, shapes, legend, notes, bounds: [min(0), min(1), max(0), max(1)] }
    }

    /// The section of one side of the frame with its texts in `lang`: the
    /// connection to the wall and, beside a jamb, the stile of the window.
    /// Side 4 is the section over the wisseldorpels of a verticaal schuifraam.
    pub fn connection_section_in(&self, side: usize, lang: Lang) -> ConnectionSection {
        if side == MEETING_RAILS {
            return self.meeting_rail_section(lang);
        }
        if (self.berdu_open_base() && side<4) || (self.provix_door_study() && side<2) {
            let mut shapes=Vec::new();
            let mut legend=Vec::new();
            let mut push=|kind,pts:Vec<[f64;2]>,text|{
                let n=legend.len()+1;
                shapes.push(SectionShape {kind,n:Some(n),line:false,dash:None,
                    points:pts.into_iter().map(|p|turn(side,p)).collect()});
                legend.push(SectionLegend{n,text,delivery:None,delivery_code:None});
            };
            if side!=3 {
                let (outline,name)=self.frame.member_outline(side);
                push(ShapeKind::Frame,outline,name.unwrap_or_default());
            } else {
                push(ShapeKind::InnerLeaf,rect(-8.,0.,0.,102.),"Vloerpeil".into());
            }
            if self.provix_door_study() {
                push(ShapeKind::Sash,vec![[53.,0.],[118.,0.],[118.,79.],[75.,79.],[75.,64.],[53.,64.]],
                    "Referentieblad · proefmaten".into());
            } else if let Some((_,_,t,gap))=self.berdu_leaf(){
                push(ShapeKind::Sash,rect(if side==3 {gap} else {53.},102.-t,118.,102.),
                    format!("Berdu RZ 200 · {t} mm"));
            }
            let mut bounds=[f64::INFINITY,f64::INFINITY,f64::NEG_INFINITY,f64::NEG_INFINITY];
            for q in shapes.iter().flat_map(|s|&s.points) {
                for i in 0..2 {
                    bounds[i]=bounds[i].min(q[i]-12.);
                    bounds[i+2]=bounds[i+2].max(q[i]+12.);
                }
            }
            return ConnectionSection{side,shapes,legend,notes:vec![],bounds};
        }
        let sash = if self.frame.aansluiting.raam.show { self.sash_beside(side) } else { None };
        self.frame.connection_section_with(side, lang, sash.as_ref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edge::{CarrierKind, EdgeConfig, EdgePart, PartKind};
    use crate::kozijn::Kozijn;

    fn kozijn() -> Kozijn {
        let mut k = Kozijn::new("Raam", "K01", 1000.0, 1400.0);
        for side in 0..4 {
            let mut edge = EdgeConfig::default();
            edge.carrier.as_mut().unwrap().offset_mm = 10.0;
            edge.seals.binnen = SealType::Kit;
            edge.folie_buiten = FolieType::Dampopen;
            k.frame.set_edge_config(side, &serde_json::to_string(&edge).unwrap()).unwrap();
        }
        k.frame
            .set_aansluiting(r#"{"wall":{"outerLeafMm":100,"neggeMm":70,"cavityMm":140,"insulationMm":120,"innerLeafMm":150}}"#)
            .unwrap();
        k
    }

    fn bounds(points: &[[f64; 2]]) -> [f64; 4] {
        let min = |i: usize| points.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min);
        let max = |i: usize| points.iter().map(|p| p[i]).fold(f64::NEG_INFINITY, f64::max);
        [min(0), min(1), max(0), max(1)]
    }

    fn of(section: &ConnectionSection, kind: ShapeKind) -> Vec<&SectionShape> {
        section.shapes.iter().filter(|s| s.kind == kind).collect()
    }

    #[test]
    fn a_side_is_turned_the_way_it_is_built() {
        assert_eq!(turn(0, [-10.0, 30.0]), [-10.0, 30.0]);
        assert_eq!(turn(1, [-10.0, 30.0]), [10.0, 30.0]);
        assert_eq!(turn(2, [-10.0, 30.0]), [30.0, -10.0], "the wall of a head is above it");
        assert_eq!(turn(3, [-10.0, 30.0]), [30.0, 10.0], "the wall of a sill is below it");
    }

    #[test]
    fn the_member_is_the_outline_of_its_profile_and_the_sill_has_its_own() {
        let k = kozijn();
        let (stijl, name) = k.frame.member_outline(0);
        assert!(stijl.len() > 4, "the library profile has its rebate: {stijl:?}");
        assert!(name.unwrap().contains("67"));
        let (sill, _) = k.frame.member_outline(3);
        assert!(sill.len() > 4 && sill != stijl);
        // a profile that is not in the library is a block of the frame's size
        let mut other = k.clone();
        other.frame.profile.id = "onbekend".into();
        other.frame.left_profile = None;
        let (block, _) = other.frame.member_outline(0);
        assert_eq!(block, rect(0.0, 0.0, other.frame.frame_width, other.frame.frame_depth));
    }

    #[test]
    fn the_section_has_a_part_for_what_the_model_says_numbered_like_its_legend() {
        let k = kozijn();
        let s = k.frame.connection_section(0);
        for kind in [ShapeKind::OuterLeaf, ShapeKind::Insulation, ShapeKind::InnerLeaf, ShapeKind::Frame, ShapeKind::Carrier, ShapeKind::Seal, ShapeKind::Water, ShapeKind::Folie] {
            assert!(!of(&s, kind).is_empty(), "{kind:?}");
        }
        assert_eq!(of(&s, ShapeKind::Seal).len(), 2, "buiten (compriband) and binnen (kit)");
        assert_eq!(of(&s, ShapeKind::Folie).len(), 2);
        assert_eq!(of(&s, ShapeKind::Folie).iter().map(|f| f.dash).collect::<Vec<_>>(), [Some((4, 2)), None]);
        assert_eq!(s.legend.iter().map(|l| l.n).collect::<Vec<_>>(), (1..=s.legend.len()).collect::<Vec<_>>());
        assert_eq!(s.shapes.iter().filter_map(|x| x.n).collect::<Vec<_>>(), (1..=s.legend.len()).collect::<Vec<_>>());
        let text = |needle: &str| s.legend.iter().find(|l| l.text.starts_with(needle)).unwrap_or_else(|| panic!("{needle}: {:?}", s.legend));
        assert_eq!(text("Spouwlat").text, "Spouwlat 38 × 100 vuren");
        assert_eq!(text("Spouwlat").delivery, Some("Af fabriek"));
        assert_eq!(text("Compriband").delivery, Some("Door derden"));
        assert_eq!(text("DPC-folie").text, "DPC-folie 150 mm, geniet");
        assert_eq!(text("Buitenblad").text, "Buitenblad 100 mm");
    }

    #[test]
    fn the_carrier_the_wall_and_the_other_timber_stand_where_the_model_puts_them() {
        let mut k = kozijn();
        let s = k.frame.connection_section(0);
        assert_eq!(bounds(&of(&s, ShapeKind::Carrier)[0].points), [-38.0, 10.0, 0.0, 110.0]);
        // the wall stands beyond the carrier and the setting room
        let outer = bounds(&of(&s, ShapeKind::OuterLeaf)[0].points);
        assert_eq!((outer[2], outer[1], outer[3]), (-43.0, -70.0, 30.0));
        assert_eq!({ let i = bounds(&of(&s, ShapeKind::InnerLeaf)[0].points); (i[1], i[3]) }, (170.0, 320.0));
        assert_eq!({ let i = bounds(&of(&s, ShapeKind::Insulation)[0].points); (i[1], i[3]) }, (50.0, 170.0));
        // other timber beside the carrier
        let mut edge = k.frame.edges[0].clone();
        edge.overig = vec![crate::edge::EdgeLat { width: 56.0, height: 12.0, offset_mm: 20.0, ..crate::edge::EdgeLat::default() }];
        k.frame.set_edge_config(0, &serde_json::to_string(&edge).unwrap()).unwrap();
        let s = k.frame.connection_section(0);
        let lat = bounds(&of(&s, ShapeKind::Lat)[0].points);
        assert_eq!((lat[0], lat[2]), (-50.0, -38.0));
        // a right jamb is the mirror; head and sill stand on edge
        let right = k.frame.connection_section(1);
        assert_eq!(bounds(&of(&right, ShapeKind::Carrier)[0].points), [0.0, 10.0, 38.0, 110.0]);
        let head = k.frame.connection_section(2);
        assert_eq!(bounds(&of(&head, ShapeKind::Carrier)[0].points), [10.0, -38.0, 110.0, 0.0]);
        let sill = k.frame.connection_section(3);
        assert_eq!({ let b = bounds(&of(&sill, ShapeKind::Carrier)[0].points); (b[1], b[3]) }, (0.0, 38.0));
        assert!(s.is_plan() && !head.is_plan());
    }

    #[test]
    fn a_side_with_nothing_says_what_is_missing_and_a_carrier_that_is_not_ours_is_dashed() {
        let mut k = Kozijn::new("Raam", "K02", 1000.0, 1400.0);
        assert!(k.frame.connection_sides().is_empty());
        let bare = k.frame.connection_section(0);
        assert_eq!(bare.shapes.iter().map(|s| s.kind).collect::<Vec<_>>(), [ShapeKind::Frame]);
        assert_eq!(bare.notes, ["noWall"]);
        let mut edge = EdgeConfig::default();
        edge.carrier.as_mut().unwrap().kind = CarrierKind::BestaandeLat;
        k.frame.set_edge_config(0, &serde_json::to_string(&edge).unwrap()).unwrap();
        let s = k.frame.connection_section(0);
        let existing = of(&s, ShapeKind::Existing);
        assert_eq!((existing.len(), existing[0].dash), (1, Some((3, 2))));
        assert_eq!(s.legend.iter().find(|l| l.text.starts_with("Bestaande")).unwrap().delivery, Some("Door derden"));
        assert_eq!(k.frame.connection_sides(), [0]);
        // a wall without a negge is drawn from the outside face, and says so
        k.frame.set_aansluiting(r#"{"wall":{"outerLeafMm":100}}"#).unwrap();
        assert_eq!(k.frame.connection_section(0).notes, ["negge"]);
        // parts alone make a side worth drawing
        let mut parts = EdgeConfig::bare();
        parts.parts = vec![EdgePart { kind: PartKind::Waterslag, width_mm: None, ponds: None, note: String::new() }];
        k.frame.set_edge_config(3, &serde_json::to_string(&parts).unwrap()).unwrap();
        assert_eq!(k.frame.connection_sides(), [0, 3]);
    }

    #[test]
    fn every_text_is_in_all_four_languages_and_the_pdf_font_has_their_letters() {
        for (key, values) in TEXTS {
            assert!(values.iter().all(|v| !v.trim().is_empty()), "{key}");
        }
        // what differs between languages does: only names that are the same word are shared
        for (key, values) in TEXTS.iter().filter(|(_, v)| v[0] == v[1]) {
            assert!(["water.epdm", "water.pvc", "seal.tape"].contains(key), "{key} reads the same in Dutch and English: {values:?}");
        }
        // the languages are written with their own letters, and the font of the PDF has every one of them
        assert!(TEXTS.iter().any(|(_, v)| v[2].contains('ä')) && TEXTS.iter().any(|(_, v)| v[3].contains('ı')));
        #[cfg(feature = "export")]
        for (key, values) in TEXTS {
            for value in values {
                assert_eq!(crate::export::pdf_font::shown(value), *value, "{key}");
            }
        }
        assert_eq!(text(Lang::En, "pdf.title"), "Connection to the wall");
        assert_eq!(text(Lang::Nl, "no.such.key"), "?");
    }

    #[test]
    fn the_legend_is_in_the_language_asked_for() {
        let k = kozijn();
        let nl = k.frame.connection_section(0);
        assert_eq!(nl.legend, k.frame.connection_section_in(0, Lang::Nl).legend);
        let first = |lang| k.frame.connection_section_in(0, lang).legend.into_iter().map(|l| l.text).collect::<Vec<_>>();
        let (en, de, tr) = (first(Lang::En), first(Lang::De), first(Lang::Tr));
        assert!(en.contains(&"Cavity batten 38 × 100 vuren".to_string()), "{en:?}");
        assert!(de.contains(&"Hohlraumlatte 38 × 100 vuren".to_string()), "{de:?}");
        assert!(tr.iter().any(|t| t.starts_with("Boşluk çıtası")), "{tr:?}");
        assert!(en.contains(&"Outer leaf 100 mm".to_string()));
        assert!(en.contains(&"DPC membrane 150 mm, stapled".to_string()), "{en:?}");
        assert!(en.contains(&"Membrane vapour-permeable, outside".to_string()), "{en:?}");
        assert!(de.contains(&"Kompriband außen".to_string()), "{de:?}");
        let who = |lang| k.frame.connection_section_in(0, lang).legend.into_iter().filter_map(|l| l.delivery).collect::<Vec<_>>();
        assert!(who(Lang::En).contains(&"Factory-fitted") && who(Lang::En).contains(&"By others"));
        assert!(who(Lang::De).contains(&"Ab Werk montiert"));
        assert_eq!(side_name(3, Lang::De), "Unten");
        assert_eq!(note_text("noWall", Lang::En), "The wall is not filled in; only the frame and the connection are drawn.");
        assert_eq!(Lang::from_code(None), Lang::Nl);
        assert_eq!(Lang::from_code(Some("de-DE")), Lang::De);
        assert_eq!(Lang::from_code(Some("TR")), Lang::Tr);
        assert_eq!(Lang::from_code(Some("fr")), Lang::En);
    }

    #[test]
    fn the_carrier_sits_in_the_rebate_of_the_wall_side_and_stays_at_the_face_over_a_lip() {
        // a renovation rebate: 13 deep from 30 mm behind the outside face, a lip of 30 in front
        let renovation = [[0.0, 0.0], [67.0, 0.0], [67.0, 114.0], [13.0, 114.0], [13.0, 30.0], [0.0, 30.0]];
        assert_eq!(wall_seat(&renovation, 35.0, 114.0), 13.0, "wholly in the rebate");
        assert_eq!(wall_seat(&renovation, 10.0, 110.0), 0.0, "over the lip");
        assert_eq!(wall_seat(&renovation, 200.0, 300.0), 0.0, "beyond the member");
        let mut k = kozijn();
        let profile = crate::profile::ProfileDefinition {
            id: "renovatie".into(), name: "Renovatie".into(), material: "wood".into(), material_subtype: None,
            width: 67.0, depth: 114.0, sightline: 0.0, glazing_rebate: 0.0, cross_section: renovation.to_vec(),
            details: Default::default(), uf_value: 0.0, applicable_as: vec![], sponning: None, kvt_type: None,
            profile_series: None, is_parametric: false, groove_figures: vec![], glaslat_width: None,
            glaslat_height: None, achterhout: None, glasinval: None, joint_planes: vec![],
        };
        k.frame.member_profiles = std::sync::Arc::new([("renovatie".to_string(), profile)].into_iter().collect());
        k.frame.profile = crate::profile::ProfileRef { id: "renovatie".into(), name: "Renovatie".into() };
        k.frame.left_profile = None;
        let mut edge = k.frame.edges[0].clone();
        {
            let c = edge.carrier.as_mut().unwrap();
            c.kind = crate::edge::CarrierKind::Strook;
            c.width = 79.0;
            c.height = 18.0;
            c.offset_mm = 35.0;
        }
        k.frame.set_edge_config(0, &serde_json::to_string(&edge).unwrap()).unwrap();
        let s = k.frame.connection_section(0);
        let carrier = bounds(&of(&s, ShapeKind::Carrier)[0].points);
        assert_eq!((carrier[0], carrier[2]), (-5.0, 13.0), "18 thick, standing in the 13 deep rebate");
        assert_eq!(bounds(&of(&s, ShapeKind::OuterLeaf)[0].points)[2], 13.0 - 18.0 - 5.0);
        assert_eq!(bounds(&of(&s, ShapeKind::Seal)[0].points)[2], -5.0);
        assert_eq!(bounds(&of(&s, ShapeKind::Water)[0].points)[0], 13.0 - 18.0 - 1.5);
        // over the lip the same strip stays at the face
        edge.carrier.as_mut().unwrap().offset_mm = 10.0;
        edge.carrier.as_mut().unwrap().width = 100.0;
        k.frame.set_edge_config(0, &serde_json::to_string(&edge).unwrap()).unwrap();
        let carrier = bounds(&of(&k.frame.connection_section(0), ShapeKind::Carrier)[0].points);
        assert_eq!((carrier[0], carrier[2]), (-18.0, 0.0));
    }

    #[test]
    fn the_wall_side_chosen_on_a_side_is_drawn() {
        let flat = vec![[0.0, 0.0], [67.0, 0.0], [67.0, 63.0], [50.0, 63.0], [50.0, 114.0], [0.0, 114.0]];
        let custom = wall_profile(flat.clone(), RandsponningType::Kalksponning, Some((8.0, 60.0)));
        assert_eq!(wall_seat(&custom, 27.0, 87.0), 8.0);
        assert_eq!(wall_seat(&custom, 26.0, 87.0), 0.0);
        assert_eq!(wall_profile(flat.clone(), RandsponningType::Renovatie, Some((51.0, 60.0))), flat);
        assert_eq!(with_wall_side(flat.clone(), RandsponningType::Vlak), flat);
        let kalk = with_wall_side(flat.clone(), RandsponningType::Kalksponning);
        assert_eq!(kalk[kalk.len() - 5..], [[0.0, 114.0], [0.0, 94.0], [10.0, 94.0], [10.0, 20.0], [0.0, 20.0]]);
        let reno = with_wall_side(flat.clone(), RandsponningType::Renovatie);
        assert_eq!(reno[reno.len() - 4..], [[0.0, 114.0], [13.0, 114.0], [13.0, 30.0], [0.0, 30.0]]);
        // a section with its own wall side keeps it; a member too shallow for the figure is left
        let own = vec![[0.0, 0.0], [67.0, 0.0], [67.0, 114.0], [13.0, 114.0], [13.0, 30.0], [0.0, 30.0]];
        assert_eq!(with_wall_side(own.clone(), RandsponningType::Kalksponning), own);
        let shallow = vec![[0.0, 0.0], [67.0, 0.0], [67.0, 30.0], [0.0, 30.0]];
        assert_eq!(with_wall_side(shallow.clone(), RandsponningType::Kalksponning), shallow);
        // in the section: the member has the groove, and a carrier over the lips stays at the face
        let mut k = kozijn();
        for side in 0..4 {
            let mut edge = k.frame.edges[side].clone();
            edge.randsponning_type = RandsponningType::Kalksponning;
            k.frame.set_edge_config(side, &serde_json::to_string(&edge).unwrap()).unwrap();
        }
        let s = k.frame.connection_section(0);
        let member = &of(&s, ShapeKind::Frame)[0].points;
        assert!(member.contains(&[10.0, 94.0]) && member.contains(&[10.0, 20.0]));
        assert_eq!(bounds(&of(&s, ShapeKind::Carrier)[0].points)[0], -38.0);
        // a carrier lying wholly in the groove sits in it
        let mut edge = k.frame.edges[0].clone();
        {
            let c = edge.carrier.as_mut().unwrap();
            c.kind = crate::edge::CarrierKind::Strook;
            c.width = 50.0;
            c.height = 10.0;
            c.offset_mm = 30.0;
        }
        k.frame.set_edge_config(0, &serde_json::to_string(&edge).unwrap()).unwrap();
        let carrier = bounds(&of(&k.frame.connection_section(0), ShapeKind::Carrier)[0].points);
        assert_eq!((carrier[0], carrier[2]), (0.0, 10.0));
    }

    fn with_outline(k: &mut Kozijn, outline: Vec<[f64; 2]>) {
        let profile = crate::profile::ProfileDefinition {
            id: "eigen".into(), name: "Eigen".into(), material: "wood".into(), material_subtype: None,
            width: 67.0, depth: 114.0, sightline: 0.0, glazing_rebate: 0.0, cross_section: outline,
            details: Default::default(), uf_value: 0.0, applicable_as: vec![], sponning: None, kvt_type: None,
            profile_series: None, is_parametric: false, groove_figures: vec![], glaslat_width: None,
            glaslat_height: None, achterhout: None, glasinval: None, joint_planes: vec![],
        };
        k.frame.member_profiles = std::sync::Arc::new([("eigen".to_string(), profile)].into_iter().collect());
        k.frame.profile = crate::profile::ProfileRef { id: "eigen".into(), name: "Eigen".into() };
        k.frame.left_profile = None;
        k.frame.right_profile = None;
    }

    fn hinged(k: &mut Kozijn) {
        k.cells[0].panel_type = crate::kozijn::PanelType::Turn;
        k.cells[0].glazing.thickness_mm = 23.8;
        k.cells[0].glazing.panes = vec![
            crate::kozijn::Pane { thickness_mm: 5.0, pane_type: "float".into() },
            crate::kozijn::Pane { thickness_mm: 4.0, pane_type: "float".into() },
        ];
    }

    #[test]
    fn the_stile_of_a_hinged_window_stands_in_the_rebate_beside_the_jamb() {
        let mut k = kozijn();
        // a fixed pane has no stile to draw
        assert!(of(&k.connection_section_in(0, Lang::Nl), ShapeKind::Sash).is_empty());
        hinged(&mut k);
        // the library frame has its rebate on the inside (17 deep from 50, 51 wide): the sash stands in it,
        // 3.1 from the floor; being 56 thick it starts at the shoulder (63) and stands 5 out beyond the frame
        let s = k.connection_section_in(0, Lang::Nl);
        let sash = of(&s, ShapeKind::Sash);
        assert_eq!(sash.len(), 1);
        assert_eq!(bounds(&sash[0].points), [53.1, 63.0, 131.1, 119.0]);
        // the glass 4 from the floor of the pocket: 5 mm outer pane and 4 mm inner pane, cavity 14.8
        let panes = of(&s, ShapeKind::Glass);
        assert_eq!(panes.len(), 2);
        assert_eq!(bounds(&panes[0].points), [118.1, 80.0, 159.4, 85.0]);
        assert_eq!(bounds(&panes[1].points), [118.1, 99.8, 159.4, 103.8]);
        // the bead 3 beyond the glass, 15 thick and 17 deep as the drawing has it
        let bead = bounds(&of(&s, ShapeKind::Bead)[0].points);
        assert_eq!((bead[0], bead[2]), (114.1, 131.1));
        assert_eq!((bead[1], bead[3]), (106.8, 121.8));
        let texts: Vec<&str> = s.legend.iter().map(|l| l.text.as_str()).collect();
        assert!(texts.contains(&"Raamhout 56 × 78"), "{texts:?}");
        assert!(texts.contains(&"Glas 5-14.8-4 (23.8 mm)"), "{texts:?}");
        assert!(texts.contains(&"Glaslat 15 × 17"), "{texts:?}");
        assert_eq!(s.legend.iter().map(|l| l.n).collect::<Vec<_>>(), (1..=s.legend.len()).collect::<Vec<_>>());
        // the right jamb is the mirror, and the window can be left out
        let right = bounds(&of(&k.connection_section_in(1, Lang::Nl), ShapeKind::Sash)[0].points);
        assert_eq!((right[0], right[2]), (-131.1, -53.1));
        k.frame.set_aansluiting(r#"{"raam":{"show":false}}"#).unwrap();
        assert!(of(&k.connection_section_in(0, Lang::Nl), ShapeKind::Sash).is_empty());
    }

    #[test]
    fn the_manchet_stands_round_the_foot_of_the_stijl_on_a_premax_bu() {
        let mut k = kozijn();
        k.cells[0].panel_type = crate::kozijn::PanelType::Door;
        k.frame.set_aansluiting(r#"{"threshold":"premax_bu"}"#).unwrap();
        let count = |k: &Kozijn| k.connection_section_in(3, Lang::Nl).shapes.iter().filter(|s| s.kind == ShapeKind::Drawn).count();
        assert_eq!(count(&k), 0, "without it there is no manchet");
        k.frame.set_aansluiting(r#"{"threshold":"premax_bu","manchet":true}"#).unwrap();
        let s = k.connection_section_in(3, Lang::Nl);
        let lines: Vec<&SectionShape> = s.shapes.iter().filter(|x| x.kind == ShapeKind::Drawn).collect();
        assert_eq!(lines.len(), 8);
        assert!(lines.iter().all(|l| l.line && l.points.len() == 2));
        assert!(s.legend.iter().any(|l| l.text == "Manchet"), "{:?}", s.legend);
        assert_eq!(s.legend.iter().map(|l| l.n).collect::<Vec<_>>(), (1..=s.legend.len()).collect::<Vec<_>>());
        // the sheet turns a sill: the top lips lie at 76.3 and 78.3 over the outside and the inside of the frame
        let top: Vec<f64> = lines.iter().filter(|l| l.points.iter().all(|p| p[1] <= -76.0)).map(|l| -l.points[0][1]).collect();
        assert!(top.contains(&76.3) && top.contains(&78.3), "{top:?}");
        // it rises from the nose of the threshold (16.9) and stands at the outside and the inside end of the depth
        let all: Vec<[f64; 2]> = lines.iter().flat_map(|l| l.points.iter().copied()).collect();
        let b = bounds(&all);
        assert_eq!((b[0], b[2], b[1], b[3]), (0.0, 114.0, -78.3, -16.9));
        // on another threshold, or without a door, it is not drawn
        k.frame.set_aansluiting(r#"{"threshold":"premax_bi","manchet":true}"#).unwrap();
        assert_eq!(count(&k), 0);
        k.frame.set_aansluiting(r#"{"threshold":"premax_bu","manchet":true}"#).unwrap();
        k.cells[0].panel_type = crate::kozijn::PanelType::Turn;
        assert_eq!(count(&k), 0);
        assert_eq!(text(Lang::De, "leg.manchet"), "Manschette");
    }

    #[test]
    fn holonite_and_dts_come_as_the_maker_draws_them() {
        use crate::door_sills::{DTS, HOLONITE};
        let mut k = kozijn();
        k.cells[0].panel_type = crate::kozijn::PanelType::Door;
        // Holonite: the blue pieces and the lines of the sheet, in the place of the sill of the frame
        k.frame.set_aansluiting(r#"{"threshold":"holonite"}"#).unwrap();
        let s = k.connection_section_in(3, Lang::Nl);
        assert!(of(&s, ShapeKind::Frame).is_empty() && of(&s, ShapeKind::Sash).is_empty());
        assert_eq!(of(&s, ShapeKind::Threshold).len(), HOLONITE.pieces.len());
        assert_eq!(s.shapes.iter().filter(|x| x.kind == ShapeKind::Drawn).count(), HOLONITE.lines.len());
        assert!(s.legend.iter().any(|l| l.text == "Dorpel Holonite"), "{:?}", s.legend);
        // the product is 116 wide, standing 3.5 outside the frame, and 52 high (the sheet turns a sill)
        let all: Vec<[f64; 2]> = of(&s, ShapeKind::Threshold).iter().flat_map(|p| p.points.iter().copied()).collect();
        let b = bounds(&all);
        assert_eq!((b[0], b[1], b[2], b[3]), (-3.5, -52.0, 112.5, 0.0));
        // DTS: its lines, and the two pieces of the bottom of the leaf
        k.frame.set_aansluiting(r#"{"threshold":"dts"}"#).unwrap();
        let s = k.connection_section_in(3, Lang::Nl);
        assert_eq!(of(&s, ShapeKind::Sash).len(), DTS.pieces.len());
        assert!(of(&s, ShapeKind::Threshold).is_empty());
        assert_eq!(s.shapes.iter().filter(|x| x.kind == ShapeKind::Drawn).count(), DTS.lines.len());
        assert!(s.legend.iter().any(|l| l.text == "Dorpel DTS") && s.legend.iter().any(|l| l.text == "Deurblad 54"), "{:?}", s.legend);
        assert_eq!(s.legend.iter().map(|l| l.n).collect::<Vec<_>>(), (1..=s.legend.len()).collect::<Vec<_>>());
        // the leaf stands 24 behind the outside face, as in the drawing
        let leaf: Vec<[f64; 2]> = of(&s, ShapeKind::Sash).iter().flat_map(|p| p.points.iter().copied()).collect();
        assert_eq!((bounds(&leaf)[0], bounds(&leaf)[2]), (24.0, 78.0));
        // a window at the sill is not touched, and nothing else of the frame moves
        k.cells[0].panel_type = crate::kozijn::PanelType::Turn;
        assert!(s.legend.len() > 3 && of(&k.connection_section_in(3, Lang::Nl), ShapeKind::Drawn).is_empty());
        assert_eq!(text(Lang::En, "leg.door"), "Door leaf");
    }

    #[test]
    fn a_free_layout_shows_its_window_door_and_threshold_like_a_grid() {
        use crate::kozijn::{OpeningDirection, PanelType};
        use crate::layout::{leaf, Vakvulling};
        for (vulling, panel, out) in [
            (Vakvulling::Raam { open_type: "draaikiep".into(), hinge_side: None, glaslat: None, opens_outward: Some(false), hardware: None, roeden: None }, PanelType::TurnTilt, false),
            (Vakvulling::Deur { door_kind: "enkel".into(), leaves: None, hinge_side: None, glaslat: None, opens_outward: Some(true), hardware: None, roeden: None }, PanelType::Door, true),
        ] {
            let (mut grid, mut free) = (kozijn(), kozijn());
            grid.cells[0].change_panel_opening(panel, Some(if out { OpeningDirection::Outward } else { OpeningDirection::Inward }), &grid.frame);
            free.layout = Some(leaf(vulling));
            for k in [&mut grid, &mut free] {
                k.frame.set_aansluiting(r#"{"threshold":"holonite"}"#).unwrap();
            }
            for side in 0..4 {
                let (a, b) = (grid.connection_section_in(side, Lang::Nl), free.connection_section_in(side, Lang::Nl));
                assert!(!of(&a, ShapeKind::Sash).is_empty() || !of(&a, ShapeKind::Threshold).is_empty());
                assert_eq!(serde_json::to_string(&a).unwrap(), serde_json::to_string(&b).unwrap(), "side {side}");
            }
        }
    }

    #[test]
    fn an_inward_opening_door_has_its_leaf_the_other_way_round_and_a_flat_bottom_on_its_threshold() {
        let mut k = kozijn();
        k.cells[0].panel_type = crate::kozijn::PanelType::Door;
        // the library frame has its rebate on the inside: the leaf has its inside face 7 behind the frame's
        let s = k.connection_section_in(0, Lang::Nl);
        let leaf = of(&s, ShapeKind::Sash);
        assert_eq!(bounds(&leaf[0].points), [53.1, 53.0, 143.1, 107.0]);
        // the edge is that of the outward leaf, mirrored across its thickness: the notch is on the outside end
        let notch = leaf[0].points.iter().find(|p| (p[1] - (53.0 + 54.0 - 38.0)).abs() < 1e-6 && p[0] > 60.0).copied();
        assert!(notch.is_some(), "{:?}", leaf[0].points);
        // nothing of the leaf stands in the wood of the frame
        let outline = k.frame.member_outline(0).0;
        assert!(!collides(&outline, &[leaf[0].points.clone()]));
        // an outward opening door is not mirrored
        let outward = of(&{ let mut o = kozijn(); o.cells[0].panel_type = crate::kozijn::PanelType::Door; with_outline(&mut o, vec![[0.0, 0.0], [50.0, 0.0], [50.0, 67.0], [67.0, 67.0], [67.0, 114.0], [0.0, 114.0]]); o.connection_section_in(0, Lang::Nl) }, ShapeKind::Sash)[0].points.clone();
        assert_eq!(bounds(&outward)[1], 24.0);
        // on its threshold: the bottom is flat, 4 over the highest point (38.7) of the Premax BI
        k.frame.set_aansluiting(r#"{"threshold":"premax_bi"}"#).unwrap();
        let s = k.connection_section_in(3, Lang::Nl);
        assert!(s.legend.iter().any(|l| l.text == "Dorpel Premax BI"), "{:?}", s.legend);
        assert_eq!(of(&s, ShapeKind::Threshold).len(), 1);
        assert_eq!(of(&s, ShapeKind::Cavity).len(), 1);
        assert!(of(&s, ShapeKind::Frame).is_empty());
        let sill = bounds(&of(&s, ShapeKind::Threshold)[0].points);
        assert_eq!(sill, [0.0, -38.7, 114.0, 0.0]);
        let leaf = bounds(&of(&s, ShapeKind::Sash)[0].points);
        assert_eq!((leaf[0], leaf[2]), (53.0, 107.0));
        assert!((-leaf[3] - 42.7).abs() < 1e-6, "{leaf:?}");
        assert_eq!(of(&s, ShapeKind::Sash)[0].points.len(), 6, "a flat bottom, with its chamfers");
        // the room is the maker's
        k.frame.set_aansluiting(r#"{"threshold":"premax_bi","raam":{"doorBiClearanceMm":6.0,"doorInsideRecessMm":10.0}}"#).unwrap();
        let moved = bounds(&of(&k.connection_section_in(3, Lang::Nl), ShapeKind::Sash)[0].points);
        assert_eq!((moved[0], moved[2]), (50.0, 104.0));
        assert!((-moved[3] - 44.7).abs() < 1e-6, "{moved:?}");
    }

    #[test]
    fn a_door_stands_on_its_threshold_with_the_room_of_the_drawing() {
        let mut k = kozijn();
        k.cells[0].panel_type = crate::kozijn::PanelType::Door;
        // without a threshold the sill of the frame is drawn
        let plain = k.connection_section_in(3, Lang::Nl);
        assert!(of(&plain, ShapeKind::Threshold).is_empty() && of(&plain, ShapeKind::Frame).len() == 1);
        k.frame.set_aansluiting(r#"{"threshold":"premax_bu"}"#).unwrap();
        let s = k.connection_section_in(3, Lang::Nl);
        // the threshold takes the place of the frame's sill, with its chamber
        assert!(of(&s, ShapeKind::Frame).is_empty());
        assert_eq!(of(&s, ShapeKind::Threshold).len(), 1);
        assert_eq!(of(&s, ShapeKind::Cavity).len(), 1);
        assert!(s.legend.iter().any(|l| l.text == "Dorpel Premax BU"), "{:?}", s.legend);
        // the sheet turns a sill (wall below): x is the depth, y is minus the height
        let threshold = bounds(&of(&s, ShapeKind::Threshold)[0].points);
        assert_eq!(threshold, [0.0, -48.3, 114.0, 0.0]);
        // the leaf stands 24 behind the outside face and rests 34.3 up, as on C-310 (10.2 over the fall at its outside end)
        let leaf = bounds(&of(&s, ShapeKind::Sash)[0].points);
        assert_eq!((leaf[0], leaf[2]), (24.0, 78.0));
        assert!((-leaf[3] - 34.27).abs() < 0.2, "{leaf:?}");
        // and 6.1 over the fall at its inside end
        let inner = of(&s, ShapeKind::Sash)[0].points.iter().find(|p| (p[0] - (24.0 + 36.1)).abs() < 1e-6).copied().unwrap();
        let fall = 19.9 + (60.1 - 2.5) * (31.3 - 19.9) / (67.0 - 2.5);
        assert!((-inner[1] - fall - 6.1).abs() < 0.3, "{inner:?} over {fall}");
        // the leaf does not stand in the wood of the threshold
        let outline: Vec<[f64; 2]> = PREMAX_BU.to_vec();
        let pieces: Vec<Vec<[f64; 2]>> = of(&s, ShapeKind::Sash).iter().map(|p| p.points.iter().map(|q| [-q[1], q[0]]).collect()).collect();
        assert!(!collides(&outline, &pieces));
        // a window at the sill, or a threshold at another side, is not touched by it
        k.cells[0].panel_type = crate::kozijn::PanelType::Turn;
        assert!(of(&k.connection_section_in(3, Lang::Nl), ShapeKind::Threshold).is_empty());
        k.cells[0].panel_type = crate::kozijn::PanelType::Door;
        assert!(of(&k.connection_section_in(0, Lang::Nl), ShapeKind::Threshold).is_empty());
        // the room is the maker's to set
        k.frame.set_aansluiting(r#"{"threshold":"premax_bu","raam":{"doorSillClearanceOutMm":12.0}}"#).unwrap();
        let higher = bounds(&of(&k.connection_section_in(3, Lang::Nl), ShapeKind::Sash)[0].points);
        assert!((-higher[3] - 36.09).abs() < 0.2, "{higher:?}");
        assert_eq!(text(Lang::De, "leg.threshold"), "Schwelle");
    }

    #[test]
    fn a_door_leaf_stands_in_the_rebate_with_the_edge_of_the_drawing_and_without_glass() {
        let mut k = kozijn();
        k.cells[0].panel_type = crate::kozijn::PanelType::Door;
        // the library frame: rebate from the inside, 51 wide; a leaf that opens inward has its inside face 7 behind the frame's (C-313)
        let s = k.connection_section_in(0, Lang::Nl);
        let leaf = of(&s, ShapeKind::Sash);
        assert_eq!(leaf.len(), 1);
        assert_eq!(bounds(&leaf[0].points), [53.1, 53.0, 143.1, 107.0]);
        assert!(of(&s, ShapeKind::Glass).is_empty() && of(&s, ShapeKind::Bead).is_empty(), "the stile of a door has no glass");
        assert!(s.legend.iter().any(|l| l.text == "Deurblad 54"), "{:?}", s.legend);
        // from the outside the leaf stands 24 behind the face, as on C-310
        with_outline(&mut k, vec![[0.0, 0.0], [50.0, 0.0], [50.0, 67.0], [67.0, 67.0], [67.0, 114.0], [0.0, 114.0]]);
        assert_eq!(bounds(&of(&k.connection_section_in(0, Lang::Nl), ShapeKind::Sash)[0].points), [53.1, 24.0, 143.1, 78.0]);
        // the head and the sill have the same edge, and nothing of the leaf stands in the frame
        for side in [1, 2, 3] {
            let section = k.connection_section_in(side, Lang::Nl);
            let pieces = of(&section, ShapeKind::Sash);
            assert_eq!(pieces.len(), 1, "side {side}");
            let local: Vec<[f64; 2]> = pieces[0].points.iter().map(|p| [p[0], p[1]]).collect();
            assert_eq!(local.len(), 11);
        }
        assert_eq!(text(Lang::En, "leg.door"), "Door leaf");
        // the room for the door is set apart from the window's
        k.frame.set_aansluiting(r#"{"raam":{"doorBehindOutsideMm":30.0}}"#).unwrap();
        assert_eq!(bounds(&of(&k.connection_section_in(0, Lang::Nl), ShapeKind::Sash)[0].points)[1], 30.0);
    }

    #[test]
    fn the_head_of_the_sash_is_the_section_of_its_stile_and_the_sill_comes_in_three_pieces() {
        let mut k = kozijn();
        hinged(&mut k);
        // the head: the same sash, in the rebate of the head; the sheet turns it (depth along, wall above)
        let head = k.connection_section_in(2, Lang::Nl);
        let sash = of(&head, ShapeKind::Sash);
        assert_eq!(sash.len(), 1);
        assert_eq!(bounds(&sash[0].points), [63.0, 53.1, 119.0, 131.1]);
        assert_eq!(of(&head, ShapeKind::Glass).len(), 2);
        assert_eq!(of(&head, ShapeKind::Bead).len(), 1);
        // the same outline as the stile of the jamb, turned
        let stile = of(&k.connection_section_in(0, Lang::Nl), ShapeKind::Sash)[0].points.clone();
        let turned: Vec<[f64; 2]> = stile.iter().map(|p| turn(2, *p)).collect();
        assert_eq!(sash[0].points, turned);
        // the sill: the library sill has a fall (42.1 to 50 over its rebate); the sash follows it
        let sill = k.connection_section_in(3, Lang::Nl);
        let pieces = of(&sill, ShapeKind::Sash);
        assert_eq!(pieces.len(), 3, "the upper rail, the wedge between the saw cuts, the lower piece");
        let all: Vec<[f64; 2]> = pieces.iter().flat_map(|p| p.points.iter().copied()).collect();
        let b = bounds(&all);
        // the sheet turns a sill (wall below): x is the depth, y the face
        assert_eq!((b[0], b[2]), (61.0, 117.0), "starts at the shoulder of the rebate (61), 56 thick");
        let face = b[3] - b[1];
        assert!((face - 78.0).abs() < 1e-6, "78 across: {face}");
        // the room is 3.1 at the low end of the fall (42.5 at 2.2 behind the outside face of the sash) ...
        // the low end of the fall, set out a little where the lip of the sill would stand in the sash
        let floor = -b[3] - 3.1;
        assert!((42.4..43.3).contains(&floor), "the low end of the fall: {floor}");
        // nothing of the sash stands in the wood of the sill, and nothing of the sill in the sash
        let outline = k.frame.member_outline(3).0;
        assert!(!collides(&outline, &pieces.iter().map(|p| p.points.iter().map(|q| [-q[1], q[0]]).collect()).collect::<Vec<Vec<[f64; 2]>>>()));
        // ... and 4.9 at the other end of the edge, where the floor has risen to 48.8 (and a little more where the sill's lip asked it)
        let inner = all.iter().find(|p| (p[0] - (61.0 + 38.1)).abs() < 1e-6).expect("the end of the edge");
        let room = (-inner[1]) - 48.79;
        assert!((4.9..5.8).contains(&room), "4.9 and what the lip of the sill asked: {room} at {inner:?}");
        // one legend line for the three pieces, the glass and the bead as at the stile
        assert_eq!(sill.legend.iter().filter(|l| l.text.starts_with("Raamhout")).count(), 1);
        assert_eq!(of(&sill, ShapeKind::Glass).len(), 2);
        // a head or a sill that is not at a window of ours has none
        k.cells[0].panel_type = crate::kozijn::PanelType::FixedGlass;
        assert!(of(&k.connection_section_in(2, Lang::Nl), ShapeKind::Sash).is_empty());
        assert!(of(&k.connection_section_in(3, Lang::Nl), ShapeKind::Sash).is_empty());
    }

    #[test]
    fn a_rebate_from_the_outside_takes_the_sash_behind_the_outside_face_and_the_room_can_be_set() {
        let mut k = kozijn();
        hinged(&mut k);
        // buitensponning 17 x 67: a pocket from the outside face
        with_outline(&mut k, vec![[0.0, 0.0], [50.0, 0.0], [50.0, 67.0], [67.0, 67.0], [67.0, 114.0], [0.0, 114.0]]);
        let s = k.connection_section_in(0, Lang::Nl);
        assert_eq!(bounds(&of(&s, ShapeKind::Sash)[0].points), [53.1, 22.0, 131.1, 78.0], "22 behind the outside face, as on C-101");
        // the room is the maker's to set: 4 at the outside end of the edge and 6 at the inside end
        k.frame.set_aansluiting(r#"{"raam":{"clearanceOutMm":4.0,"clearanceInMm":6.0,"behindOutsideMm":20.0}}"#).unwrap();
        let moved = of(&k.connection_section_in(0, Lang::Nl), ShapeKind::Sash).remove(0).clone();
        assert_eq!(bounds(&moved.points), [54.0, 20.0, 132.0, 76.0]);
        // the edge has a draft: 4 from the floor (50) at v = 2.2 and 6 at the inside end
        let at = |v: f64| moved.points.iter().find(|p| (p[1] - (20.0 + v)).abs() < 1e-6 && p[0] < 60.0).map(|p| p[0]);
        assert_eq!(at(2.2), Some(54.0));
        assert_eq!(at(38.2), Some(56.0), "floor 50 + 6 at the inside end");
        assert!(k.frame.set_aansluiting(r#"{"raam":{"clearanceOutMm":-1.0}}"#).is_err());
        // a frame without a rebate says so and draws no window
        with_outline(&mut k, vec![[0.0, 0.0], [67.0, 0.0], [67.0, 114.0], [0.0, 114.0]]);
        let none = k.connection_section_in(0, Lang::Nl);
        assert!(of(&none, ShapeKind::Sash).is_empty() && none.notes.contains(&"noRebate"));
        assert!(note_text("noRebate", Lang::En).starts_with("The frame has no rebate"));
    }

    #[test]
    fn the_section_goes_over_the_wire_with_its_codes() {
        let mut k = kozijn();
        hinged(&mut k);
        let json = serde_json::to_value(k.connection_section_in(0, Lang::En)).unwrap();
        assert_eq!(json["side"], 0);
        let kinds: Vec<&str> = json["shapes"].as_array().unwrap().iter().map(|s| s["kind"].as_str().unwrap()).collect();
        for kind in ["outerLeaf", "frame", "sash", "glass", "bead", "carrier", "water", "folie"] {
            assert!(kinds.contains(&kind), "{kind}");
        }
        let carrier = json["legend"].as_array().unwrap().iter().find(|l| l["text"].as_str().unwrap().starts_with("Cavity batten")).unwrap();
        assert_eq!((carrier["delivery"].as_str(), carrier["deliveryCode"].as_str()), (Some("Factory-fitted"), Some("fabriek")));
        assert!(json["bounds"].as_array().unwrap().len() == 4 && json["notes"].is_array());
        let folie = json["shapes"].as_array().unwrap().iter().find(|s| s["kind"] == "folie" && !s["dash"].is_null()).unwrap();
        assert_eq!(folie["dash"], serde_json::json!([4, 2]));
    }
}
