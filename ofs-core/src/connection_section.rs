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

use crate::edge::{CarrierKind, Delivery, FolieType, Fixing, LatKind, RandsponningType, SealType, WaterMaterial};
use crate::kozijn::Frame;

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

/// The text for a PDF that is set in a built-in font, which has no glyphs for
/// the Turkish letters ş ğ ı İ: they are written as the Latin letters they
/// come from. The other languages need nothing.
pub fn for_builtin_font(lang: Lang, s: &str) -> String {
    if lang != Lang::Tr {
        return s.to_string();
    }
    s.chars()
        .map(|c| match c {
            'ş' => 's',
            'Ş' => 'S',
            'ğ' => 'g',
            'Ğ' => 'G',
            'ı' => 'i',
            'İ' => 'I',
            other => other,
        })
        .collect()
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapeKind {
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

#[derive(Debug, Clone, PartialEq)]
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

#[derive(Debug, Clone, PartialEq)]
pub struct SectionLegend {
    pub n: usize,
    pub text: String,
    /// Who delivers it, where that is a question for this part.
    pub delivery: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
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

    /// The section of one side with its texts in `lang`.
    pub fn connection_section_in(&self, side: usize, lang: Lang) -> ConnectionSection {
        let side = side.min(3);
        let supply = &self.aansluiting.supply;
        let wall = &self.aansluiting.wall;
        let edge = self.edges.get(side);
        let (outline, member_name) = self.member_outline(side);
        let outline = wall_profile(outline, edge.map_or(RandsponningType::Vlak, |e| e.randsponning_type),
            edge.filter(|e| e.custom_rebate).map(|e| (e.randsponning_depth, e.randsponning_width)));
        let (outline,member_name)=match edge.and_then(|e|e.dts_article.as_deref()).and_then(crate::dts::profile){
            Some((_,points)) if side==3 && edge.and_then(|e|e.dts_article.as_deref()).is_some_and(|id|self.frame_depth==crate::dts::profile_depth(id) && self.frame_width==crate::dts::jamb_width(id)) => (points,edge.and_then(|e|e.dts_article.clone())),
            _=>(outline,member_name)
        };
        let width = outline.iter().map(|p| p[0]).fold(0.0, f64::max);
        let depth = outline.iter().map(|p| p[1]).fold(0.0, f64::max);

        let mut shapes: Vec<SectionShape> = Vec::new();
        let mut legend: Vec<SectionLegend> = Vec::new();
        let mut notes: Vec<&'static str> = Vec::new();
        let number = |text: String, delivery: Option<&'static str>, legend: &mut Vec<SectionLegend>| {
            let n = legend.len() + 1;
            legend.push(SectionLegend { n, text, delivery });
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
        let n = number(format!("{} {detail}", text(lang, "leg.frame")), None, &mut legend);
        shapes.push(SectionShape { kind: ShapeKind::Frame, n: Some(n), line: false, dash: None, points: outline });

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
                shapes.push(SectionShape { kind: ShapeKind::Folie, n: Some(n), line: true, dash, points: vec![[reveal - 25.0, y], [0.0, y]] });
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
    text(lang, &format!("side.{}", side.min(3)))
}

/// What is missing for a complete drawing, as a sentence.
pub fn note_text(note: &str, lang: Lang) -> &'static str {
    text(lang, &format!("note.{note}"))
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
    fn every_text_is_in_all_four_languages_and_the_turkish_one_fits_a_builtin_font() {
        for (key, values) in TEXTS {
            assert!(values.iter().all(|v| !v.trim().is_empty()), "{key}");
        }
        // what differs between languages does: only names that are the same word are shared
        for (key, values) in TEXTS.iter().filter(|(_, v)| v[0] == v[1]) {
            assert!(["water.epdm", "water.pvc", "seal.tape"].contains(key), "{key} reads the same in Dutch and English: {values:?}");
        }
        for (_, values) in TEXTS {
            let flat = for_builtin_font(Lang::Tr, values[3]);
            assert!(flat.chars().all(|c| (c as u32) < 0x100), "{flat}");
        }
        assert_eq!(for_builtin_font(Lang::Tr, "Şekil ığ İ"), "Sekil ig I");
        assert_eq!(for_builtin_font(Lang::De, "Dämmung"), "Dämmung");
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
            glaslat_height: None, achterhout: None, glasinval: None,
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
}
