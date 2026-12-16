//! Special door sills. End plans are local to the jamb, including projections.
use super::{cad, Assembly, Block};

pub fn profile_depth(id: &str) -> f64 {
    match id {
        super::hautau::ID => 164.,
        "464460" => 144.,
        "464454" => 122.,
        "4644601" => 139.,
        _ => cad::get(id).map_or(114., |c| c.depth),
    }
}
pub fn is_lift(id: &str) -> bool {
    matches!(
        id,
        super::hautau::ID
            | "PS0700"
            | "PS0714"
            | "Premax HS114"
            | "Premax HS139"
            | "464460"
            | "464454"
            | "4644601"
    )
}
pub fn mixed(id: &str) -> bool {
    matches!(
        id,
        "464405 BI-BU" | "464405 BU-BI" | "464406 BI-BU" | "464406 BU-BI"
    )
}
pub fn base(id: &str) -> &str {
    if mixed(id) {
        id.split_once(' ').unwrap().0
    } else {
        id
    }
}
pub fn opening_outward(id: &str, left: bool) -> bool {
    if mixed(id) {
        id.ends_with("BU-BI") == left
    } else {
        super::outward(id)
    }
}

pub fn dts_lift_profile(id: &str) -> Option<(&'static str, Vec<[f64; 2]>)> {
    let (a, h) = match id {
        "464460" => (89.5, 43.5),
        "464454" => (73., 44.9),
        "4644601" => (84., 44.),
        _ => return None,
    };
    let d = profile_depth(id);
    Some((
        "HS",
        vec![
            [0., 0.],
            [h, 0.],
            [51., a],
            [63., a],
            [63., a + 42.],
            [67., a + 42.],
            [67., d],
            [0., d],
        ],
    ))
}

pub fn dts_lift(a: &mut Assembly) {
    let d = a.depth;
    let (lip, ids) = if d == 144. {
        (12.5, ["464463", "464464"])
    } else if d == 122. {
        (7., ["464456", "464457"])
    } else {
        (13., ["4644562", "4644572"])
    };
    a.fixing = "HS-bevestiging volgens order".into();
    a.pilot = None;
    a.depths = [30., d - 30.];
    a.split = a.length / 2.;
    a.instructions = vec![
        format!("DTS HS 67 x {d}, vaste deur links en schuifdeur rechts. Neutuitsteek 9 mm."),
        "Controleer looprail, afvoer, houtboring en zitting met het HS-beslag.".into(),
    ];
    a.release_holds
        .push("Maatmodel uit DTS HS-neutoverzicht. Geen boor- of railprogramma.".into());
    for (i, x) in [0., a.length - 67.].into_iter().enumerate() {
        let z = if i == 0 { lip } else { d - lip - 42. };
        let mut plan = vec![
            [0., 0.],
            [67., 0.],
            [67., z],
            [76., z],
            [76., z + 42.],
            [67., z + 42.],
            [67., d],
            [0., d],
            [0., d - 15.],
            [10., d - 15.],
            [10., 15.],
            [0., 15.],
        ];
        if i == 1 {
            for p in &mut plan {
                p[0] = 67. - p[0];
            }
            plan.reverse();
        }
        a.blocks.push(Block {
            article: ids[i].into(),
            x,
            width: 67.,
            plan,
            axes: vec![[x + 33.5, 30.], [x + 33.5, d - 30.]],
        });
    }
}

