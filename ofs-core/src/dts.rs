//! Supplier sill geometry. The original DTS key remains in project files.
//! See docs/Onderdorpels.md for sources and nominal dimensions.
use crate::{
    geometry::Rect2D,
    kozijn::{Kozijn, Material, ShapeType},
};
use serde::{Deserialize, Serialize};
pub mod cad;
pub mod hautau;
mod special;
pub fn jamb_width(id: &str) -> f64 {
    if id == hautau::ID {
        56.
    } else {
        67.
    }
}
pub use special::{is_lift, opening_outward, profile_depth};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Assembly {
    pub cad: Option<cad::Profile>,
    pub depth: f64,
    pub lift: bool,
    pub hardware: Option<hautau::Hardware>,
    pub slide_left: bool,
    pub track: Option<special::Track>,
    pub backing: Vec<[f64; 2]>,
    pub fixed_section: Vec<[f64; 2]>,
    pub split: f64,
    pub runoff: [[f64; 2]; 2],
    pub release_holds: Vec<String>,
    pub isostone: Option<IsoStoneDetail>,
    pub supplier: String,
    pub outward: bool,
    pub height: f64,
    pub timber_start: f64,
    pub seal: f64,
    pub chambers: Vec<Vec<[f64; 2]>>,
    pub fixing: String,
    pub pilot: Option<f64>,
    pub instructions: Vec<String>,
    pub drain: Option<Drain>,
    pub article: String,
    pub series: String,
    pub length: f64,
    /// [height above base, depth from outside], mm
    pub section: Vec<[f64; 2]>,
    pub blocks: Vec<Block>,
    pub anchors: Vec<f64>,
    pub depths: [f64; 2],
    pub bores: Vec<Bore>,
    pub issue: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Drain {
    pub positions: Vec<f64>,
    pub diameter: f64,
    pub angle: f64,
    pub inlet: [f64; 2],
    pub outlet: [f64; 2],
}
/// Dimensions measured in 1353 D01, SE2 (drawing scale 0.32), and 1363 G01.
/// The two auxiliary coordinates are deliberately NOT a machining location.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IsoStoneDetail {
    pub access_diameter: f64,
    pub upper_bore: f64,
    pub screw_seats: [f64; 2],
    pub neut_bore: f64,
    pub auxiliary_z: Vec<f64>,
    pub end_set: Option<String>,
    pub neut_screw: String,
}
/// Reference bore volumes (not machine operations). Heights from base.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bore {
    pub part: String,
    pub diameter: f64,
    pub bottom: f64,
    pub top: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub article: String,
    /// Global [X,Z] fastener axes. Holonite offsets are staggered and mirrored.
    pub axes: Vec<[f64; 2]>,
    pub x: f64,
    pub width: f64,
    /// [local x, depth from outside]
    pub plan: Vec<[f64; 2]>,
}
pub fn selected(k: &Kozijn) -> Option<&str> {
    k.frame.edges.get(3)?.dts_article.as_deref()
}
pub fn outward(id: &str) -> bool {
    matches!(id, "464407" | "PS0300" | "PS0400") || id.contains(" BU") || dts_bu(id).is_some()
}
fn dts_bu(id: &str) -> Option<(&'static str, f64, f64)> {
    let (name, z) = match special::base(id) {
        "4644051" | "464405" | "4644055" => ("BU67", 57.),
        "4644061" | "464406" | "4644065" => ("BU72", 62.),
        _ => return None,
    };
    Some((name, z, if id.ends_with('1') { 52. } else { 67. }))
}
pub fn profile(id: &str) -> Option<(&'static str, Vec<[f64; 2]>)> {
    if id == hautau::ID {
        return Some(("HS330", hautau::section().body[0].clone()));
    }
    if let Some(p) = special::dts_lift_profile(id) {
        return Some(p);
    }
    if let Some((name, z, h)) = dts_bu(id) {
        // BU figure in 20676/24 annex 5. Z is the outside lip of the 10 mm gutter.
        let mut p = vec![
            [0., 0.],
            [h - 15. - z * 4.76f64.to_radians().tan(), 0.],
            [h - 15., z],
            [h - 23., z],
            [h - 23., z + 10.],
            [h - 7., z + 10.],
            [h - 7., z + 15.],
            [h - 2., z + 15.],
            [h - 2., z + 21.],
            [h - 7., z + 21.],
            [h - 7., z + 37.],
            [h, z + 37.],
            [h, 114.],
            [0., 114.],
        ];
        if id.ends_with("55") || id.ends_with("65") {
            p.extend([[0., 67.], [14., 67.], [14., 15.], [0., 15.]]);
        }
        return Some((name, p));
    }
    if let Some(c) = cad::get(id) {
        let series = match id {
            "PS0700" | "PS0714" | "Premax HS114" | "Premax HS139" => "HS",
            "Premax KAI51" => "KAI51",
            "Premax KAI57" => "KAI57",
            "PS0100" => "BI51",
            "PS0200" => "BI57",
            "PS0300" => "BU72",
            "PS0400" => "BU67",
            "PS1100" => "BI67",
            _ => c
                .source
                .split_whitespace()
                .find(|s| s.contains("BI") || s.starts_with("BU"))?,
        };
        return Some((series, c.section()));
    }
    let (name, b, h) = match id {
        "464407" => {
            return Some((
                "KVT BU67",
                vec![
                    [0., 0.],
                    [38.2, 0.],
                    [50., 67.],
                    [67., 67.],
                    [67., 114.],
                    [0., 114.],
                ],
            ))
        }
        "464400" | "4644005" => ("BI51", 36., 47.),
        "464401" | "4644015" => ("BI57", 30., 47.5),
        _ => return None,
    };
    let mut p = vec![
        [0., 0.],
        [h, 0.],
        [50., b],
        [67., b + 17.],
        [67., b + 27.],
        [45., b + 27.],
        [45., b + 37.],
        [50., b + 37.],
        [50., 114.],
        [0., 114.],
    ];
    if id.ends_with('5') {
        p.extend([[0., 67.], [14., 67.], [14., 15.], [0., 15.]]);
    }
    Some((name, p))
}
fn block(name: &str, x: f64, w: f64, pos: usize) -> Block {
    let mid = pos == 1;
    let ids = match name {
        "BI51" => [464410, 464414, 464411, 464415],
        "BI57" => [464412, 464416, 464413, 464417],
        "BU67" => [464420, 464425, 464421, 464435],
        "BU72" => [464550, 464554, 464551, 464555],
        _ => [464620, 464625, 464621, 464635],
    };
    let mut p = if name.contains("BU") {
        let back = if name == "BU72" { 72. } else { 67. };
        vec![
            [w - 23., 0.],
            [w - 23., 19.],
            [w - 17., 19.],
            [w - 17., back],
            [w, back],
            [w, 114.],
        ]
    } else {
        let d = if name == "BI51" { 63. } else { 57. };
        vec![[w, 0.], [w, d], [w - 17., d], [w - 17., 114.]]
    };
    if mid {
        let back: Vec<_> = p.iter().rev().map(|[a, b]| [w - a, *b]).collect();
        p.extend(back);
    } else {
        p.extend([
            [0., 114.],
            [0., 99.],
            [10., 99.],
            [10., 15.],
            [0., 15.],
            [0., 0.],
        ]);
        if pos == 2 {
            for pair in &mut p {
                pair[0] = w - pair[0];
            }
            p.reverse();
        }
    }
    Block {
        article: ids[if w == 90. { 3 } else { pos }].to_string(),
        axes: vec![[x + w / 2., 30.], [x + w / 2., 84.]],
        x,
        width: w,
        plan: p,
    }
}
pub fn assembly(
    k: &Kozijn,
    posts: &[Rect2D],
    irregular: bool,
    wrong_direction: bool,
) -> Option<Assembly> {
    let id = selected(k)?;
    let f = &k.frame;
    let (name, section) = profile(id).unwrap_or_default();
    let w = f.outer_width;
    let depth = profile_depth(id);
    let mut a = Assembly {
        depth,
        lift: is_lift(id),
        hardware: None,
        slide_left: is_lift(id) && f.edges[3].slide_left,
        track: None,
        backing: vec![],
        fixed_section: vec![],
        split: 0.,
        cad: cad::get(id).cloned(),
        runoff: cad::get(id).map(|p| p.runoff()).unwrap_or_else(|| {
            if section.len() > 2 {
                [section[1], section[2]]
            } else {
                [[0.; 2]; 2]
            }
        }),
        release_holds: vec![],
        isostone: None,
        supplier: "DTS".into(),
        outward: outward(id),
        height: 67.,
        timber_start: 97.,
        seal: 1.,
        chambers: vec![],
        fixing: "Torx 464440 + plug 464441".into(),
        pilot: Some(14.),
        instructions: vec![],
        drain: None,
        article: id.into(),
        series: name.into(),
        length: w,
        section,
        blocks: vec![],
        anchors: vec![],
        depths: [30., 84.],
        bores: vec![],
        issue: None,
    };
    let mut xs = vec![(0., 67., 0), (w - 67., 67., 2)];
    let mut error = if name.is_empty()
        || irregular
        || !matches!(f.material, Material::Wood(_))
        || f.shape.shape_type != ShapeType::Rectangular
        || f.frame_width != jamb_width(id)
        || f.frame_depth != depth
        || f.outer_height <= 239.
        || f.sill.is_some()
        || f.joints_configured
        || f.bottom_profile.is_some()
        || f.bottom_material.is_some()
        || f.edges[3].custom_rebate
    {
        Some("Kies een recht houten kozijn met 67 mm stijlen, standaard hoeken en een vrije onderzijde zonder extra profiel of maatwerkfrezing.")
    } else if wrong_direction && is_lift(id) {
        Some("Kies één doorgaand hefschuifvak zonder vaste middenstijl.")
    } else if wrong_direction {
        Some("De draairichting aan de dorpel past niet bij deze serie. Kies BU voor buiten of BI voor binnen.")
    } else {
        None
    };
    for r in posts {
        if (r.y + r.height - f.outer_height + 67.).abs() < 1e-5 {
            if (r.width != 67. && r.width != 90.) || r.height <= 105. {
                error =
                    Some("Gebruik tussenstijlen van 67 of 90 mm breed en meer dan 105 mm lang.");
            }
            xs.push((r.x, r.width, 1));
        }
    }
    xs.sort_by(|l, r| l.0.total_cmp(&r.0));
    if a.lift && xs.len() != 2 {
        error = Some("Hefschuif vereist een vrije overspanning zonder middenstijl.");
    }
    if special::mixed(id) && xs.len() != 3 {
        error = Some("Een wisselneut vereist twee ondervakken met één tussenstijl.");
    }
    if id == hautau::ID {
        a.supplier = "HAUTAU".into();
        if f.frame_width != 56. || f.frame_depth != 164. {
            a.issue = Some("ATRIUM HS330 68/28 vereist een houten kader 56 x 164 mm.".into());
        } else if k.grid.rows.len() != 1 || k.layout.is_some() && !posts.is_empty() {
            a.issue = Some("Gebruik een onverdeeld hefschuifvak voor schema A.".into());
        } else if let Some(e) = error {
            a.issue = Some(e.replace("67 mm", "56 mm"));
        } else {
            hautau::configure(&mut a, f.outer_height, f.edges[3].extra_locks);
        }
        return Some(a);
    }
    if let Some((_, _, h)) = dts_bu(id) {
        a.height = h;
        a.release_holds.push(
            "Maatmodel uit DTS-tekening en 20676/24. Controleer uitloop, boormal en verzinkingen."
                .into(),
        );
    }
    if a.cad.is_some() {
        configure_supplier(&mut a, &xs, f.edges[3].sill_fastener.as_deref(), &mut error);
        if error.is_none() {
            special::adapt(&mut a, &mut error);
        }
        if error.is_some() {
            a.blocks.clear();
        }
    }
    for pair in xs.windows(2).filter(|_| a.supplier == "DTS") {
        let l = pair[0].0 + pair[0].1 + 100.;
        let r = pair[1].0 - 100.;
        if r < l {
            error = Some(
                "De dagmaat is te klein voor het standaard ankerplan van 100 mm uit de stijl.",
            );
            break;
        }
        let n = ((r - l) / 300.).ceil() as usize;
        if n > 10000 {
            error = Some("Controleer de dorpellengte.");
            break;
        }
        for i in 0..=n {
            a.anchors.push(l + (r - l) * i as f64 / n.max(1) as f64);
        }
    }
    if f.frame_depth != depth {
        a.issue = Some(format!(
            "Deze uitvoering vereist stijldiepte {depth} mm. Huidige diepte {} mm.",
            f.frame_depth
        ));
        a.anchors.clear();
        return Some(a);
    }
    if let Some(msg) = error {
        a.issue = Some(msg.into());
        a.anchors.clear();
    } else {
        if a.lift && a.supplier == "DTS" {
            special::dts_lift(&mut a);
        }
        if a.lift {
            special::finish_lift(&mut a);
            return Some(a);
        }
        if a.supplier != "DTS" {
            return Some(a);
        }
        if name.starts_with("BI") || dts_bu(id).is_some() {
            let (z, h) = if let Some((_, z, height)) = dts_bu(id) {
                (z, height - 23.)
            } else {
                (if name == "BI51" { 63. } else { 57. }, 45.)
            };
            let mut positions = vec![];
            for p in xs.windows(2) {
                // Annex 2 references the rebate face, 17 mm behind daylight.
                distribute(
                    &mut positions,
                    p[0].0 + p[0].1 - 17. + 30.,
                    p[1].0 + 17. - 30.,
                    300.,
                );
            }
            a.drain = Some(Drain {
                positions,
                diameter: 10.,
                angle: 20.,
                inlet: [h, z],
                outlet: [h - z * 20f64.to_radians().tan(), 0.],
            });
        }
        a.blocks = xs
            .into_iter()
            .map(|(x, w, pos)| block(name, x, w, pos))
            .collect();
        if special::mixed(id) {
            special::exchange(&mut a);
        }
        if a.drain.is_some() {
            for (part, diameter, bottom, top) in [
                ("Dorpel", 25., 0., a.height - 35.),
                ("Dorpel", 14., a.height - 35., a.height),
                ("Neut", 20., 0., 76.),
                ("Neut", 14., 76., 96.),
                ("Hout", 14., 97., 172.),
            ] {
                a.bores.push(Bore {
                    part: part.into(),
                    diameter,
                    bottom,
                    top,
                });
            }
        }
    }
    Some(a)
}

