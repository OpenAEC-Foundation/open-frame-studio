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
use crate::connection_wall::{carrier_start, Joint, Sheet, Wall, NEGGE};
use crate::door_sills::Part;
use crate::kozijn::Frame;
use crate::timber_sill::{SillPartKind, TimberSill};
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
    ("leg.rail", ["Tussendorpel", "Transom", "Kämpfer", "Ara kayıt"]),
    ("leg.mullion", ["Tussenstijl", "Mullion", "Pfosten", "Ara dikme"]),
    ("leg.panel", ["Paneel", "Panel", "Paneel", "Panel"]),
    ("leg.cell", ["vak", "light", "Feld", "göz"]),
    ("leg.plaster", ["Stucwerk", "Plaster", "Putz", "Sıva"]),
    ("leg.trim", ["Aftimmering", "Trim board", "Innenverkleidung", "Pervaz"]),
    ("leg.sillBoard", ["Vensterbank", "Window board", "Fensterbank", "Pencere tablası"]),
    ("leg.sillBrick", ["Raamdorpelsteen", "Sill tile", "Sohlbankstein", "Denizlik taşı"]),
    ("leg.sillSheet", ["Waterslag", "Sill flashing", "Fensterblech", "Denizlik sacı"]),
    ("leg.lintel", ["Stalen latei", "Steel lintel", "Stahlsturz", "Çelik lento"]),
    ("leg.screed", ["Dekvloer", "Screed", "Estrich", "Şap"]),
    ("leg.slab", ["Vloer", "Floor slab", "Bodenplatte", "Döşeme"]),
    ("leg.plinth", ["Kantplank", "Edge plank", "Sockelplatte", "Kenar plakası"]),
    ("leg.paving", ["Bestrating", "Paving", "Pflaster", "Dış kaplama"]),
    ("leg.weatherBar", ["Weldorpel", "Weather bar", "Wetterschenkel", "Damlalık"]),
    ("leg.glazingProfile", ["Beglazingsprofiel aluminium, met ontwatering", "Aluminium glazing profile, drained", "Verglasungsprofil Aluminium, entwässert", "Alüminyum cam profili, drenajlı"]),
    ("leg.stopProfile", ["Aanslagprofiel aluminium, met goot en ontwatering", "Aluminium stop profile, with drained gutter", "Anschlagprofil Aluminium, mit Entwässerungsrinne", "Alüminyum dayama profili, drenaj oluklu"]),
    ("leg.outsideBeadProfile", ["Glaslat met dorpelafdekking, aluminium", "Aluminium bead and sill cover in one", "Glasleiste mit Schwellenabdeckung, Aluminium", "Eşik kapaklı alüminyum cam çıtası"]),
    ("leg.sillCover", ["Dorpelafdekker aluminium, geventileerd", "Aluminium sill cover, ventilated", "Schwellenabdeckung Aluminium, hinterlüftet", "Alüminyum eşik kapağı, havalandırmalı"]),
    ("leg.setBack", ["terugligging", "set back", "Rücksprung", "geri çekme"]),
    ("leg.rebateWidth", ["sponningbreedte", "rebate width", "Falzbreite", "lamba genişliği"]),
    ("leg.gasket", ["Kierdichting", "Draught strip", "Falzdichtung", "Kanat fitili"]),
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
        "Een glaslat aan de buitenzijde van het raam is niet getekend.",
        "A glazing bead on the outside of the sash is not drawn.",
        "Eine Glasleiste auf der Außenseite des Flügels ist nicht gezeichnet.",
        "Kanadın dış tarafındaki cam çıtası çizilmedi.",
    ]),
    ("note.negge", [
        "Er is geen negge opgegeven; getekend is met 70 mm.",
        "No outer reveal was given; it is drawn with 70 mm.",
        "Keine äußere Leibung angegeben; gezeichnet ist sie mit 70 mm.",
        "Dış pervaz derinliği verilmedi; 70 mm ile çizildi.",
    ]),
    ("side.0", ["Links", "Left", "Links", "Sol"]),
    ("side.1", ["Rechts", "Right", "Rechts", "Sağ"]),
    ("side.2", ["Boven", "Top", "Oben", "Üst"]),
    ("side.3", ["Onder", "Bottom", "Unten", "Alt"]),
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

pub(crate) fn seal_key(seal: SealType) -> &'static str {
    match seal {
        SealType::Compriband => "seal.compriband",
        SealType::Kit => "seal.kit",
        SealType::Pur => "seal.pur",
        SealType::Tape | SealType::Geen => "seal.tape",
    }
}

pub(crate) fn water_key(material: WaterMaterial) -> &'static str {
    match material {
        WaterMaterial::Dpc | WaterMaterial::Geen => "water.dpc",
        WaterMaterial::Epdm => "water.epdm",
        WaterMaterial::Pvc => "water.pvc",
        WaterMaterial::Lood => "water.lood",
        WaterMaterial::Loodvervanger => "water.loodvervanger",
    }
}

pub(crate) fn folie_key(folie: FolieType) -> &'static str {
    match folie {
        FolieType::Dampremmend | FolieType::Geen => "folie.dampremmend",
        FolieType::Dampopen => "folie.dampopen",
        FolieType::Vochtvariabel => "folie.vochtvariabel",
    }
}

pub(crate) fn fixing_key(fixing: Fixing) -> &'static str {
    match fixing {
        Fixing::Geniet => "fixing.geniet",
        Fixing::Gelijmd => "fixing.gelijmd",
        Fixing::Zelfklevend => "fixing.zelfklevend",
        Fixing::Keder => "fixing.keder",
        Fixing::Geklemd => "fixing.geklemd",
        Fixing::Los => "fixing.los",
    }
}

pub(crate) fn delivery_key(delivery: Delivery) -> &'static str {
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
    /// The plaster on the inner leaf, the timber finish on the inside, the
    /// tile under the sill, metal (a lintel, a flashing), mortar and screed,
    /// and concrete or paving.
    Plaster,
    Trim,
    SillBrick,
    Sheet,
    Mortar,
    Floor,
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

/// The number of a part on the sheet: where its circle stands, and the point
/// of the part it belongs to. The two are the same where the circle fits in
/// the part; otherwise a line joins them.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionTag {
    pub n: usize,
    pub at: [f64; 2],
    pub tag: [f64; 2],
}

/// Puts a line in the legend and gives its number.
pub(crate) fn number(text: String, delivery: Option<&'static str>, legend: &mut Vec<SectionLegend>) -> usize {
    let n = legend.len() + 1;
    legend.push(SectionLegend { n, text, delivery, delivery_code: delivery.and_then(delivery_code) });
    n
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
    /// The numbers, spread so that they do not cover each other.
    pub tags: Vec<SectionTag>,
    /// What is missing for a complete drawing: `noWall`, `negge`.
    pub notes: Vec<&'static str>,
    /// x0, y0, x1, y1 on the sheet, with a margin.
    pub bounds: [f64; 4],
}

/// The section of one or more dividers that are made alike.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DividerSection {
    pub title: String,
    pub section: ConnectionSection,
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

/// The waterhol under the nose of a sill: 16 of wood in front, 12 deep, with
/// its slanting flank, back to 67 (the usual 67 × 114 sill of the trade).
const WATERHOL: [[f64; 2]; 4] = [[0.0, 67.0], [12.0, 67.0], [12.0, 20.4], [0.0, 16.0]];

fn without_waterhol(mut points: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    if WATERHOL.iter().all(|p| points.contains(p)) {
        points.retain(|p| !WATERHOL.contains(p));
    }
    points
}

/// The thickness of a steel angle.
const ANGLE: f64 = 6.0;

/// The stop of a member for what comes from the outside is 47 wide.
const OUTSIDE_STOP: f64 = 47.0;
const REBATE_HEIGHT: f64 = 17.0;

/// The member as it is made for a window, a door or glass that comes from the
/// outside: its rebate is on the outside. A sill falls 10 degrees over the
/// whole of that rebate, out over its nose.
fn member_outward(side: usize, width: f64, depth: f64) -> Vec<[f64; 2]> {
    let (stop, floor) = (depth - OUTSIDE_STOP, width - REBATE_HEIGHT);
    let inside = [[width, stop], [width, depth - 3.0], [width - 3.0, depth], [0.0, depth]];
    if side != 3 {
        let mut points = vec![[0.0, 0.0], [floor - 3.0, 0.0], [floor, 3.0], [floor, stop]];
        points.extend(inside);
        return points;
    }
    let nose = mm(floor - 10f64.to_radians().tan() * (stop - 3.0));
    let mut points = vec![[0.0, 0.0], [nose - 3.0, 0.0], [nose, 3.0], [floor, stop]];
    points.extend(inside);
    points.extend(WATERHOL);
    points
}