// DTS BU67/72 sheet 2. First build BI on the left and BU on the right,
// then reflect the entire intermediate plan for the reverse transition.
pub fn exchange(a: &mut Assembly) {
    let bi_left = a.article.ends_with("BI-BU");
    let bu72 = a.series == "BU72";
    let depth = if bu72 { 72. } else { 67. };
    let end = if bi_left { 0 } else { 2 };
    let mut b = super::block("BI57", a.blocks[end].x, 67., end);
    b.article = match (bu72, bi_left) {
        (false, true) => "464470",
        (false, false) => "464472",
        (true, true) => "464560",
        (true, false) => "464562",
    }
    .into();
    a.blocks[end] = b;
    let middle = &mut a.blocks[1];
    let w = middle.width;
    let ids = match (bu72, w == 90.) {
        (false, false) => ["464471", "464473"],
        (false, true) => ["464475", "464477"],
        (true, false) => ["464561", "464563"],
        (true, true) => ["464565", "464567"],
    };
    middle.article = ids[usize::from(!bi_left)].into();
    middle.plan = vec![
        [0., 0.],
        [w - 23., 0.],
        [w - 23., 19.],
        [w - 17., 19.],
        [w - 17., depth],
        [w, depth],
        [w, 114.],
        [17., 114.],
        [17., 57.],
        [0., 57.],
    ];
    if !bi_left {
        for p in &mut middle.plan {
            p[0] = w - p[0];
        }
        middle.plan.reverse();
    }
    a.instructions.push(format!(
        "Wisselneut {}. Links en rechts volgens buitenaanzicht.",
        middle.article
    ));
    a.release_holds
        .push("Controleer inzetprofiel en waterafvoer in het BI57-vak op de BU-dorpel.".into());
    // The BU drainage reference only applies to the BU field.
    let x = middle.x;
    if let Some(flow) = &mut a.drain {
        flow.positions
            .retain(|p| if bi_left { *p > x + w } else { *p < x });
    }
}

pub fn adapt(a: &mut Assembly, error: &mut Option<&'static str>) {
    let c = a.cad.as_ref().unwrap();
    if c.right.is_empty() {
        return;
    }
    let d = a.depth;
    let last = a.blocks.last_mut().unwrap();
    last.plan = cad::points(&c.right, false);
    if a.lift {
        a.split = a.length / 2.;
        if let Some(iso) = a.isostone.as_mut() {
            let wide = d == 139.;
            a.depths = if wide { [36., 103.] } else { [30., 92.] };
            iso.screw_seats = [if wide { 31.048 } else { 31.75 }, 46.];
            iso.neut_screw = "50.04.377 RVS 4,5x70".into();
            iso.end_set = Some(if wide { "50.04.206" } else { "50.04.207" }.into());
            for b in &mut a.blocks {
                b.axes = a.depths.iter().map(|z| [b.x + 33.5, *z]).collect();
            }
            a.instructions[2] = format!(
                "Neutschroef 50.04.377 op Z{} ter controle. Vast links, schuif rechts.",
                iso.auxiliary_z[0]
            );
            a.instructions[4] =
                "Vulstrip 42 x 4 indicatief. Controleer positie, rail en vrije afvoer.".into();
            a.instructions[5] = format!("{} / PE35 {}.", c.source, iso.end_set.as_deref().unwrap());
        } else {
            a.fixed_section = cad::points(&c.fixed, true);
            a.split += 39.;
            a.height = 56.;
            a.depths = [(d - 57.) / 2., (d + 57.) / 2.];
            for (i, b) in a.blocks.iter_mut().enumerate() {
                b.article = format!("HFS33.5 {}{d}", if i == 0 { "V" } else { "S" });
                b.axes = a.depths.iter().map(|z| [b.x + 33.5, *z]).collect();
            }
            a.instructions[2] = format!(
                "HFS33.5. Vast links tot X{:.1}, schuif rechts. Controleer overgang.",
                a.split
            );
            a.instructions[4] =
                "Doorsnede vast H56 op montageblad 2, schuif H52 op montageblad 1.".into();
            a.release_holds[0] = format!(
                "CAD-voet {}, stijl {d}. Overgang uit voorbeeld L1800, controleer order.",
                d + 2.
            );
        }
        a.release_holds.push(
            "Controleer vakverdeling, looprail, beslag, afwatering en ondersteuning per pui."
                .into(),
        );
        return;
    }
    if a.article.contains("Hybride") {
        let bu = a.outward;
        a.height = if bu { 67. } else { 66.594 };
        a.timber_start = if bu { 69. } else { 75. };
        let h = if bu { 67. } else { 47. };
        a.backing = vec![
            [3., 76.],
            [h, 76.],
            [h, 114.],
            [0., 114.],
            [0., 80.],
            [3., 80.],
        ];
        for (i, b) in a.blocks.iter_mut().enumerate() {
            let mid = i > 0 && b.x + b.width < a.length;
            b.axes = vec![[b.x + b.width / 2., 28.5]];
            b.article = match (bu, mid) {
                (true, true) => "HBUTN",
                (false, true) => "HBITN",
                (true, false) => "HBU33.5",
                (false, false) => "HBI33.5",
            }
            .into();
            if mid {
                let w = b.width;
                b.plan = if bu {
                    vec![[17., 0.], [w - 17., 0.], [w - 17., 72.], [17., 72.]]
                } else {
                    vec![
                        [0., 0.],
                        [w, 0.],
                        [w, 62.],
                        [w - 17., 62.],
                        [w - 17., 76.],
                        [17., 76.],
                        [17., 62.],
                        [0., 62.],
                    ]
                };
            }
        }
        a.instructions[1] = format!(
            "Hybride. Hout vanaf H{} incl. manchet 2. Controleer aansluiting.",
            a.timber_start
        );
        a.instructions[2] = "1 montageas per neut op Z28,5. Achterhout vanaf Z76 tot Z114.".into();
        a.instructions[4] =
            "Controleer kitvoeg, afwatering en aansluiting van de houten binnenzijde.".into();
        a.release_holds.push(
            "Houten aanvulling en middenneut zijn maatmodellen. Controleer mal en profieloverlap."
                .into(),
        );
        if a.fixing == "MaxFix" {
            *error = Some("Kies een lamellenplug of Plug 140 voor Trimax Hybride.");
        }
        return;
    }
    if a.series.starts_with("KAI") {
        if a.length > 2150. {
            *error = Some("KAI variabel maximaal 2150 mm.")
        }
        a.release_holds[0] = "Voet 116 in 2D, 114 in 3D. Controleer voet en PBI-patroon.".into();
        if a.series == "KAI57" {
            a.release_holds
                .push("KAI57 heeft 57 in CAD, tabel 2025 noemt 51. Controleer sponning.".into());
        }
        a.instructions[4] = "Kegro Aquasafe, B3 9 x 8. Fabrieksafvoer controleren.".into();
        a.release_holds.push(
            "KAI-gaten ontbreken in CAD. Controleer boormal en sponningmaat per order.".into(),
        );
    } else if d != 114. {
        a.release_holds[0] = format!(
            "Voet {}, stijldiepte {d}. Geen bevestigingsassen zonder dieptespecifieke mal.",
            d + 2.
        );
        for b in &mut a.blocks {
            b.article = format!(
                "{} D{d}",
                if b.x == 0. {
                    "Links"
                } else if b.x + b.width == a.length {
                    "Rechts"
                } else {
                    "Tussen"
                }
            );
            b.axes.clear();
        }
        a.instructions[2] =
            "Controleer de boormal voor de gekozen stijldiepte. Geen gaten uitgezet.".into();
    }
}

