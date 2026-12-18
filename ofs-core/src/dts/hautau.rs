//! HAUTAU 500436D, schema A only. Never apply TT machining to third-party sills.
use super::{special::Track, Assembly, Block};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
pub const ID: &str = "ATRIUM HS330 TT2.1";
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Section {
    pub body: Vec<Vec<[f64; 2]>>,
    pub support: Vec<Vec<[f64; 2]>>,
    pub rail: Vec<[f64; 2]>,
    pub sha: String,
}
pub fn section() -> &'static Section {
    static DATA: OnceLock<Section> = OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(include_str!("tt21.json")).expect("TT2.1"))
}
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Hardware {
    pub fb: f64,
    pub fh: f64,
    pub gh: f64,
    pub size: u16,
    pub handle_x: f64,
    pub drive: f64,
    pub rod: f64,
    pub sill: f64,
    pub build_up: f64,
    pub tread: f64,
    pub bore: Vec<[f64; 2]>,
    pub bolts: Vec<f64>,
    pub optional: Vec<f64>,
    pub support: Vec<Vec<[f64; 2]>>,
    pub sha: String,
    pub items: Vec<String>,
    pub drain_sample: [Vec<f64>; 2],
}
fn stations(length: f64, offset: f64) -> Vec<f64> {
    let run = length - 2. * offset;
    let n = (run / 400.).ceil().max(1.) as usize;
    (0..=n)
        .map(|i| offset + run * i as f64 / n as f64)
        .collect()
}
pub fn configure(a: &mut Assembly, height: f64, full: bool) {
    a.supplier = "HAUTAU".into();
    a.series = "HS330".into();
    a.height = 50.;
    a.timber_start = 50.;
    a.seal = 0.;
    a.pilot = None;
    a.fixing = "Opgezette stijl / 6 x D7 per zijde volgens mal".into();
    let w = a.length;
    let fb = w / 2. - 15.;
    let fh = height - 118.;
    if !(740. ..=3235.).contains(&fb) || !(1200. ..=2700.).contains(&fh) {
        a.issue = Some("ATRIUM schema A vereist buitenmaat B1510-6500 x H1318-2818 mm.".into());
        return;
    }
    let left = a.slide_left;
    let sign = if left { 1. } else { -1. };
    let x = if left { 61. } else { w - 61. };
    let handle_x = x + sign * 45.5;
    let (size, gear, c, extra) = if fh <= 1800. {
        (180, 184307, 1000., vec![600.])
    } else if fh <= 2100. {
        (210, 184313, 1600., vec![750., 1200.])
    } else if fh <= 2400. {
        (240, 184319, 1900., vec![750., 1200.])
    } else {
        (270, 184325, 2200., vec![750., 1200.])
    };
    let gh = if size == 180 { 410. } else { 1010. };
    let rod_id = if fb <= 1500. {
        184578
    } else if fb <= 2000. {
        184581
    } else if fb <= 2500. {
        184584
    } else {
        184587
    };
    let sliding = if left {
        [61., 61. + fb]
    } else {
        [w - 61. - fb, w - 61.]
    };
    let fixed = [w - sliding[1], w - sliding[0]];
    let direction = if left {
        "Schuif links / vast rechts"
    } else {
        "Vast links / schuif rechts"
    };
    let support = w / 2. - 81.5;
    let mut bolts = vec![250., c];
    if full {
        bolts.extend(&extra);
        bolts.sort_by(f64::total_cmp);
    }
    let mut items = vec![
        "302311 / set loopwagens HS330".into(),
        format!("301642 / HO125 schema A / {} sluitpennen", bolts.len()),
        format!("{gear} / EV1 gr. {size} / lengte {} mm", fh - 114.),
        format!("{rod_id} / verbindingsstang {} mm", fb - 680.),
        "246227 / LM F1 met kom, zonder cilinder".into(),
        format!("LS23 + FS1 / elk {} mm", w - 113.),
        format!("Opbouw en adapter / elk {support} mm"),
        format!("Loopvlakbescherming {} mm", w / 2. - 102.5),
        "Wagens / 5 x 5x50 en 2 x 4x30 / koppeling M5x12".into(),
        "Sluiting / 8 x 5x50 / dorpel 12 x 6,3x120".into(),
    ];
    if full {
        items.push(format!(
            "Extra sluitpennen / {} stuks controleren",
            extra.len()
        ));
    }
    let s = section();
    a.hardware = Some(Hardware {
        fb,
        fh,
        gh,
        size,
        handle_x,
        drive: fh - 114.,
        rod: fb - 680.,
        sill: w - 10.,
        build_up: support,
        tread: w / 2. - 102.5,
        bore: vec![[gh - 40., 12.], [gh, 20.], [gh + 40., 12.]],
        bolts,
        optional: extra,
        support: s.support.clone(),
        sha: s.sha.clone(),
        items,
        // 500300 revision 0 is a separate two-track support detail, not a machining order.
        drain_sample: [stations(support, 20.), stations(support, 50.)],
    });
    a.split = w / 2.;
    // The TT body alone has no exposed discharge line in the fixed field.
    a.runoff = [[0.; 2]; 2];
    a.chambers = s.body[1..].to_vec();
    for u in [0., w - 56.] {
        a.blocks.push(Block {
            article: "Opgezette stijl".into(),
            x: u,
            width: 56.,
            plan: vec![[0., 0.], [56., 0.], [56., 164.], [0., 164.]],
            axes: vec![],
        });
    }
    a.track = Some(Track {
        direction: direction.into(),
        source: "500436D / FS1 / hout 68-28".into(),
        rail: s.rail.clone(),
        span: [56.5, w - 56.5],
        axis: 127.,
        crest: 65.,
        sliding,
        fixed,
        rollers: [x + sign * 170., x + sign * (fb - 170.)],
        strip: vec![],
        fixing: "LS23 inklemmen. Inkeping binnen. Controleer afdichting en eindspeling.".into(),
        drainage: "500300 is een aparte boorreferentie voor tweesporig opbouwprofiel.".into(),
    });
    a.instructions = vec![
        format!("Schema A / {direction}"),
        "500436D en 60218. Stijlen opgezet. Geen losse neuten.".into(),
    ];
    a.release_holds = vec![
        "Alleen controle. Contouren uit vector-PDF. Geen machinebestand.".into(),
        "Dornmaat 45,5 op vleugel, 37,5 op kast. Controleer mal en nulpunt.".into(),
        "Controleer wagenassen, kopse frezing, massa tot 330 kg en sluitpunten op de order.".into(),
        "Geen afvoerboring uit 500300 overgezet op de basisdorpel.".into(),
    ];
}