/// A head and a tussendorpel have a drip groove in the edge that hangs over the
/// outside, so that no water runs in to the rebate.
fn with_drip(mut points: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    let n = points.len();
    let lip = (0..n).find(|&i| {
        let (a, b) = (points[i], points[(i + 1) % n]);
        a[0] > 30.0 && (a[0] - b[0]).abs() < 1e-6 && a[1].min(b[1]) < 6.0 && a[1].max(b[1]) > 24.0
    });
    if let Some(i) = lip {
        let x = points[i][0];
        // in the rebate of what comes from the outside it stays in front of the leaf or the bead
        let from = if points.iter().any(|p| p[0] > x + 1.0) { 4.0 } else { 8.0 };
        let mut groove = [[x, from], [x - 8.0, from + 3.0], [x - 8.0, from + 7.0], [x, from + 10.0]];
        if points[i][1] > points[(i + 1) % n][1] {
            groove.reverse();
        }
        points.splice(i + 1..i + 1, groove);
    }
    points
}

fn wall_profile(points: Vec<[f64; 2]>, kind: RandsponningType, custom: Option<(f64, f64)>) -> Vec<[f64; 2]> {
    if kind == RandsponningType::Vlak {
        return points;
    }
    // the waterhol of a library sill gives way to the wall side that was chosen
    let grooved = points.clone();
    let points = without_waterhol(points);
    let depth = points.iter().map(|p| p[1]).fold(0.0, f64::max);
    let (d, w) = custom.unwrap_or_else(|| match kind {
        RandsponningType::Renovatie => (RENOVATIE_DEPTH, depth - RENOVATIE_LIP),
        _ => (KALK_DEPTH, depth - 2.0 * KALK_EDGE),
    });
    let lip = depth - w;
    let margin = lip / 2.0;
    if !(d > 0.0 && w > 0.0 && lip > 0.0) ||
        points.iter().any(|p| p[0] > 0.0 && p[0] <= d) {
        return grooved;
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
        _ => return grooved,
    };
    let Some(at) = at else { return grooved };
    // a rebate that runs out to the inside takes the corner there with it
    let kept = if kind == RandsponningType::Renovatie { at } else { at + 1 };
    let mut out = points[..kept].to_vec();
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
    fn side_profile(&self, side: usize) -> &crate::profile::ProfileRef {
        match side {
            0 => self.left_profile.as_ref(),
            1 => self.right_profile.as_ref(),
            2 => self.top_profile.as_ref(),
            _ => self.bottom_profile.as_ref().or(self.sill_profile.as_ref()),
        }
        .unwrap_or(&self.profile)
    }

    /// The member of one side: the outline of its profile, or a block of the
    /// frame's size where the profile is not one of the wood profiles.
    pub fn member_outline(&self, side: usize) -> (Vec<[f64; 2]>, Option<String>) {
        let reference = self.side_profile(side);
        if let Some(own) = self.member_profiles.get(&reference.id).filter(|p| p.cross_section.len() > 2) {
            return (own.cross_section.clone(), Some(own.name.clone()));
        }
        if let Some((_, name, points)) = WOOD_SECTIONS.iter().find(|(id, _, _)| *id == reference.id) {
            return (points.to_vec(), Some((*name).to_string()));
        }
        (rect(0.0, 0.0, self.frame_width, self.frame_depth), Some(reference.name.clone()).filter(|n| !n.is_empty()))
    }

    /// The inside stop of the jambs, where they and the sill are the usual
    /// timber of the library: the sill can then also be made stepped.
    pub(crate) fn usual_sill_stop(&self) -> Option<f64> {
        let own = |side: usize| self.member_profiles.contains_key(&self.side_profile(side).id);
        let (jamb, sill) = (self.member_outline(0).0, self.member_outline(3).0);
        if own(0) || own(3) || self.frame_depth < 100.0 || self.frame_width < 60.0 {
            return None;
        }
        match (rebates(&jamb), rebates(&sill)) {
            // measured from the inside: a set may name a jamb of another depth than the frame has
            ((None, Some(rebate)), (None, Some(_))) => Some(self.frame_depth - (depth_of(&jamb) - rebate.shoulder)).filter(|stop| *stop >= 50.0 && self.frame_depth - stop >= 40.0),
            _ => None,
        }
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
            // what comes from the outside needs its rebate there; the library has the other one
            let own = self.member_profiles.contains_key(&self.side_profile(side).id);
            let outline = if let Some(sill) = sash.and_then(|c| c.sill.as_ref()).filter(|_| side == 3) {
                sill.outline.clone()
            } else if !own && depth_of(&outline) >= 100.0 && !self.material.is_profile_system()
                && sash.is_some_and(|c| c.from_outside()) && matches!(rebates(&outline), (None, Some(_))) {
                member_outward(side, outline.iter().map(|p| p[0]).fold(0.0, f64::max), depth_of(&outline))
            } else {
                outline
            };
            let outline = if side == 2 && !own && !self.material.is_profile_system() { with_drip(outline) } else { outline };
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
        let who = |d: Delivery| Some(text(lang, delivery_key(d)));

        let carrier = edge.and_then(|e| e.carrier.as_ref());
        let made = carrier.is_some_and(|c| c.kind.is_made());
        let thickness = carrier.map_or(0.0, |c| c.height);
        let gap = edge.map_or(5.0, |e| e.stelruimte_mm.max(0.0));
        // the opening face of the wall: beyond the carrier and the setting room
        // where the member's wall side is over the stretch the carrier covers
        // a cavity wall that is known, with a carrier of our own or none, is drawn as it is built
        let kind = carrier.map(|c| c.kind);
        // on an old frame that stays, the wall stands round that frame
        let over_old = kind == Some(CarrierKind::BestaandKozijn);
        let angle = kind == Some(CarrierKind::StalenHoek);
        let built = (wall.outer_leaf_mm.unwrap_or(0.0) > 0.0 && wall.inner_leaf_mm.unwrap_or(0.0) > 0.0)
            .then(|| Wall {
                negge: wall.negge_mm.unwrap_or(NEGGE),
                outer: wall.outer_leaf_mm.unwrap_or(0.0),
                cavity: wall.cavity_mm.unwrap_or(0.0),
                insulation: wall.insulation_mm.unwrap_or(0.0),
                inner: wall.inner_leaf_mm.unwrap_or(0.0),
            });
        let at = carrier.map_or(0.0, |c| match &built {
            // the lip of the new frame comes in front of the old one
            Some(_) if over_old => {
                let lip = (0..=(depth as usize)).map(|y| y as f64).find(|y| wall_seat(&outline, *y, depth) > 0.0).unwrap_or(0.0);
                if lip > 0.0 && lip < depth / 2.0 { c.offset_mm.max(lip + gap) } else { c.offset_mm }
            }
            Some(w) => carrier_start(w, c.offset_mm, c.width, gap, depth),
            None => c.offset_mm,
        });
        let seat = carrier.map_or(0.0, |c| wall_seat(&outline, at, at + c.width));
        let reveal = seat - (thickness + gap);

        // ── the wall, as far as it is known ──
        let outer = wall.outer_leaf_mm.unwrap_or(0.0);
        let cavity = wall.cavity_mm.unwrap_or(0.0);
        let insulation = wall.insulation_mm.unwrap_or(0.0);
        let inner = wall.inner_leaf_mm.unwrap_or(0.0);
        let negge = wall.negge_mm.unwrap_or(NEGGE);
        let reach = 70.0;
        let loose = edge.map(|e| e.overig.as_slice()).unwrap_or(&[]);
        let joint = built.map(|w| Joint {
            side,
            lang,
            wall: w,
            depth: if over_old { at + carrier.map_or(0.0, |c| c.width) } else { depth },
            step: assembly.map_or(width, |a| a.step),
            rest: if over_old { 0.0 } else { wall_seat(&outline, 28.0, 40.0) },
            door: sash.is_some_and(|c| c.door),
            start: if angle { (depth - 45.0).max(20.0) } else if carrier.is_some() && !over_old { at } else { (w.inner_at() - w.insulation.min(w.cavity)).clamp(20.0, (depth - 20.0).max(20.0)) },
            end: if angle { wall.outer_leaf_mm.unwrap_or(0.0) - wall.negge_mm.unwrap_or(NEGGE) + wall.cavity_mm.unwrap_or(0.0) } else { carrier.map_or(0.0, |c| at + c.width) },
            thickness: if over_old { 0.0 } else if angle { ANGLE } else { (thickness - seat).max(0.0) } + loose.iter().filter(|l| l.kind != LatKind::Aftimmerlat).map(|l| l.height).fold(0.0, f64::max),
            gap,
            under_old: if over_old { at } else { 0.0 },
            own_trim: loose.iter().any(|l| l.kind == LatKind::Aftimmerlat),
        });
        if let Some(joint) = &joint {
            let parts = edge.map(|e| e.parts.as_slice()).unwrap_or(&[]);
            joint.draw_wall(parts, who(supply.waterslag), &mut Sheet { shapes: &mut shapes, legend: &mut legend });
            if over_old {
                for p in shapes.iter_mut().flat_map(|s| s.points.iter_mut()) {
                    p[0] += seat - thickness;
                }
            }
            if wall.negge_mm.is_none() {
                notes.push("negge");
            }
        } else if outer > 0.0 || cavity > 0.0 || inner > 0.0 {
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
                let (kind, label) = if piece.part == Part::WeatherBar {
                    (ShapeKind::Bead, Some(text(lang, "leg.weatherBar").to_string()))
                } else if piece.part == Part::Gasket {
                    (ShapeKind::Seal, Some(text(lang, "leg.gasket").to_string()))
                } else if piece.part == Part::Leaf && !leaf_named {
                    leaf_named = true;
                    (ShapeKind::Sash, Some(format!("{} {}", text(lang, "leg.door"), size(DOOR_THICKNESS))))
                } else if piece.part == Part::Leaf {
                    (ShapeKind::Sash, None)
                } else if !named {
                    named = true;
                    (ShapeKind::Threshold, Some(format!("{} {}", text(lang, "leg.threshold"), a.name)))
                } else {
                    (ShapeKind::Threshold, None)
                };
                let delivery = (kind == ShapeKind::Threshold).then(|| who(supply.waterslag)).flatten();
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
        let stepped = sash.and_then(|c| c.sill.as_ref()).filter(|_| side == 3 && !threshold_on);
        let mut sash_notes = false;
        let mut sash_shapes: Vec<(SectionShape, String, Option<&'static str>)> = Vec::new();
        if let (Some(cell), Some(((_, lip), thick, face))) = (sash, &slide) {
            use crate::kozijn::{SASH_WINDOW_INNER_STOP_MM as INNER, SASH_WINDOW_PARTING_MM as PARTING};
            let (thick, face, lip) = (*thick, *face, *lip);
            let jamb = self.frame_width - SLIDE_STOP;
            // 2 mm of play between the sash and the face it slides along
            let (x0, x1) = (jamb + 2.0, jamb + 2.0 + face);
            let glass = (if cell.glass_mm > 0.0 { cell.glass_mm } else { 24.0 }).min((thick - 12.0).max(4.0));
            let unit = SashCell { panes: Vec::new(), ..cell.clone() };
            let mut sash_at = |y0: f64, key: &str| {
                sash_shapes.push((
                    SectionShape { kind: ShapeKind::Sash, n: None, line: false, dash: None, points: rect(x0, y0 + 0.5, x1, y0 + thick - 0.5) },
                    format!("{} {} × {}", text(lang, key), size(thick), size(face)),
                    None,
                ));
                let v = y0 + (thick - glass) / 2.0;
                let first = sash_shapes.len();
                sash_shapes.push((SectionShape { kind: ShapeKind::Cavity, n: None, line: false, dash: None, points: rect(x1 - 15.0, v, x1, v + glass) }, String::new(), None));
                glass_unit(if glass < cell.glass_mm { &unit } else { cell }, glass, lang, x1 - 11.0, x1 + 60.0, v, &mut sash_shapes);
                if key != "leg.upperSash" {
                    sash_shapes[first..].iter_mut().for_each(|s| s.1.clear());
                }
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
            // behind the stop of the sill, if it has one there
            let y0 = (depth - INNER - thick).max(rebates(&member_outline).1.map_or(0.0, |r| r.shoulder + 1.0));
            let y1 = y0 + thick;
            match floor_under(&member_outline, y0, y1).or_else(|| Some(mm(rightmost_at(&member_outline, (y0 + y1) / 2.0))).filter(|v| v.is_finite())) {
                Some(floor) if y0 > 0.0 => {
                    // clear of the sill, on its draught strip
                    let x0 = floor + 4.0;
                    let mid = (y0 + y1) / 2.0;
                    sash_shapes.push((SectionShape { kind: ShapeKind::Seal, n: None, line: false, dash: None, points: rect(rightmost_at(&member_outline, mid).min(floor), mid - 5.0, x0, mid + 5.0) }, text(lang, "leg.gasket").to_string(), None));
                    sash_shapes.push((
                        SectionShape { kind: ShapeKind::Sash, n: None, line: false, dash: None, points: rect(x0, y0 + 0.5, x0 + face, y1 - 0.5) },
                        format!("{} {} × {}", text(lang, "leg.lowerSash"), size(thick), size(face)),
                        None,
                    ));
                    let glass = (if cell.glass_mm > 0.0 { cell.glass_mm } else { 24.0 }).min((thick - 12.0).max(4.0));
                    let v = y0 + (thick - glass) / 2.0;
                    let unit = SashCell { panes: if glass < cell.glass_mm { Vec::new() } else { cell.panes.clone() }, ..cell.clone() };
                    sash_shapes.push((SectionShape { kind: ShapeKind::Cavity, n: None, line: false, dash: None, points: rect(x0 + face - 15.0, v, x0 + face, v + glass) }, String::new(), None));
                    glass_unit(&unit, glass, lang, x0 + face - 11.0, x0 + face + 60.0, v, &mut sash_shapes);
                    let stop = floor_under(&member_outline, y1, depth - 0.5).unwrap_or(floor);
                    sash_shapes.push((
                        SectionShape { kind: ShapeKind::Lat, n: None, line: false, dash: None, points: rect(stop, y1, stop + SLIDE_STOP, depth) },
                        format!("{} {} × {}", text(lang, "leg.innerStop"), size(INNER), size(SLIDE_STOP)),
                        None,
                    ));
                }
                _ => notes.push("noRebate"),
            }
        } else if let Some(cell) = sash.filter(|c| c.fixed) {
            self.fixed_glass(side, lang, &member_outline, cell, &mut sash_shapes, &mut notes);
        } else if let Some(cell) = sash.filter(|_| assembly.is_none() && sash.is_some_and(|c| c.stacked.is_none())) {
            let raam = &self.aansluiting.raam;
            let (outside_rebate, inside_rebate) = rebates(&member_outline);
            let pick = if let (Some(sill), true) = (stepped, cell.outward != Some(true)) {
                // on the flat of the sill, against the profile in line with the stop of the jambs
                Some((Rebate { floor: width, shoulder: sill.jamb_stop }, false))
            } else if threshold_bi {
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
                    // and so has a window: the part that laps over the stop is then on its outside
                    let mirrored = !from_outside;
                    // how far that step lies behind the outside face
                    let lap = match (cell.door, from_outside) { (true, true) => 38.0, (true, false) => thick - 38.0, (false, true) => 40.0, (false, false) => thick - 40.0 };
                    let y0 = if from_outside {
                        let y0 = if cell.door { raam.door_behind_outside_mm } else { raam.behind_outside_mm };
                        // in a deep frame it still stands at the stop, not at the outside face
                        if !threshold_on && rebate.shoulder - (y0 + lap) > 15.0 { rebate.shoulder - 5.0 - lap } else { y0 }
                    } else if cell.door {
                        depth - raam.door_inside_recess_mm - thick
                    } else {
                        (depth - raam.inside_recess_mm - thick).min(rebate.shoulder + 5.0 - lap).max(rebate.shoulder + 1.0 - lap)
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
                    // the head of the sash is the section of its stile; the sill has a fall of its own
                    let sash_pieces = |x0: f64| -> Vec<Vec<[f64; 2]>> {
                        let drafted = |p: &[f64; 2]| p[0] < 4.0 && if mirrored { p[1] <= thick - 30.0 } else { p[1] >= 30.0 };
                        let adjust = |p: &[f64; 2]| [x0 + if drafted(p) { p[0] + draft } else { p[0] }, y0 + p[1]];
                        if cell.door {
                            vec![door_edge.iter().map(adjust).collect()]
                        } else if mirrored {
                            vec![SASH_INWARD.iter().map(adjust).collect()]
                        } else if side == 3 {
                            vec![SASH_SILL.iter().map(adjust).collect()]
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
                    } else if stepped.is_some() && mirrored {
                        width + crate::timber_sill::SASH_CLEAR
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
                    // the draught strip between the step of the leaf and the stop
                    let step = y0 + lap;
                    let (from, to) = (step.min(rebate.shoulder), step.max(rebate.shoulder));
                    let strip = if threshold_bi { rect(38.7, y0 + 30.0, x0, y0 + 42.0) } else if stepped.is_some() && mirrored { rect(x0 + 4.0, from, width + 16.0, to) } else { rect(x0 + 4.0, from, x0 + 13.0, to) };
                    if threshold_bi || (to - from > 1.0 && to - from < 12.0 && (x0 + 13.0 <= width + 1.0 || (stepped.is_some() && mirrored))) {
                        sash_shapes.push((SectionShape { kind: ShapeKind::Seal, n: None, line: false, dash: None, points: strip }, text(lang, "leg.gasket").to_string(), None));
                    }
                    // the weather bar over the fall of the sill, at the foot of what opens inward
                    if stepped.is_some() && mirrored {
                        // the rubber on the high side of the gutter, against the outside of the sash
                        let front = rebate.shoulder - 14.0;
                        if y0 > front + 0.5 {
                            sash_shapes.push((SectionShape { kind: ShapeKind::Seal, n: None, line: false, dash: None, points: rect(width + 23.0, front, width + 29.0, y0) }, String::new(), None));
                        }
                    }
                    if side == 3 && mirrored && stepped.is_none() {
                        let low = if threshold_bi { rightmost_at(&member_outline, y0 - 1.0) + 9.0 } else { x0 + if cell.door { 20.0 } else { 21.0 } };
                        if y0 > 28.0 && low > rightmost_at(&member_outline, y0 - 26.0) + 4.0 {
                            let bar = [[0.0, 0.0], [46.0, 0.0], [42.0, 5.0], [16.0, 24.0], [10.0, 26.0], [0.0, 26.0], [0.0, 20.0], [4.0, 18.0], [4.0, 14.0], [0.0, 12.0]];
                            let points = bar.iter().map(|[u, v]| [low + u, y0 - v]).collect();
                            sash_shapes.push((SectionShape { kind: ShapeKind::Bead, n: None, line: false, dash: None, points }, text(lang, "leg.weatherBar").to_string(), None));
                        }
                    }
                    if !cell.door {
                    // the glass stands 4 from the floor of the pocket, the bead 3 beyond it
                    let glass = if cell.glass_mm > 0.0 { cell.glass_mm } else { 23.8 };
                    let glass_v0 = POCKET_V0 + 4.0;
                    glass_unit(cell, glass, lang, x0 + GLASS_U0, x0 + GLASS_U1, y0 + glass_v0, &mut sash_shapes);
                    // the sealant between the glass, the wood in front of it and the bead
                    for (v0, v1) in [(POCKET_V0, glass_v0), (glass_v0 + glass, glass_v0 + glass + 3.0)] {
                        if v0 < glass_v0 || cell.bead_inside {
                            sash_shapes.push((SectionShape { kind: ShapeKind::Seal, n: None, line: false, dash: None, points: rect(x0 + 70.0, y0 + v0, x0 + 77.0, y0 + v1) }, String::new(), None));
                        }
                    }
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
        for part in stepped.iter().flat_map(|sill| sill.parts.iter()) {
            let sill = stepped.unwrap();
            let (key, more) = match part.kind {
                SillPartKind::Glazing => ("leg.glazingProfile", format!(", {} {}", text(lang, "leg.setBack"), size(sill.shoulder - sill.jamb_stop))),
                SillPartKind::Stop => ("leg.stopProfile", format!(", {} {}", text(lang, "leg.setBack"), size(sill.shoulder - sill.jamb_stop))),
                SillPartKind::OutsideBead => ("leg.outsideBeadProfile", String::new()),
                SillPartKind::Cover => ("leg.sillCover", format!(", {} {}", text(lang, "leg.rebateWidth"), size(sill.shoulder))),
            };
            sash_shapes.push((SectionShape { kind: ShapeKind::Sheet, n: None, line: false, dash: None, points: part.outline.clone() }, format!("{}{more}", text(lang, key)), None));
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
        if let Some(c) = carrier {
            let label = c.profile.as_ref().map(|p| format!(", {}", p.name)).unwrap_or_default();
            let material = if c.material.is_empty() || !made { String::new() } else { format!(" {}", c.material) };
            let described = format!("{} {} × {}{material}{label}", text(lang, carrier_key(c.kind)), size(c.height), size(c.width));
            let (kind, delivery, dash) = if made {
                (ShapeKind::Carrier, who(supply.drager), None)
            } else {
                let steel = angle && joint.is_some();
                (if steel { ShapeKind::Sheet } else { ShapeKind::Existing }, Some(text(lang, "delivery.derden")), if steel { None } else { Some((3, 2)) })
            };
            let n = number(described, delivery, &mut legend);
            shapes.push(SectionShape { kind, n: Some(n), line: false, dash, points: match &joint {
                // a leg along the frame and a leg on the face of the inner leaf
                Some(j) if angle => {
                    let i0 = j.end;
                    vec![[-ANGLE, j.start], [0.0, j.start], [0.0, i0], [-c.width, i0], [-c.width, i0 - ANGLE], [-ANGLE, i0 - ANGLE]]
                }
                _ => rect(seat - thickness, at, seat, at + c.width),
            } });
        }
        for lat in loose {
            let material = if lat.material.is_empty() { String::new() } else { format!(" {}", lat.material) };
            let n = number(format!("{} {} × {}{material}", text(lang, lat_key(lat.kind)), size(lat.height), size(lat.width)), who(supply.drager), &mut legend);
            let from = joint.as_ref().map_or(lat.offset_mm, |j| if lat.offset_mm < j.wall.outer_end() { j.start } else { lat.offset_mm });
            // the trim is on the inside, against the frame; the others lie on the carrier
            let points = if joint.is_some() && lat.kind == LatKind::Aftimmerlat {
                rect(0.0, depth, lat.height, depth + lat.width)
            } else {
                rect(seat - thickness - lat.height, from, seat - thickness, from + lat.width)
            };
            shapes.push(SectionShape { kind: ShapeKind::Lat, n: Some(n), line: false, dash: None, points });
        }
        let base = seat - thickness - loose.iter().map(|l| l.height).fold(0.0, f64::max);

        // ── the seal in each plane of the joint ──
        if let (Some(_), Some(e), true) = (&joint, edge, over_old) {
            // between the new frame and the old one, over the joint on the inside, and in front of the old one
            let end = at + carrier.map_or(0.0, |c| c.width);
            let mut sheet = Sheet { shapes: &mut shapes, legend: &mut legend };
            let mid = (at + depth) / 2.0;
            for (plane, seal, points) in [
                ("buiten", e.seals.buiten, if at > 0.0 { rect(1.0, at - gap, 11.0, at) } else { rect(seat - 5.0, 0.0, seat, 12.0) }),
                ("midden", e.seals.midden, rect(seat - 4.0, mid - 6.0, seat, mid + 6.0)),
                ("binnen", e.seals.binnen, rect(seat - 4.0, depth - 13.0, seat, depth - 1.0)),
            ] {
                if seal != SealType::Geen {
                    sheet.part(ShapeKind::Seal, points, Some(format!("{} {}", text(lang, seal_key(seal)), text(lang, &format!("plane.{plane}")))), who(supply.afdichting));
                }
            }
            if e.water.material != WaterMaterial::Geen {
                let strip = if e.water.width_mm > 0.0 { e.water.width_mm } else { 150.0 };
                sheet.line(ShapeKind::Water, vec![[seat - 0.5, at + 25.0], [seat - 0.5, at - 1.5], [seat - thickness, at - 1.5]], None,
                    format!("{} {} mm, {}", text(lang, water_key(e.water.material)), size(strip), text(lang, fixing_key(e.water.fixing))),
                    who(if e.water.material == WaterMaterial::Lood { supply.lood } else { supply.folie }));
            }
            if e.folie_binnen != FolieType::Geen {
                sheet.line(ShapeKind::Folie, vec![[seat + 12.0, depth + 1.0], [seat + 1.0, depth + 1.0], [seat + 1.0, end + 1.0], [seat - thickness + 23.0, end + 1.0]],
                    if e.folie_binnen == FolieType::Dampremmend { None } else { Some((1, 2)) },
                    format!("{} {}, {}", text(lang, "leg.folie"), text(lang, folie_key(e.folie_binnen)), text(lang, "plane.binnen")), who(supply.folie));
            }
        } else if let (Some(joint), Some(e)) = (&joint, edge) {
            joint.draw_joint(e, supply, &mut Sheet { shapes: &mut shapes, legend: &mut legend });
        } else if let Some(e) = edge {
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
        let tags = crate::connection_tags::place(&shapes);
        let all: Vec<[f64; 2]> = shapes.iter().flat_map(|s| s.points.iter().copied()).chain(tags.iter().map(|t| t.tag)).collect();
        let min = |i: usize| all.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min) - 12.0;
        let max = |i: usize| all.iter().map(|p| p[i]).fold(f64::NEG_INFINITY, f64::max) + 12.0;
        ConnectionSection { side, shapes, legend, tags, notes, bounds: [min(0), min(1), max(0), max(1)] }
    }

    /// Glass in the frame itself: the unit against the stop, on sealant, with
    /// its bead on the side it was put in from. An outside bead on a sill falls
    /// outward and hangs over the nose.
    fn fixed_glass(&self, side: usize, lang: Lang, member: &[[f64; 2]], cell: &SashCell, out: &mut Vec<SashShape>, notes: &mut Vec<&'static str>) {
        let mut width = member.iter().map(|p| p[0]).fold(0.0, f64::max);
        let mut glass = if cell.glass_mm > 0.0 { cell.glass_mm } else { 24.0 };
        let (outside, inside) = rebates(member);
        let stepped = cell.sill.as_ref().filter(|_| side == 3);
        let (from_outside, stop) = match (cell.bead_inside, outside, inside) {
            // on the flat of the sill the bead stands on top of it, as high as the rebate of the jambs
            (true, ..) if stepped.is_some() => {
                width += REBATE_HEIGHT;
                (false, stepped.map_or(0.0, |s| s.jamb_stop))
            }
            (true, _, Some(r)) => (false, r.shoulder),
            (false, Some(r), _) => (true, r.shoulder),
            // a sill that falls over its whole depth: the glass stands where the jamb has it
            (true, Some(r), None) if side == 3 => match rebates(&self.member_outline(0).0).1 {
                Some(jamb) if jamb.shoulder + glass + 7.0 < r.shoulder => (false, jamb.shoulder),
                _ => (true, r.shoulder),
            },
            _ => {
                notes.push("noRebate");
                return;
            }
        };
        // the edge of a panel is as thick as leaves room for a bead
        if let Some(board) = cell.board {
            glass = board.min(if from_outside { stop - 25.0 } else { depth_of(member) - stop - 22.0 }.max(12.0));
        }
        let y = if from_outside { stop - 4.0 - glass } else { stop + 4.0 };
        // the bead goes to the end of the rebate, 20 at most
        let (b0, b1) = if from_outside {
            ((y - 3.0 - 20.0).max(3.0), y - 3.0)
        } else {
            let end = outside.filter(|_| inside.is_none() && stepped.is_none()).map_or(depth_of(member) - 1.0, |r| r.shoulder);
            (y + glass + 3.0, (y + glass + 23.0).min(end).max(y + glass + 11.0))
        };
        // beside the edges that are taken off the inside of the flat, the bead still stands on the flat
        let floor = |at: f64| if stepped.is_some() && !from_outside { width - REBATE_HEIGHT } else { Some(rightmost_at(member, at)).filter(|v| v.is_finite()).unwrap_or(0.0) };
        let base = floor(y + 0.1).max(floor(y + glass - 0.1));
        if let Some(board) = cell.board {
            let (x0, x1, field, skin) = (base + 5.0, base + 65.0, width + 4.0, 5.0_f64.min(glass / 4.0));
            let mut layer = |kind, points, label: String| out.push((SectionShape { kind, n: None, line: false, dash: None, points }, label, None));
            let deep = if from_outside { glass } else { board.max(glass) };
            layer(ShapeKind::Insulation, vec![[x0, y + skin], [x1, y + skin], [x1, y + deep - skin], [field, y + deep - skin], [field, y + glass - skin], [x0, y + glass - skin]], format!("{} {}", text(lang, "leg.panel"), size(board)));
            layer(ShapeKind::Sash, rect(x0, y, x1, y + skin), String::new());
            layer(ShapeKind::Sash, vec![[x0, y + glass - skin], [field, y + glass - skin], [field, y + deep - skin], [x1, y + deep - skin], [x1, y + deep], [field - skin, y + deep], [field - skin, y + glass], [x0, y + glass]], String::new());
        } else {
            glass_unit(cell, glass, lang, base + 5.0, base + 65.0, y, out);
        }
        let mut seal = |x0: f64, y0: f64, x1: f64, y1: f64| {
            out.push((SectionShape { kind: ShapeKind::Seal, n: None, line: false, dash: None, points: rect(x0, y0, x1, y1) }, String::new(), None));
        };
        let (s0, s1) = if from_outside { (y - 3.0, y + glass + 4.0) } else { (y - 4.0, y + glass + 3.0) };
        seal(width - 8.0, s0, width - 1.0, y);
        seal(width - 8.0, y + glass, width - 1.0, s1);
        if stepped.is_some() && from_outside {
            return;
        }
        let fall = 10f64.to_radians().tan();
        let points = if side == 3 && from_outside {
            // over the fall, clear of it, with a drip in front of the nose
            let nose = -10.0;
            let top = |v: f64| width - 1.0 - fall * (b1 - v);
            let low = |v: f64| floor(v.max(3.5)) + 5.0 - if v < 3.5 { fall * (3.5 - v) } else { 0.0 };
            vec![[top(b1), b1], [low(b1 - 0.5), b1], [low(1.0), -3.0], [low(1.0) - 9.0, -4.0], [low(1.0) - 9.0, nose], [top(nose) - 3.0, nose], [top(nose), nose + 4.0]]
        } else if from_outside {
            vec![[floor(b0), b0], [width - 4.0, b0], [width, b0 + 4.0], [width, b1], [floor(b1), b1]]
        } else {
            vec![[floor(b0), b0], [width, b0], [width, b1 - 4.0], [width - 4.0, b1], [floor(b1 - 0.5), b1]]
        };
        out.push((
            SectionShape { kind: ShapeKind::Bead, n: None, line: false, dash: None, points },
            format!("{} {} × {}", text(lang, "leg.bead"), size(if side == 3 && from_outside { b1 + 10.0 } else { b1 - b0 }), size(REBATE_HEIGHT.min(width - floor(b1 - 0.5)))),
            None,
        ));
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
    text(lang, &format!("side.{}", side.min(3)))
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
/// The same stile for a window that opens inward: its edge the other way round
/// across the thickness, so that the outside laps over the stop of the frame.
/// The glass still goes in from the inside.
const SASH_INWARD: [[f64; 2]; 15] = [
    [61.0, 54.0], [59.0, 56.0], [2.0, 56.0], [0.0, 53.8], [1.9, 17.8], [3.9, 16.0], [25.0, 16.0], [25.0, 11.0], [19.0, 11.0],
    [19.0, 2.0], [21.0, 0.0], [72.6, 0.0], [75.5, 2.5], [78.0, 13.0], [61.0, 13.0],
];
/// The sill of the sash (C-101, ONDERDORPEL): the same outline as the stile,
/// with the notch of the drip at its wall side. The two saw cuts along the fall
/// that the drawing has are left out: the rail is one piece.
const SASH_SILL: &[[f64; 2]] = &[
    [59.0, 56.0], [61.0, 54.0], [61.0, 13.0], [78.0, 13.0], [75.4, 2.2], [72.5, 0.0], [2.0, 0.0], [0.0, 2.1], [0.3, 7.0],
    [6.2, 8.5], [6.2, 14.8], [0.7, 14.8], [1.9, 38.1], [3.9, 40.0], [25.0, 40.0], [25.0, 45.0], [19.0, 45.0], [19.0, 54.0],
    [21.0, 56.0],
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
    /// Glass in the frame itself: no sash.
    pub fixed: bool,
    pub glass_mm: f64,
    /// The thickness of the panes, outermost first; empty where it is not known.
    pub panes: Vec<f64>,
    pub bead_v: f64,
    pub bead_u: f64,
    pub bead_inside: bool,
    /// Opens outward (`Some(true)`), inward, or it is not said.
    pub outward: Option<bool>,
    /// A panel in place of the glass, this thick.
    pub board: Option<f64>,
    /// A door leaf and not a window: its edge only, no glass.
    pub door: bool,
    /// A verticaal schuifraam: the thickness and the face width of its two
    /// sashes, which stand one behind the other in the jamb.
    pub stacked: Option<(f64, f64)>,
    /// The stepped sill under it, with the profiles of this cell alone.
    pub sill: Option<TimberSill>,
}

impl SashCell {
    /// Goes into the frame from the outside: an outward opening leaf, or glass with its bead there.
    fn from_outside(&self) -> bool {
        self.stacked.is_none() && if self.fixed { !self.bead_inside } else { self.outward == Some(true) }
    }
}

type SashShape = (SectionShape, String, Option<&'static str>);

/// The panes of a glass unit from `y` inward, with the spacers between them.
fn glass_unit(cell: &SashCell, glass: f64, lang: Lang, x0: f64, x1: f64, y: f64, out: &mut Vec<SashShape>) {
    let mut panes = match cell.panes.as_slice() {
        [] => vec![5.0, 4.0],
        [one] => vec![*one, 4.0],
        more => more.to_vec(),
    };
    if panes.iter().sum::<f64>() >= glass {
        panes = vec![(glass / 3.0).min(4.0); 2];
    }
    let cavity = (glass - panes.iter().sum::<f64>()) / (panes.len() - 1) as f64;
    let gap = size((cavity * 10.0).round() / 10.0);
    let name = panes.iter().map(|p| size(*p)).collect::<Vec<_>>().join(&format!("-{gap}-"));
    let mut at = y;
    for (index, pane) in panes.iter().enumerate() {
        let label = if index == 0 { format!("{} {name} ({} mm)", text(lang, "leg.glass"), size(glass)) } else { String::new() };
        out.push((SectionShape { kind: ShapeKind::Glass, n: None, line: false, dash: None, points: rect(x0, at, x1, at + pane) }, label, None));
        at += pane;
        if index + 1 < panes.len() {
            out.push((SectionShape { kind: ShapeKind::Seal, n: None, line: false, dash: None, points: rect(x0, at, x0 + 9.0, at + cavity) }, String::new(), None));
            at += cavity;
        }
    }
}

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

fn depth_of(points: &[[f64; 2]]) -> f64 {
    points.iter().map(|p| p[1]).fold(0.0, f64::max)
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

/// The part of a member's outline that is not its wall side, from the outside
/// face to the inside face.
fn daylight(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let depth = depth_of(points);
    let nearest = |to: f64| (0..points.len()).min_by(|a, b| (points[*a][0] + (points[*a][1] - to).abs()).total_cmp(&(points[*b][0] + (points[*b][1] - to).abs()))).unwrap_or(0);
    let (from, to) = (nearest(0.0), nearest(depth));
    let walk = |step: usize| {
        let mut out = vec![points[from]];
        let mut i = from;
        while i != to && out.len() <= points.len() {
            i = (i + step) % points.len();
            out.push(points[i]);
        }
        out
    };
    let high = |p: &[[f64; 2]]| p.iter().map(|q| q[0]).fold(0.0, f64::max);
    let (one, other) = (walk(1), walk(points.len() - 1));
    let mut contour = if high(&one) >= high(&other) { one } else { other };
    contour.retain(|p| p[0] > 1e-6);
    contour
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
            floor = rightmost(y);
            y += step;
        }
        // measured 3 off the shoulder, which may have its edge taken off
        floor = floor.min(rightmost((y - 6.0 * step).clamp(0.01, depth - 0.01)));
        // a rebate ends in a shoulder; the fall of a sill or a rounded edge that runs up to the full
        // width does not
        (floor.is_finite() && width - floor > 4.0).then(|| {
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
        let geometry = crate::geometry::compute_2d_geometry(self);
        self.sash_among(&geometry, side, |_| true, geometry.timber_sill.as_ref())
    }

    /// The same among the cells that `near` lets through: those along a divider.
    fn sash_among(&self, geometry: &crate::geometry::KozijnGeometry2D, side: usize, near: impl Fn(&crate::geometry::CellRect) -> bool, sill: Option<&TimberSill>) -> Option<SashCell> {
        use crate::kozijn::PanelType;
        use crate::layout::Vakvulling;
        let rects: Vec<_> = geometry.cell_rects.iter().filter(|c| near(c)).collect();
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
        let outermost = rects.iter().map(|c| edge(c)).fold(f64::INFINITY, f64::min);
        let beside = |fits: fn(&PanelType) -> bool| rects.iter().copied().find(|cr| edge(cr) <= outermost + 1.0 && cell_of(cr.cell_index).is_some_and(|c| fits(&c.panel_type)));
        let cr = beside(|t| matches!(t, PanelType::Turn | PanelType::TurnTilt | PanelType::TopHung | PanelType::BottomHung | PanelType::Door | PanelType::SashWindow))
            .or_else(|| beside(|t| *t == PanelType::FixedGlass))
            .or_else(|| beside(|t| *t == PanelType::Panel))?;
        let cell = cell_of(cr.cell_index)?;
        let usual = |v: f64, fallback: f64| if v > 0.0 { v } else { fallback };
        let bead = cell.glaslat.as_ref();
        Some(SashCell {
            fixed: matches!(cell.panel_type, PanelType::FixedGlass | PanelType::Panel),
            board: (cell.panel_type == PanelType::Panel).then(|| cell.panel_filling.as_ref().map_or(40.0, |f| f.thickness_mm)).map(|t| if t > 0.0 { t } else { 40.0 }),
            glass_mm: cell.glazing.thickness_mm,
            panes: cell.glazing.panes.iter().map(|p| p.thickness_mm).collect(),
            bead_v: usual(bead.map_or(0.0, |b| b.width_mm), BEAD_V),
            bead_u: usual(bead.map_or(0.0, |b| b.height_mm), BEAD_U),
            bead_inside: match &cr.vulling {
                Some(Vakvulling::Glas { glaslat: Some(at), .. } | Vakvulling::Raam { glaslat: Some(at), .. } | Vakvulling::Deur { glaslat: Some(at), .. }) => at != "buiten",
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
                // as the leaf itself is fitted
                _ if cell.panel_type == PanelType::TopHung => Some(true),
                _ => None,
            },
            sill: sill.map(|s| TimberSill {
                parts: s.parts.iter().filter(|p| p.cell_index == cr.cell_index).cloned().collect(),
                ..s.clone()
            }),
        })
    }

    /// The vakken on either side of a divider, by two that lie opposite each
    /// other: above and below a tussendorpel, left and right of a tussenstijl.
    fn beside_divider(geometry: &crate::geometry::KozijnGeometry2D, vertical: bool, index: usize) -> Vec<[Option<usize>; 2]> {
        let Some(rect) = (if vertical { geometry.v_dividers.get(index) } else { geometry.h_dividers.get(index) }) else { return Vec::new() };
        let (across, along) = if vertical { (0, 1) } else { (1, 0) };
        let span = |r: &crate::geometry::Rect2D, axis: usize| if axis == 0 { [r.x, r.x + r.width] } else { [r.y, r.y + r.height] };
        let overlap = |a: [f64; 2], b: [f64; 2]| a[0] < b[1] - 1e-3 && a[1] > b[0] + 1e-3;
        let touching = |before: bool| -> Vec<_> {
            let d = span(rect, across);
            geometry.cell_rects.iter().filter(|c| {
                let own = span(&c.rect, across);
                (if before { own[1] - d[0] } else { own[0] - d[1] }).abs() < 1e-3 && overlap(span(&c.rect, along), span(rect, along))
            }).map(|c| (c.cell_index, span(&c.rect, along))).collect()
        };
        let (first, second) = (touching(true), touching(false));
        let opposite = |a: &(usize, [f64; 2]), all: &[(usize, [f64; 2])]| all.iter().filter(|b| overlap(a.1, b.1)).map(|b| b.0).collect::<Vec<_>>();
        let mut pairs = Vec::new();
        for a in &first {
            let met = opposite(a, &second);
            if met.is_empty() {
                pairs.push([Some(a.0), None]);
            }
            pairs.extend(met.into_iter().map(|b| [Some(a.0), Some(b)]));
        }
        pairs.extend(second.iter().filter(|b| opposite(b, &first).is_empty()).map(|b| [None, Some(b.0)]));
        pairs
    }

    /// The section through a tussendorpel, or through a tussenstijl where
    /// `vertical`: the divider in one piece with the two vakken that `beside` names.
    fn divider_section_in(&self, geometry: &crate::geometry::KozijnGeometry2D, vertical: bool, index: usize, beside: [Option<usize>; 2], lang: Lang) -> Option<ConnectionSection> {
        let rect = if vertical { geometry.v_dividers.get(index) } else { geometry.h_dividers.get(index) }?.clone();
        if self.frame.material.is_profile_system() {
            return None;
        }
        // an arched, bent or drawn divider has no single section
        if (!vertical && index == 0 && geometry.inner_arch.is_some()) || !geometry.mullion_lines.is_empty() {
            return None;
        }
        let rail = geometry.timber_rails.iter().find(|r| !vertical && r.index == index).map(|r| &r.section);
        let mut frame = self.frame.clone();
        frame.edges = Vec::new();
        frame.aansluiting.wall = Default::default();
        frame.aansluiting.threshold = Threshold::Geen;
        let thick = if vertical { rect.width } else { rect.height };
        // over a tussendorpel the light stands as on a sill, under it as at a head; a tussenstijl is two jambs
        let sides = if vertical { [1, 0] } else { [3, 2] };
        let mut shapes: Vec<SectionShape> = Vec::new();
        let mut legend: Vec<SectionLegend> = Vec::new();
        let mut contours = Vec::new();
        let mut notes: Vec<&'static str> = Vec::new();
        let own = |axis: usize, p: [f64; 2]| if axis < 2 { p } else { [p[1], p[0]] };
        for (side, before) in sides.into_iter().zip([true, false]) {
            let sash = if self.frame.aansluiting.raam.show { self.sash_among(geometry, side, |c| Some(c.cell_index) == beside[usize::from(!before)], rail.filter(|_| side == 3)) } else { None };
            let mut half = frame.connection_section_with(side, lang, sash.as_ref());
            // across the divider: away from the first light, so that this half ends where the divider does
            let sign = if before { -1.0 } else { 1.0 };
            let member = half.shapes.iter().find(|s| s.kind == ShapeKind::Frame)?.points.clone();
            let reach = member.iter().map(|p| own(side, *p)[0] * sign).fold(0.0, f64::max);
            let shift = if before { reach } else { thick - reach };
            let place = |p: [f64; 2]| {
                let mut q = own(side, p);
                q[0] += shift;
                own(side, q).map(mm)
            };
            let mut contour = daylight(&member.iter().map(|p| { let q = own(side, *p); [q[0] * sign, q[1]] }).collect::<Vec<_>>());
            for p in &mut contour {
                *p = place(own(side, [p[0] * sign, p[1]]));
            }
            contours.push(contour);
            notes.extend(half.notes.iter().filter(|n| **n != "noWall"));
            let mut renumbered = std::collections::HashMap::new();
            for l in half.legend.iter().filter(|l| !half.shapes.iter().any(|s| s.kind == ShapeKind::Frame && s.n == Some(l.n))) {
                let at = legend.iter().position(|have| have.text == l.text && have.delivery == l.delivery).unwrap_or_else(|| {
                    legend.push(SectionLegend { n: legend.len() + 2, ..l.clone() });
                    legend.len() - 1
                });
                renumbered.insert(l.n, at + 2);
            }
            for shape in &mut half.shapes {
                shape.points = shape.points.iter().map(|p| place(*p)).collect();
                shape.n = shape.n.and_then(|n| renumbered.get(&n).copied());
            }
            shapes.extend(half.shapes.into_iter().filter(|s| s.kind != ShapeKind::Frame));
        }
        let second = contours.pop()?;
        let mut points = contours.pop()?;
        points.extend(second.into_iter().rev());
        let depth = own(sides[0], *points.iter().max_by(|a, b| own(sides[0], **a)[1].total_cmp(&own(sides[0], **b)[1]))?)[1];
        let name = text(lang, if vertical { "leg.mullion" } else { "leg.rail" });
        legend.insert(0, SectionLegend { n: 1, text: format!("{name} {} × {}", size(thick), size(depth)), delivery: None, delivery_code: None });
        shapes.insert(0, SectionShape { kind: ShapeKind::Frame, n: Some(1), line: false, dash: None, points });
        // one number for one part: the same thing on the other side is not numbered again
        let mut seen = std::collections::HashSet::new();
        for shape in &mut shapes {
            shape.n = shape.n.filter(|n| seen.insert(*n));
        }
        notes.dedup();
        let tags = crate::connection_tags::place(&shapes);
        let all: Vec<[f64; 2]> = shapes.iter().flat_map(|s| s.points.iter().copied()).chain(tags.iter().map(|t| t.tag)).collect();
        let min = |i: usize| all.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min) - 12.0;
        let max = |i: usize| all.iter().map(|p| p[i]).fold(f64::NEG_INFINITY, f64::max) + 12.0;
        Some(ConnectionSection { side: sides[0], shapes, legend, tags, notes, bounds: [min(0), min(1), max(0), max(1)] })
    }

    /// The sections of all tussendorpels and tussenstijlen, those that are the
    /// same once, under the numbers they have.
    pub fn divider_sections(&self, lang: Lang) -> Vec<DividerSection> {
        let geometry = crate::geometry::compute_2d_geometry(self);
        let mut found: Vec<(bool, Vec<String>, String, ConnectionSection)> = Vec::new();
        for (vertical, index) in (0..geometry.h_dividers.len()).map(|i| (false, i)).chain((0..geometry.v_dividers.len()).map(|i| (true, i))) {
            let mut own: Vec<(Vec<String>, String, ConnectionSection)> = Vec::new();
            for beside in Self::beside_divider(&geometry, vertical, index) {
                let Some(section) = self.divider_section_in(&geometry, vertical, index, beside, lang) else { continue };
                let drawn = serde_json::to_string(&section).unwrap_or_default();
                let cells = beside.map(|c| c.map_or("–".to_string(), |c| (c + 1).to_string())).join("/");
                match own.iter_mut().find(|f| f.1 == drawn) {
                    Some(same) => same.0.push(cells),
                    None => own.push((vec![cells], drawn, section)),
                }
            }
            // where it is not the same all along, with the vakken it is cut between
            let one = own.len() == 1;
            for (cells, drawn, section) in own {
                let number = if one { (index + 1).to_string() } else { format!("{} ({} {})", index + 1, text(lang, "leg.cell"), cells.join(", ")) };
                match found.iter_mut().find(|f| f.0 == vertical && f.2 == drawn) {
                    Some(same) => same.1.push(number),
                    None => found.push((vertical, vec![number], drawn, section)),
                }
            }
        }
        found.into_iter().map(|(vertical, numbers, _, section)| DividerSection {
            title: format!("{} {}", text(lang, if vertical { "leg.mullion" } else { "leg.rail" }), numbers.join(", ")),
            section,
        }).collect()
    }

    /// The section of one side of the frame with its texts in `lang`: the
    /// connection to the wall and, beside a jamb, the stile of the window.
    pub fn connection_section_in(&self, side: usize, lang: Lang) -> ConnectionSection {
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
            let tags=crate::connection_tags::place(&shapes);
            return ConnectionSection{side,shapes,legend,tags,notes:vec![],bounds};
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
        assert_eq!(bounds(&of(&s, ShapeKind::Carrier)[0].points), [-38.0, 65.0, 0.0, 165.0], "10 is in the outer leaf: against the inner leaf then");
        // the outer leaf laps in front of the frame, up to the setting room
        let outer = bounds(&of(&s, ShapeKind::OuterLeaf)[0].points);
        assert_eq!((outer[2], outer[1], outer[3]), (-5.0, -70.0, 30.0));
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
        assert_eq!(bounds(&of(&right, ShapeKind::Carrier)[0].points), [0.0, 65.0, 38.0, 165.0]);
        let head = k.frame.connection_section(2);
        assert_eq!(bounds(&of(&head, ShapeKind::Carrier)[0].points), [65.0, -38.0, 165.0, 0.0]);
        let sill = k.frame.connection_section(3);
        assert_eq!({ let b = bounds(&of(&sill, ShapeKind::Carrier)[0].points); (b[1], b[3]) }, (0.0, 38.0));
        assert!(s.is_plan() && !head.is_plan());
    }

    /// A tussendorpel is one piece of wood: the fall and the flat of the sill
    /// above, the rebate of a head below, with its profile and its drip.
    #[test]
    fn a_tussendorpel_is_a_sill_above_and_a_head_below() {
        let mut k = Kozijn::new("Raam", "K03", 1000.0, 1800.0);
        k.add_row(800.0);
        k.frame.aansluiting.raam.show = true;
        let s = k.divider_sections(Lang::Nl).remove(0).section;
        let wood = &s.shapes[0].points;
        // on the sheet: x inward, y down
        let (low, high) = wood.iter().fold((f64::MAX, f64::MIN), |(l, h), p| (l.min(p[1]), h.max(p[1])));
        assert_eq!(high - low, 67.0);
        assert!(wood.contains(&[73.0, low]) && wood.contains(&[73.0, low + 17.0]), "step up {wood:?}");
        assert!(wood.iter().any(|p| (p[1] - (high - 17.0)).abs() < 0.01), "rebate for the light below");
        assert!(wood.contains(&[11.0, high - 8.0]), "drip");
        assert!(s.legend.iter().any(|l| l.text.starts_with("Beglazingsprofiel")) && s.legend[0].text == "Tussendorpel 67 × 114", "{:?}", s.legend);
        assert_eq!(s.legend.iter().map(|l| l.n).collect::<Vec<_>>(), (1..=s.legend.len()).collect::<Vec<_>>());
        // two mullions that are alike are drawn once
        k.add_column(300.0);
        k.add_column(600.0);
        let titles: Vec<_> = k.divider_sections(Lang::En).into_iter().map(|d| d.title).collect();
        assert_eq!(titles, ["Transom 1", "Mullion 1, 2"]);
        // and what is not the same all along is cut where it really is
        k.cells[1].panel_type = crate::kozijn::PanelType::TurnTilt;
        let titles: Vec<_> = k.divider_sections(Lang::Nl).into_iter().map(|d| d.title).collect();
        assert_eq!(titles, ["Tussendorpel 1 (vak 1/4, 3/6)", "Tussendorpel 1 (vak 2/5)", "Tussenstijl 1 (vak 1/2)", "Tussenstijl 1 (vak 4/5), 2 (vak 5/6)", "Tussenstijl 2 (vak 2/3)"]);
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
        assert_eq!(bounds(&of(&s, ShapeKind::OuterLeaf)[0].points)[2], -5.0);
        // over the lip the same strip stays at the face
        k.frame.aansluiting.wall.negge_mm = Some(95.0);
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
        assert_eq!(reno[reno.len() - 4..], [[50.0, 114.0], [13.0, 114.0], [13.0, 30.0], [0.0, 30.0]], "nothing of the wall side is left behind the rebate");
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
        // 3.1 from the floor. It opens inward: its outer 16 lap over the stop (63), 5 clear of it for the strip
        let s = k.connection_section_in(0, Lang::Nl);
        let sash = of(&s, ShapeKind::Sash);
        assert_eq!(sash.len(), 1);
        assert_eq!(bounds(&sash[0].points), [53.1, 52.0, 131.1, 108.0]);
        // the glass 4 from the floor of the pocket: 5 mm outer pane and 4 mm inner pane, cavity 14.8
        let panes = of(&s, ShapeKind::Glass);
        assert_eq!(panes.len(), 2);
        assert_eq!(bounds(&panes[0].points), [118.1, 69.0, 159.4, 74.0]);
        assert_eq!(bounds(&panes[1].points), [118.1, 88.8, 159.4, 92.8]);
        // the bead 3 beyond the glass, 15 thick and 17 deep as the drawing has it
        let bead = bounds(&of(&s, ShapeKind::Bead)[0].points);
        assert_eq!((bead[0], bead[2]), (114.1, 131.1));
        assert_eq!((bead[1], bead[3]), (95.8, 110.8));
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
        let count = |a: &crate::door_sills::Assembly, part: Part| a.pieces.iter().filter(|p| p.part == part).count();
        assert!(of(&s, ShapeKind::Frame).is_empty());
        assert_eq!(of(&s, ShapeKind::Threshold).len(), count(&HOLONITE, Part::Sill));
        assert_eq!(of(&s, ShapeKind::Sash).len(), count(&HOLONITE, Part::Leaf));
        assert_eq!(of(&s, ShapeKind::Bead).len(), count(&HOLONITE, Part::WeatherBar));
        assert_eq!(s.shapes.iter().filter(|x| x.kind == ShapeKind::Drawn).count(), HOLONITE.lines.len());
        assert!(s.legend.iter().any(|l| l.text == "Dorpel Holonite"), "{:?}", s.legend);
        // the product is 116 wide, standing 3.5 outside the frame, and 52 high (the sheet turns a sill)
        let all: Vec<[f64; 2]> = of(&s, ShapeKind::Threshold).iter().flat_map(|p| p.points.iter().copied()).collect();
        let b = bounds(&all);
        assert_eq!((b[0], b[1], b[2], b[3]), (-3.5, -52.0, 112.5, 0.0));
        // DTS: its lines, and the two pieces of the bottom of the leaf
        k.frame.set_aansluiting(r#"{"threshold":"dts"}"#).unwrap();
        let s = k.connection_section_in(3, Lang::Nl);
        assert_eq!(of(&s, ShapeKind::Sash).len(), count(&DTS, Part::Leaf));
        assert_eq!(of(&s, ShapeKind::Threshold).len(), count(&DTS, Part::Sill));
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

    /// The wall round the frame, as the principle details have it.
    #[test]
    fn a_cavity_wall_is_built_up_round_the_frame() {
        let mut k = kozijn();
        hinged(&mut k);
        let sill = k.connection_section_in(3, Lang::Nl);
        // the tile falls outward and stands 45 in front of the outer leaf (70 before the frame), and its
        // upstand ends under the sill, in the waterhol
        let tile = of(&sill, ShapeKind::SillBrick)[0].points.clone();
        let b = bounds(&tile);
        assert_eq!(b[0], -115.0);
        assert!((-12.0..0.0).contains(&b[1]), "in the 12 deep waterhol: {b:?}");
        assert!(bounds(&of(&sill, ShapeKind::OuterLeaf)[0].points)[1] > 30.0, "the leaf stays under the tile");
        // the top of the sill falls outward by 10 degrees
        let member = &of(&sill, ShapeKind::Frame)[0].points;
        let fall = member.iter().zip(member.iter().cycle().skip(1)).map(|(p, q)| ((q[1] - p[1]) / (q[0] - p[0])).atan().to_degrees().abs())
            .find(|a| (9.0..11.0).contains(a));
        assert!(fall.is_some(), "{member:?}");
        assert!(!of(&sill, ShapeKind::Trim).is_empty() && !of(&sill, ShapeKind::Plaster).is_empty());
        // over the head: the lintel, clear of the frame, and the water layer over it to the outside
        let head = k.connection_section_in(2, Lang::Nl);
        assert!(bounds(&of(&head, ShapeKind::Sheet)[0].points)[3] <= -10.0);
        let water = head.shapes.iter().find(|s| s.kind == ShapeKind::Water).unwrap();
        assert!(bounds(&water.points)[0] < 0.0 && bounds(&water.points)[1] <= -150.0, "{:?}", water.points);
        // the numbers: each part of the legend once, none over another
        for s in [&sill, &head] {
            assert_eq!(s.tags.iter().map(|t| t.n).collect::<Vec<_>>(), (1..=s.legend.len()).collect::<Vec<_>>());
            for (i, a) in s.tags.iter().enumerate() {
                for b in &s.tags[i + 1..] {
                    assert!((a.tag[0] - b.tag[0]).hypot(a.tag[1] - b.tag[1]) > 11.0, "{} and {}", a.n, b.n);
                }
            }
        }
        // glass in the frame itself has its panes and its bead there
        k.cells[0].panel_type = crate::kozijn::PanelType::FixedGlass;
        let fixed = k.connection_section_in(0, Lang::Nl);
        assert_eq!((of(&fixed, ShapeKind::Glass).len(), of(&fixed, ShapeKind::Bead).len()), (2, 1));
    }

    /// What opens outward has the rebate of the frame on the outside, and its sill falls over the nose.
    #[test]
    fn a_window_that_opens_outward_stands_in_a_rebate_on_the_outside() {
        for side in 0..4 {
            let outline = member_outward(side, 67.0, 114.0);
            let (outside, inside) = rebates(&outline);
            assert!(inside.is_none(), "side {side}");
            assert_eq!(outside.unwrap().shoulder, 67.0);
        }
        let sill = member_outward(3, 67.0, 114.0);
        assert!(sill.contains(&[50.0, 67.0]) && sill.iter().any(|p| (p[0] - 38.7).abs() < 0.1 && p[1] == 3.0), "{sill:?}");
    }

    #[test]
    fn the_head_of_the_sash_is_the_section_of_its_stile_and_at_the_sill_too() {
        let mut k = kozijn();
        hinged(&mut k);
        // the head: the same sash, in the rebate of the head; the sheet turns it (depth along, wall above)
        let head = k.connection_section_in(2, Lang::Nl);
        let sash = of(&head, ShapeKind::Sash);
        assert_eq!(sash.len(), 1);
        assert_eq!(bounds(&sash[0].points), [52.0, 53.1, 108.0, 131.1]);
        assert_eq!(of(&head, ShapeKind::Glass).len(), 2);
        assert_eq!(of(&head, ShapeKind::Bead).len(), 1);
        // the same outline as the stile of the jamb, turned
        let stile = of(&k.connection_section_in(0, Lang::Nl), ShapeKind::Sash)[0].points.clone();
        let turned: Vec<[f64; 2]> = stile.iter().map(|p| turn(2, *p)).collect();
        assert_eq!(sash[0].points, turned);
        // the sill falls 10 degrees outward up to its stop; behind that it is flat, and the same outline stands on it
        let sill = k.connection_section_in(3, Lang::Nl);
        let pieces = of(&sill, ShapeKind::Sash);
        assert_eq!(pieces.len(), 1);
        let b = bounds(&pieces[0].points);
        assert_eq!((b[0], b[2]), (52.0, 108.0));
        assert!((b[3] - b[1] - 78.0).abs() < 1e-6);
        // nothing of the sash stands in the wood of the sill, and nothing of the sill in the sash
        let outline = k.frame.member_outline(3).0;
        assert!(!collides(&outline, &[pieces[0].points.iter().map(|q| [-q[1], q[0]]).collect::<Vec<_>>()]));
        // a weather bar sheds the water in front of the joint, above the fall
        assert_eq!(of(&sill, ShapeKind::Bead).len(), 1, "the glazing bead: the gutter does the work of the weather bar");
        assert!(sill.legend.iter().any(|l| l.text.starts_with("Aanslagprofiel aluminium")));
        // in an all timber sill it has its weather bar
        k.frame.aansluiting.dorpel = crate::edge::DorpelMake::Hout;
        let timber = k.connection_section_in(3, Lang::Nl);
        assert_eq!(of(&timber, ShapeKind::Bead).len(), 2);
        assert!(timber.legend.iter().any(|l| l.text == "Weldorpel"));
        // one legend line for the sash, the glass and the bead as at the stile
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