/// Coordinates shared by the assembly view, cutting list and inspection sheets.
/// Running gear at quarter points is a clearance illustration only.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub direction: String,
    pub source: String,
    pub rail: Vec<[f64; 2]>,
    pub span: [f64; 2],
    pub sliding: [f64; 2],
    pub fixed: [f64; 2],
    pub axis: f64,
    pub crest: f64,
    pub rollers: [f64; 2],
    pub strip: Vec<[f64; 2]>,
    pub fixing: String,
    pub drainage: String,
}

pub fn finish_lift(a: &mut Assembly) {
    let left = a.slide_left;
    let direction = if left {
        "Schuif links / vast rechts"
    } else {
        "Vast links / schuif rechts"
    };
    let d = a.depth;
    let bu = a.isostone.is_some();
    let dts = a.supplier == "DTS";
    if left {
        a.split = a.length - a.split;
        if let Some(c) = a.cad.as_mut() {
            if bu {
                c.end = c.reverse[0].clone();
                c.right = c.reverse[1].clone();
                for i in 0..2 {
                    let code = c.reverse_codes[i];
                    c.codes[i * 2] = code;
                    a.blocks[i].article = format!("50.04.{code}");
                }
            } else {
                let mirror = |p: &[[f64; 3]]| p.iter().map(|[x, z, b]| [67. - x, *z, -b]).collect();
                (c.end, c.right) = (mirror(&c.right), mirror(&c.end));
                let (l, r) = a.blocks.split_at_mut(1);
                std::mem::swap(&mut l[0].article, &mut r[0].article);
            }
            a.blocks[0].plan = cad::points(&c.end, false);
            a.blocks[1].plan = cad::points(&c.right, false);
        } else {
            let ids = match a.article.as_str() {
                "464454" => ["464455", "464458"],
                "4644601" => ["4644552", "4644582"],
                _ => ["464462", "464465"],
            };
            let (l, r) = a.blocks.split_at_mut(1);
            std::mem::swap(&mut l[0].plan, &mut r[0].plan);
            for (b, id) in a.blocks.iter_mut().zip(ids) {
                b.article = id.into();
                for p in &mut b.plan {
                    p[0] = 67. - p[0];
                }
                b.plan.reverse();
            }
        }
    }
    let mut strip = vec![];
    let (source, axis, crest, fixing, rail) = if bu {
        let wide = d == 139.;
        let (z, width) = if wide { (81.5, 45.) } else { (67., 42.) };
        strip = vec![[51., z], [55., z], [55., z + width], [51., z + width]];
        a.instructions[2] = format!(
            "{} / 50.04.377 Z{} ter controle.",
            direction,
            a.isostone.as_ref().unwrap().auxiliary_z[0]
        );
        a.instructions[4] = format!(
            "DPS201R met vulstrip {width} x 4 alleen bij vast glas. Controleer aansluiting."
        );
        (
            if wide {
                "BUVA 1399 D01 SE1"
            } else {
                "BUVA 1399 D01 SE4"
            },
            if wide { 105.55 } else { 88.05 },
            62.9,
            "Pos. 15 SPPK RVS 4x20 / 21.81.832. Hartafstanden volgens order.",
            cad::points(&a.cad.as_ref().unwrap().rail, true),
        )
    } else if dts {
        a.instructions[0] = format!("{} / DTS HS 67 x {d}. Neutuitsteek 9 mm.", direction);
        a.fixing = "DTS Torx 464440 en plug 464441 (controle)".into();
        let z = match a.article.as_str() {
            "464454" => 73.,
            "4644601" => 84.,
            _ => 89.5,
        };
        let rail = cad::points(
            &[
                [z, 63., 0.],
                [z + 42., 63., 0.],
                [z + 42., 67., 0.],
                [z + 23.5, 67., 0.],
                [z + 23.5, 69., 1.],
                [z + 18.5, 69., 0.],
                [z + 18.5, 67., 0.],
                [z, 67., 0.],
            ],
            true,
        );
        (
            "DTS HS blad 2 / lage rail schematisch",
            z + 21.,
            71.5,
            "Houder 406080 bij hoge rail. Code 464461 ook op vullat. Controleer order.",
            rail,
        )
    } else {
        a.instructions[2] = format!("HFS33.5 / {direction}. Overgang X{:.1}.", a.split);
        a.instructions[4] = "Schuif H52 op blad 2. Beide doorsneden op HS-blad.".into();
        let mut r = cad::get("Premax HS139").unwrap().rail.clone();
        let offset = if d == 114. { 19. } else { 0. };
        for p in &mut r {
            p[0] -= offset;
        }
        (
            if d == 114. {
                "R19 HS139 op HS114 / aanname"
            } else {
                "Holonite HS139 R19 nr. 28"
            },
            106. - offset,
            57.,
            "Controleer railbevestiging, afdichting en eindspeling met beslagleverancier.",
            cad::points(&r, true),
        )
    };
    let end = a.length - 67.;
    let (sliding, fixed) = if left {
        ([67., a.split], [a.split, end])
    } else {
        ([a.split, end], [67., a.split])
    };
    let inset = if dts { 9. } else { 0. };
    let span = if left {
        [67. + inset, end]
    } else {
        [67., end - inset]
    };
    let q = (sliding[1] - sliding[0]) / 4.;
    let drainage = if !a.fixed_section.is_empty() {
        "Afschot bij schuifdeel. Uitloop langs vaste opstand en overgang controleren."
    } else {
        "Buitenafschot vrijhouden. Controleer uitloop onder vast deel en raileinden."
    };
    a.release_holds.push(
        "Loopwagens en greep schematisch. Geen railboringen of afvoergaten vrijgegeven.".into(),
    );
    a.track = Some(Track {
        direction: direction.into(),
        source: source.into(),
        rail,
        span,
        axis,
        crest,
        rollers: [sliding[0] + q, sliding[1] - q],
        sliding,
        fixed,
        strip,
        fixing: fixing.into(),
        drainage: drainage.into(),
    });
}