#[cfg(test)]
mod tests {
    use crate::{dts::assembly, kozijn::Kozijn};
    #[test]
    fn tt_schema_a_mirrors_and_checks_limits() {
        for (fh, size, upper) in [
            (1200., 180, 1000.),
            (1800., 180, 1000.),
            (1801., 210, 1600.),
            (2101., 240, 1900.),
            (2700., 270, 2200.),
        ] {
            for left in [false, true] {
                let mut k = Kozijn::new("TT", "A", 1800., fh + 118.);
                k.frame.frame_width = 56.;
                k.frame.frame_depth = 164.;
                k.frame.set_edge_config(3,"{}").unwrap();
                let e = &mut k.frame.edges[3];
                e.dts_article = Some(super::ID.into());
                e.slide_left = left;
                e.extra_locks = true;
                let a = assembly(&k, &[], false, false).unwrap();
                let h = a.hardware.unwrap();
                assert_eq!(h.size, size);
                assert_eq!(h.handle_x, if left { 106.5 } else { 1693.5 });
                assert_eq!(h.bolts.last(), Some(&upper));
                assert_eq!((h.fb, h.fh, h.rod, h.drive), (885., fh, 205., fh - 114.));
                assert_eq!(h.bore[2][0] - h.bore[0][0], 80.);
                for row in h.drain_sample {
                    assert!(row.windows(2).all(|p| p[1] - p[0] <= 400.));
                }
                k.frame.outer_width = 1509.;
                assert!(assembly(&k, &[], false, false).unwrap().issue.is_some());
            }
        }
    }
}