fn distribute(out: &mut Vec<f64>, l: f64, r: f64, step: f64) {
    if r < l {
        return;
    }
    let count = ((r - l) / step).ceil() as usize;
    if count > 10000 {
        return;
    }
    for i in 0..=count {
        out.push(l + (r - l) * i as f64 / count.max(1) as f64);
    }
}

/// Highest contour crossing at depth Z, including sloping and curved skins.
pub fn surface(rings: &[Vec<[f64; 2]>], z: f64) -> Option<f64> {
    rings
        .iter()
        .flat_map(|ring| ring.iter().zip(ring.iter().cycle().skip(1)))
        .filter(|(a, b)| (a[1] < z) != (b[1] < z))
        .map(|(a, b)| a[0] + (z - a[1]) * (b[0] - a[0]) / (b[1] - a[1]))
        .max_by(f64::total_cmp)
}

fn configure_supplier(
    a: &mut Assembly,
    xs: &[(f64, f64, usize)],
    choice: Option<&str>,
    error: &mut Option<&'static str>,
) {
    let buva = a.article.starts_with("PS");
    let hollow = a.article.starts_with("Trimax");
    let drawing = cad::get(&a.article).expect("known supplier");
    a.chambers = drawing
        .rings
        .iter()
        .skip(1)
        .map(|p| cad::points(p, true))
        .collect();
    if buva {
        a.supplier = "BUVA IsoStone".into();
        a.height = 55.;
        a.timber_start = 90.;
        a.seal = 2.;
        a.depths = [30., 92.];
        a.release_holds.push(
            "Bevestig houtdichtheid, kopzittingen en fabrieksafwatering voor deze order.".into(),
        );
        a.fixing = "QuickConnect 50.04.228 + T25 50.04.380".into();
        a.isostone = Some(IsoStoneDetail {
            access_diameter: 18.5,
            upper_bore: 8.5,
            screw_seats: [40.572, 34.],
            neut_bore: 12.,
            auxiliary_z: vec![56., 50.],
            end_set: match a.article.as_str() {
                "PS0100" => Some("50.04.200"),
                "PS0200" => Some("50.04.201"),
                "PS0300" => Some("50.04.202"),
                "PS0400" => Some("50.04.203"),
                _ => None,
            }
            .map(str::to_owned),
            neut_screw: if a.outward || a.article == "PS1100" {
                "50.04.377 RVS 4,5x70"
            } else {
                "50.04.376 RVS 4,5x50"
            }
            .into(),
        });
        a.release_holds.push(
            "Neutschroef Z56 in 1363 G01, Z50 in 1353 D01. Geen boorpositie vrijgegeven.".into(),
        );
        a.instructions = vec![
            "Kopshout D14, 70 diep. Boven 750 kg/m3 D14,5. Controleer houtdichtheid.".into(),
            "Aftrek 90 incl. Q-seal. Controleer pakking en maat van de onderboring.".into(),
            "Neutschroef 4,5x50 in controle. Stopdop D19x17 bij tussenstijlen. PE35 L50.".into(),
            "Spouwlat ca. 50 uit einde, h.o.h. max. 550. Geen constructieve ankers.".into(),
            "Houd ruimte voor afvoer en beluchting voor en onder de dorpel vrij.".into(),
            "DXF 1341 B01, neut 1363 G01, stijl 1313 G01, schroeven 1353 D01.".into(),
        ];
        if let Some(z) = drawing.aux {
            let iso = a.isostone.as_mut().unwrap();
            iso.auxiliary_z = vec![z];
            if a.outward {
                iso.screw_seats = [31.968, 50.];
            }
            a.release_holds[1] = format!(
                "Neutschroef Z{z} uit neutblad. Controleer wandboringen en zitting per profiel."
            );
            if a.article == "PS1100" {
                // SE2 is a group illustration. Never put its front head in the air
                // for the steeper PS1100. Use the actual underside at the head rim.
                iso.screw_seats[0] =
                    surface(&a.chambers, 30. - 6.95).expect("PS1100 front chamber");
                iso.auxiliary_z.push(50.);
                a.release_holds[1] =
                    "Z64 in 1720, Z50 in groepsdetail 1353. Kophoogte afgeleid. PE35-set onbekend."
                        .into();
            }
            a.instructions[2] = format!(
                "{} / neutas Z{z} ter controle. Stopdop D19x17.",
                iso.neut_screw
            );
            a.instructions[5] = format!(
                "{} / bevestiging 1353 D01, groep {}.",
                drawing.source,
                if a.outward { "SE4" } else { "SE2" }
            );
        }
        distribute(&mut a.anchors, 50., a.length - 50., 550.);
    } else {
        a.supplier = "Holonite".into();
        if a.article.starts_with("Premax") && a.article != "Premax BU67" {
            a.release_holds.push(
                "CAD-voet 116, stijldiepte 114. Controleer voet en neutpatroon per uitvoering."
                    .into(),
            );
        } else if !hollow {
            a.release_holds
                .push("Premax voet 116 in 2D-DXF, 114 in 3D. Laat de voetmaat bevestigen.".into());
        }
        a.release_holds.push(
            "Controleer manchet, bevestigingsdiepte en afwatering op de ordertekening.".into(),
        );
        a.height = 52.;
        a.timber_start = if a.article.ends_with("hoog") {
            154.
        } else {
            84.
        };
        a.seal = 2.;
        a.depths = [28.5, 85.5];
        a.fixing = choice
            .unwrap_or(if a.article.contains("Hybride") {
                "Lamellenplug"
            } else {
                "MaxFix"
            })
            .to_string();
        a.pilot = match a.fixing.as_str() {
            "Lamellenplug" => Some(14.),
            "Plug 140" => Some(8.),
            _ => None,
        };
        // The solid Premax and hollow Trimax have distinct CAD outlines.
        if a.length > if hollow { 6000. } else { 2960. } {
            *error =
                Some("Maximale lengte overschreden voor Holonite. Premax 2960 mm, Trimax 6000 mm.");
        }
        a.instructions = vec![
            match a.pilot {
                Some(14.) => "Lamellenplug D14 voorboren. Controleer boordiepte met mal.",
                Some(_) => "Plug 140 D8 voorboren, PVAc volgens voorschrift.",
                None => "MaxFix zonder voorboren in hout. Kruisen geven alleen montageassen aan.",
            }
            .into(),
            "Neut tot H82, manchet 2 +/-1 gecomprimeerd. Nominaal hout vanaf H84.".into(),
            "PBU33.5 gespiegeld op eindstijlen, PBUTN op tussenstijlen.".into(),
            "Beugel onder elke stijl, max. 400 h.o.h. Kitril per beugel.".into(),
            "Afvoer over het CAD-buitenvlak. Geen doorboring aangenomen.".into(),
            "Holonite assortiment 2025 en montage 2026. Controleer profiel en boormal.".into(),
        ];
        if a.timber_start > 100. {
            a.instructions[1] =
                "Hoge neut H152, hout indicatief H154. Controleer lange bevestiging.".into();
        }
        if !a.outward {
            a.instructions[2] = "Referentie PBI33.5 op eindstijlen, PBITN op tussenstijlen.".into();
        }
        if a.series.starts_with('L') || a.series.starts_with('M') || a.series.starts_with('D') {
            a.instructions[4]="Controleer goot, afvoer en eventuele inzetstukken per vak. Geen boring aangenomen.".into();
        }
        if a.article == "Trimax LBI52" {
            a.release_holds
                .push("Kamersluiting 0,006 mm in DXF overbrugd. Controleer bronrevisie.".into());
        }
        for pair in xs.windows(2) {
            let start = pair[0].0 + pair[0].1 / 2.;
            let end = pair[1].0 + pair[1].1 / 2.;
            if start >= end {
                *error = Some("Overlappende stijlen.");
                break;
            }
            if !a.anchors.is_empty() {
                a.anchors.pop();
            }
            distribute(&mut a.anchors, start, end, 400.);
        }
    }
    if xs.windows(2).any(|p| p[1].0 <= p[0].0 + p[0].1) {
        *error = Some("Geen vrije dagmaat tussen de stijlen.");
    }
    if error.is_some() {
        return;
    }
    for &(x, w, pos) in xs {
        let mid = pos == 1;
        let rebate = a
            .series
            .chars()
            .filter(char::is_ascii_digit)
            .collect::<String>()
            .parse::<f64>()
            .unwrap_or(67.);
        let mut plan = if !a.outward {
            let z = a.depth - rebate;
            vec![[w, 0.], [w, z], [w - 17., z], [w - 17., a.depth]]
        } else {
            vec![
                [w - 23., 0.],
                [w - 23., 18.],
                [w - 17., 18.],
                [w - 17., rebate],
                [w, rebate],
                [w, 114.],
            ]
        };
        if mid {
            let mirror: Vec<_> = plan.iter().rev().map(|[u, v]| [w - u, *v]).collect();
            plan.extend(mirror);
        } else {
            plan.extend([[0., 114.], [0., 0.]]);
            if pos == 2 {
                for p in &mut plan {
                    p[0] = w - p[0];
                }
                plan.reverse();
            }
        }
        if !mid {
            plan = cad::points(&drawing.end, false);
            if pos == 2 {
                for p in &mut plan {
                    p[0] = w - p[0];
                }
                plan.reverse();
            }
        } else if drawing.aux.is_some() {
            plan = cad::points(
                if w == 90. {
                    &drawing.wide
                } else {
                    &drawing.mid
                },
                false,
            );
        } else if buva {
            let q = (std::f64::consts::PI / 8.).tan();
            plan = cad::points(
                &[
                    [4., 0., 0.],
                    [w - 4., 0., q],
                    [w, 4., 0.],
                    [w, 61., q],
                    [w - 2., 63., 0.],
                    [w - 17., 63., 0.],
                    [w - 17., 110., q],
                    [w - 21., 114., 0.],
                    [21., 114., q],
                    [17., 110., 0.],
                    [17., 63., 0.],
                    [2., 63., q],
                    [0., 61., 0.],
                    [0., 4., q],
                ],
                false,
            );
        }
        let code = if buva {
            if w == 90. {
                "50.04.123"
            } else {
                ["50.04.320", "50.04.122", "50.04.321"][pos]
            }
        } else {
            if a.outward {
                ["PBU33.5 L", "PBUTN", "PBU33.5 R"][pos]
            } else {
                ["PBI33.5 L", "PBITN", "PBI33.5 R"][pos]
            }
        };
        let centre = x + w / 2.;
        let front = if buva || mid {
            centre
        } else if pos == 0 {
            x + 25.
        } else {
            x + 42.
        };
        let code = if drawing.aux.is_some() {
            format!("50.04.{}", drawing.codes[if w == 90. { 3 } else { pos }])
        } else {
            code.into()
        };
        let (outer, inner) = if a.outward {
            (front, centre)
        } else {
            (centre, front)
        };
        a.blocks.push(Block {
            article: code,
            x,
            width: w,
            plan,
            axes: vec![[outer, a.depths[0]], [inner, a.depths[1]]],
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        geometry::compute_2d_geometry,
        production::{compute_production_data, MemberType},
    };
    fn sample(id: &str) -> Kozijn {
        let mut k = Kozijn::new("Ingang", "D", 1050., 2350.);
        k.frame
            .set_edge_config(3, &format!(r#"{{"dtsArticle":"{id}"}}"#))
            .unwrap();
        k
    }
    #[test]
    fn special_profiles_respect_depth_and_hand() {
        for id in [
            "Premax KAI51",
            "Premax KAI57",
            "Trimax Hybride BU72",
            "Trimax Hybride LBI52",
            "Premax HS114",
            "Premax HS139",
            "PS0714",
            "PS0700",
            "464454",
            "4644601",
            "464460",
            "Premax MBI51 D90",
            "Premax MBI51 D102",
            "Premax MBI51 D139",
            "Premax MBI57 D139",
            "Premax BI51 D139",
            "464405 BI-BU",
            "464405 BU-BI",
            "464406 BI-BU",
            "464406 BU-BI",
        ] {
            let mut k = sample(id);
            let depth = profile_depth(id);
            if depth != 114. {
                assert!(assembly(&k, &[], false, false).unwrap().issue.is_some());
            }
            k.frame.frame_depth = depth;
            let post = [Rect2D {
                x: 501.,
                y: 67.,
                width: 67.,
                height: 2216.,
            }];
            let posts: &[_] = if special::mixed(id) { &post } else { &[] };
            let d = assembly(&k, posts, false, false).unwrap();
            assert!(d.issue.is_none(), "{id} {:?}", d.issue);
            assert_eq!(d.depth, depth);
            assert!(!d.release_holds.is_empty(), "{id}");
            assert!(
                d.blocks
                    .iter()
                    .all(|b| b.plan.iter().all(|p| p[1] >= -0.01 && p[1] <= depth + 0.01)),
                "{id}"
            );
            if d.lift {
                assert!(assembly(&k, &post, false, false).unwrap().issue.is_some());
            }
            if !d.backing.is_empty() {
                assert!(d.blocks.iter().all(|b| b.axes.len() == 1));
            }
            if special::mixed(id) {
                assert!(d
                    .drain
                    .unwrap()
                    .positions
                    .iter()
                    .all(|x| (*x < 501.) == opening_outward(id, true)));
            }
        }
    }
    #[test]
    fn lift_requires_full_width_opening() {
        let mut k = sample("PS0714");
        k.cells[0].panel_type = crate::kozijn::PanelType::LiftSlide;
        assert!(compute_2d_geometry(&k).dts.unwrap().issue.is_none());
        k.frame.outer_width += 100.;
        assert!(compute_2d_geometry(&k).dts.unwrap().issue.is_some());
    }
    #[test]
    fn lift_hand_survives_roundtrip_and_keeps_exterior() {
        for (id, ends) in [
            ("PS0700", ["50.04.412", "50.04.413"]),
            ("PS0714", ["50.04.418", "50.04.419"]),
            ("464454", ["464455", "464458"]),
            ("4644601", ["4644552", "4644582"]),
            ("464460", ["464462", "464465"]),
            ("Premax HS139", ["HFS33.5 S139", "HFS33.5 V139"]),
            ("Premax HS114", ["HFS33.5 S114", "HFS33.5 V114"]),
        ] {
            let mut k = sample(id);
            k.frame.frame_depth = profile_depth(id);
            let r = assembly(&k, &[], false, false).unwrap();
            k.frame.edges[3].slide_left = true;
            let k: Kozijn = serde_json::from_str(&serde_json::to_string(&k).unwrap()).unwrap();
            let l = assembly(&k, &[], false, false).unwrap();
            assert!(l.slide_left);
            assert_eq!(l.split + r.split, l.length);
            assert_eq!(l.runoff, r.runoff);
            assert!(l.runoff[1][1] - l.runoff[0][1] > 60., "{id}");
            if id == "Premax HS139" {
                assert!((l.runoff[1][0] - l.runoff[0][0] - 5.64).abs() < 0.01);
            }
            for (i, code) in ends.iter().enumerate() {
                assert_eq!(l.blocks[i].article, *code);
            }
            let t = l.track.unwrap();
            assert!(t.rollers.iter().all(|v| *v > t.span[0] && *v < l.split));
            assert!(t.rail.iter().all(|p| p[1] >= 0. && p[1] <= l.depth));
        }
    }
    #[test]
    fn additional_series_and_mounting_patterns() {
        for id in [
            "Premax BI51",
            "Premax BI57",
            "Premax MBI51",
            "Premax MBI57",
            "Premax DBI57",
            "Premax FOCUS BU67",
            "Premax FOCUS BI51",
            "Premax FOCUS BI57",
            "Premax BI51 hoog",
            "Premax BU67 hoog",
            "Premax BU69",
            "Premax BU72",
            "Premax LBI51",
            "Premax LBI52",
            "Premax LBI57",
            "Trimax LBI52",
            "Trimax LBI57",
            "Trimax DBI57",
            "Trimax BU72",
            "PS0200",
            "PS0300",
            "PS0400",
            "PS1100",
            "4644051",
            "464405",
            "4644055",
            "4644061",
            "464406",
            "4644065",
        ] {
            let d = compute_2d_geometry(&sample(id)).dts.unwrap();
            assert!(d.issue.is_none(), "{id} {:?}", d.issue);
            assert_eq!(d.blocks.len(), 2, "{id}");
            assert!(!d.release_holds.is_empty(), "{id}");
            assert!(d.runoff[1][0] > d.runoff[0][0], "{id}");
            assert_eq!(
                d.chambers.len(),
                if id.starts_with("PS") {
                    2
                } else if id.starts_with("Trimax") {
                    3
                } else {
                    0
                }
            );
            for b in &d.blocks {
                for [x, z] in b.axes.iter().copied() {
                    let mut inside = false;
                    for (l, r) in b.plan.iter().zip(b.plan.iter().cycle().skip(1)) {
                        if (l[1] < z) != (r[1] < z)
                            && x - b.x < l[0] + (z - l[1]) * (r[0] - l[0]) / (r[1] - l[1])
                        {
                            inside = !inside;
                        }
                    }
                    assert!(inside, "{id} {x} {z}");
                }
            }
            if let Some(flow) = d.drain {
                assert!(d.outward);
                assert_eq!(flow.inlet[0], d.height - 23.);
                assert_eq!(d.bores[0].top, d.height - 35.);
                assert!(flow.positions.windows(2).all(|p| p[1] - p[0] <= 300.01));
            }
        }
    }
    #[test]
    fn drill_origins_and_finished_lengths() {
        let mut k = sample("4644015");
        let d = compute_2d_geometry(&k).dts.unwrap();
        assert_eq!(d.blocks[0].article, "464412");
        assert_eq!(d.blocks[1].article, "464413");
        assert_eq!(d.blocks[1].x, 983.);
        assert_eq!(d.bores[0].diameter, 25.);
        assert_eq!(d.anchors.len(), 4);
        assert_eq!(d.anchors[0], 167.);
        assert_eq!(d.anchors[3], 883.);
        assert!(d.section.contains(&[14., 15.]));
        let p = compute_production_data(&k);
        assert_eq!(
            p.cut_list
                .iter()
                .find(|c| c.member_type == MemberType::FrameLeft)
                .unwrap()
                .net_length_mm,
            2186.
        );
        assert!(p
            .bom
            .iter()
            .any(|b| b.description.contains("464440") && b.quantity == 4.));
        k.frame.frame_depth = 150.;
        assert!(compute_2d_geometry(&k).dts.unwrap().issue.is_some());
    }
    #[test]
    fn central_neut_and_roundtrip() {
        let mut k = sample("464407");
        k.frame.outer_width = 2050.;
        k.add_column(900.);
        let k: Kozijn = serde_json::from_str(&serde_json::to_string(&k).unwrap()).unwrap();
        let g = compute_2d_geometry(&k);
        let d = g.dts.unwrap();
        assert!(d.issue.is_none());
        assert_eq!(d.blocks.len(), 3);
        assert_eq!(d.blocks[1].article, "464625");
        assert_eq!(d.blocks[1].x, g.v_dividers[0].x);
        assert!(d.bores.is_empty());
        assert_eq!(
            compute_production_data(&k)
                .cut_list
                .iter()
                .find(|c| c.member_type == MemberType::DividerV)
                .unwrap()
                .net_length_mm,
            2186.
        );
    }
    #[test]
    fn selection_and_direction() {
        let mut k = sample("464400");
        assert!(k
            .frame
            .set_edge_config(0, r#"{"dtsArticle":"464400"}"#)
            .is_err());
        assert!(k
            .frame
            .set_edge_config(3, r#"{"dtsArticle":"wrong"}"#)
            .is_err());
        k.cells[0].panel_type = crate::kozijn::PanelType::Door;
        k.cells[0].opening_direction = Some(crate::kozijn::OpeningDirection::Outward);
        assert!(compute_2d_geometry(&k).dts.unwrap().issue.is_some());
    }
    #[test]
    fn supplier_axes_and_lengths() {
        for (id, h, start) in [
            ("Premax BU67", 52., 84.),
            ("Trimax BU67", 52., 84.),
            ("PS0100", 55., 90.),
        ] {
            let k = sample(id);
            let g = compute_2d_geometry(&k);
            let d = g.dts.unwrap();
            assert_eq!(g.frame_rects[1].height, h);
            assert_eq!(g.cell_rects[0].rect.height, 2350. - 67. - h);
            assert_eq!(d.timber_start, start);
            if id == "PS0100" {
                assert_eq!(d.blocks[0].axes, [[33.5, 30.], [33.5, 92.]]);
                assert_eq!(d.anchors[0], 50.);
            } else {
                assert_eq!(d.blocks[0].axes, [[25., 28.5], [33.5, 85.5]]);
                assert_eq!(d.blocks[1].axes, [[1025., 28.5], [1016.5, 85.5]]);
                assert!(d.anchors.windows(2).all(|p| p[1] - p[0] <= 400.));
                assert_eq!(d.pilot, None);
            }
            let data = compute_production_data(&k);
            let jamb = data
                .cut_list
                .iter()
                .find(|c| c.member_type == MemberType::FrameRight)
                .unwrap();
            assert_eq!(jamb.net_length_mm, 2350. - 67. - start);
            assert!(!data.bom.iter().any(|b| b.description.contains("464440")));
        }
    }
    #[test]
    fn dts_drainage_is_specific_to_bi() {
        for (id, h) in [("464400", 22.1), ("4644015", 24.3)] {
            let d = compute_2d_geometry(&sample(id)).dts.unwrap();
            let f = d.drain.unwrap();
            assert!((f.outlet[0] - h).abs() < 0.05);
            assert_eq!(f.positions[0], 80.);
            assert!(f.positions.windows(2).all(|p| p[1] - p[0] <= 300.));
        }
        assert!(compute_2d_geometry(&sample("464407"))
            .dts
            .unwrap()
            .drain
            .is_none());
    }
}
