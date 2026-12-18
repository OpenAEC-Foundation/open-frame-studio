//! Order templates. X runs from closing end, Z is offset from the leaf centre.
//! Scaled drawing coordinates are review points, never machining inputs.
use super::Study;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Relief {
    pub points: Vec<[f64; 2]>,
    pub depth: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Jig {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub contours: Vec<Relief>,
    pub reference: String,
    pub fb: f64,
    pub system: String,
    pub depth: f64,
    pub stile: f64,
    pub axes: [f64; 4],
    /// Begin from closing end, length, width, depth. Centred slots.
    pub pockets: Vec<[f64; 4]>,
    /// X, transverse offset, diameter, total depth from leaf underside.
    pub drills: Vec<[f64; 4]>,
}
#[derive(Default, Debug, Clone, Serialize, Deserialize)]
pub struct Tooling {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub contours: Vec<Relief>,
    pub notes: Vec<String>,
    pub locks: Vec<f64>,
    pub optional: Vec<f64>,
    pub axes: Vec<f64>,
    pub review: Vec<f64>,
    pub pockets: Vec<[f64; 4]>,
    pub drills: Vec<[f64; 4]>,
    pub origin: String,
    pub hold: Vec<String>,
}
pub fn reference(h: &Study) -> Tooling {
    let mut t = Tooling::default();
    let fb = h.input.fb;
    let fh = h.input.fh;
    match h.input.system.as_str() {
        "gu" => {
            t.notes =
                vec!["GU-934 / boormal 6-39690-01-0-0 voor voor- en achterwagen".into(),
 "GU tekening 09.05.2018 isometrisch. Controleer aanslag en afstandstuk op order.".into(),
 "PZ 6-30021-24 / maat B 980, maat A 1450 vanaf onderste sluitpen".into()];
            t.origin = "GU / vanaf onderste pen, absolute hoogte ontbreekt".into();
            t.locks = vec![0., 980., 1450.];
            t.hold
                .push("Neutrale houtbladen 0-48511-FJ, 0-48512-FJ en 0-48567-FJ ontbreken.".into());
        }
        "si" => {
            let (top, optional) = if fh <= 1775. {
                (1000., vec![600.])
            } else if fh <= 2275. {
                (1600., vec![750., 1200.])
            } else {
                (1900., vec![750., 1200.])
            };
            t.locks = vec![250., top];
            t.optional = optional;
            t.origin = "Schema A / referentielijn afb. 21, blad 27".into();
            t.notes = vec![
                "Greep PABB0170-52101 + PALB0070-30001 / D12 en D20".into(),
                "Buitenkom 141373 / frees D20, kopieerring D27, diep 12".into(),
                "Sluitpenmal 155066 / D10, bij hardhout D11 volgens blad 26-27".into(),
                "Hoek ECO PASS B203 / PABB5050-00001 D6,5 / dieptestops zie afb. 7".into(),
                format!(
                    "Stang {} / lengte {:.1} / 2 x pen 6 x 16",
                    if fb <= 1500. {
                        719282
                    } else if fb <= 2000. {
                        719480
                    } else if fb <= 2500. {
                        719497
                    } else {
                        719725
                    },
                    fb - 620.
                ),
            ];
            t.hold
                .push("Controleer H48.HS_HZS103DE en afkortmaat. Blad 6 en 23 wijken af.".into());
        }
        "ro" => {
            let a = h.mills.unwrap()[0];
            t.origin = "Looprailvlak / standaard zonder sluitnokken, blad 92".into();
            t.locks = vec![251., 608., 1209., if fh <= 2200. { 1601. } else { 1906. }];
            if fh > 2600. {
                t.locks.push(2425.)
            }
            // tools/roto_review.py, IMO 324 DE v1 s20a1287-900 p80.
            t.axes = vec![a - 274.4, a - 124.4, fb - 272.1, fb - 122.1];
            t.review = vec![a - 332.5, a - 243.5, a - 181.5, fb - 241.2, fb - 179.2];
            t.notes = vec![
                "s20a1287-900 / 22 breed, R11 / voor open aan sluitzijde".into(),
                "Alleen 840245 met adapter / IMO 324 DE v1 / geen 899520 of 899522".into(),
                "Wagens 5 x ST4,2 / voorboor D3,5 / schroeflengte volgens versterking".into(),
                "Sluitpen 2 x ST4,2 per positie / voorboor D3,5 / geen DesignLocking".into(),
                "Steunblokken 762901 / twee voor en een achter / controleer blad 87".into(),
            ];
            if ![7.5, 16., 19., 20.5, 23., 25., 30.].contains(&h.input.packer) {
                t.hold.push(
                    "Onderlegger niet in tabel blad 37. Controleer artikel en systeem.".into(),
                );
            }
            if let Some([w, d]) = h.input.mount.as_ref().and_then(|o| o.roller_slot) {
                if w == 22. {
                    t.pockets = vec![[0., a, w, d], [fb - 425., 365., w, d]];
                }
            }
        }
        _ => {}
    }
    t
}
fn validate_reliefs(jig: &Jig, pockets: &[[f64; 4]]) -> Result<(), String> {
    let err =
        "Vrije contour raakt een bewerking of verbinding, is ongeldig of ligt buiten het profiel.";
    if jig.contours.len() > 8 {
        return Err(err.into());
    }
    let mut occupied: Vec<_> = pockets
        .iter()
        .map(|[x, l, w, _]| (*x, x + l, -w / 2., w / 2.))
        .collect();
    for cut in &jig.contours {
        let p = &cut.points;
        let n = p.len();
        if !(3..=128).contains(&n) || !(0.1..jig.stile - 2.).contains(&cut.depth) {
            return Err(err.into());
        }
        let (mut a, mut b, mut c, mut d) = (jig.fb, 0_f64, jig.depth, -jig.depth);
        let mut area = 0.;
        let cross = |[x, y]: [f64; 2], [u, v]: [f64; 2], [s, t]: [f64; 2]| {
            (u - x) * (t - y) - (v - y) * (s - x)
        };
        for i in 0..n {
            let [x, y] = p[i];
            let next = p[(i + 1) % n];
            if !(jig.stile + 1. ..jig.fb - jig.stile - 1.).contains(&x)
                || !(y.abs() < jig.depth / 2. - 1.)
                || (next[0] - x).hypot(next[1] - y) < 0.01
                || cross(p[i], next, p[(i + 2) % n]).abs() < 1e-8
            {
                return Err(err.into());
            }
            a = a.min(x);
            b = b.max(x);
            c = c.min(y);
            d = d.max(y);
            area += x * next[1] - y * next[0];
            for j in i + 2..n {
                if i == 0 && j == n - 1 {
                    continue;
                }
                let q = p[j];
                let r = p[(j + 1) % n];
                if cross(p[i], next, q) * cross(p[i], next, r) <= 0.
                    && cross(q, r, p[i]) * cross(q, r, next) <= 0.
                    && x.min(next[0]) <= q[0].max(r[0])
                    && x.max(next[0]) >= q[0].min(r[0])
                    && y.min(next[1]) <= q[1].max(r[1])
                    && y.max(next[1]) >= q[1].min(r[1])
                {
                    return Err(err.into());
                }
            }
        }
        if area.abs() < 0.02
            || occupied
                .iter()
                .any(|&(u, v, s, t)| a <= v && b >= u && c <= t && d >= s)
        {
            return Err(err.into());
        }
        occupied.push((a, b, c, d));
    }
    Ok(())
}
pub fn prepare(h: &mut Study, stile: f64, depth: f64) -> Result<(), String> {
    let fb = h.input.fb;
    let ro = h.input.system == "ro";
    let t = &mut h.tooling;
    let Some(jig) = h.input.mount.as_ref().and_then(|o| o.jig.as_ref()) else {
        t.hold.push(
            "Geen ordermal. Getekende assen en schroefpunten niet als boorposities gebruiken."
                .into(),
        );
        return Ok(());
    };
    if jig.reference.trim().is_empty()
        || jig.reference.chars().count() > 112
        || jig.reference.chars().any(char::is_control)
        || jig.system != h.input.system
        || jig.depth != depth
        || jig.stile != stile
        || (jig.fb - fb).abs() > 0.001
    {
        return Err("Controleer tekeningnummer, revisie en vleugelprofiel van de ordermal.".into());
    }
    if !ro {
        t.pockets = jig.pockets.clone()
    }
    if t.pockets.is_empty() || t.pockets.len() > 2 || (ro && !jig.pockets.is_empty()) {
        return Err("Controleer de wagenfrezingen op de ordermal.".into());
    }
    let mut end = 0.;
    for &[x, l, w, d] in &t.pockets {
        if x < end || l < w || w < 1. || w >= depth - 2. || d < 1. || d >= stile - 2. || x + l > fb
        {
            return Err("Frezingen overlappen of vallen buiten de onderregel.".into());
        }
        end = x + l;
    }
    if jig.axes.windows(2).any(|p| p[1] <= p[0])
        || jig.axes.iter().enumerate().any(|(i, &x)| {
            let [u, l, _, _] = t.pockets[if i < 2 { 0 } else { t.pockets.len() - 1 }];
            x <= u || x >= u + l
        })
    {
        return Err("Geef vier oplopende wielassen binnen de twee wagenzones.".into());
    }
    if jig.drills.is_empty() || jig.drills.len() > 10 || ro && jig.drills.len() != 5 {
        return Err("Controleer aantal boringen, Roto vereist vijf.".into());
    }
    for (i, &[x, z, d, b]) in jig.drills.iter().enumerate() {
        let fits = t.pockets.iter().any(|&[u, l, w, deep]| {
            let r = w / 2.;
            let dx = if u == 0. && x < r {
                0.
            } else {
                x - x.clamp(u + r, u + l - r)
            };
            x > d / 2. && x < fb - d / 2. && dx.hypot(z) + d / 2. < r && b > deep && b < stile
        });
        if !fits
            || d <= 0.
            || ro && d != 3.5
            || jig.drills[..i]
                .iter()
                .any(|&[a, c, e, _]| (a - x).hypot(c - z) <= (d + e) / 2.)
            || if ro {
                x.min(fb - x) <= b + d / 2.
            } else {
                (x - stile).abs() <= d / 2. || (fb - stile - x).abs() <= d / 2.
            }
        {
            return Err(format!("Boring {} raakt een rand, verbinding of andere boring. Controleer diameter en diepte.",i+1));
        }
    }
    validate_reliefs(jig, &t.pockets)?;
    t.contours = jig.contours.clone();
    t.axes = jig.axes.to_vec();
    t.drills = jig.drills.clone();
    t.review.clear();
    t.hold
        .push("Orderinvoer niet onafhankelijk geverifieerd. Controleer proefstuk en mal.".into());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hs_study::{calculate, Input, Mount};
    fn example() -> Study {
        calculate(&Input {
            system: "ro".into(),
            fb: 1500.,
            fh: 2100.,
            groove: 20.,
            packer: 7.5,
            mount: Some(Mount {
                clearance: None,
                datum: 20.,
                spindle: 42.,
                gu_slot: None,
                roller_slot: Some([22., 36.]),
                jig: None,
            }),
        })
    }
    #[test]
    fn no_drilling_from_scale() {
        let mut h = example();
        prepare(&mut h, 90., 76.).unwrap();
        assert_eq!(h.tooling.pockets[0], [0., 417.5, 22., 36.]);
        assert_eq!(h.tooling.review.len(), 5);
        assert_eq!(h.tooling.axes.len(), 4);
        assert_eq!(h.tooling.locks, [251., 608., 1209., 1601.]);
        assert!(h.tooling.drills.is_empty());
    }
    #[test]
    fn order_override_and_checks() {
        let jig = Jig {
            contours: vec![],
            reference: "TEST / A".into(),
            fb: 1500.,
            system: "ro".into(),
            depth: 76.,
            stile: 90.,
            axes: [100., 250., 1100., 1320.],
            pockets: vec![],
            drills: [110., 185., 276., 1190., 1350.]
                .map(|u| [u, 0., 3.5, 48.])
                .to_vec(),
        };
        let mut free = jig.clone();
        free.contours.push(Relief {
            depth: 12.,
            points: vec![[500., 0.], [520., 10.], [540., 0.], [520., -10.]],
        });
        let mut h = example();
        h.input.mount.as_mut().unwrap().jig = Some(free.clone());
        prepare(&mut h, 90., 76.).unwrap();
        assert_eq!(h.tooling.contours.len(), 1);
        free.contours[0].points.swap(1, 2);
        assert!(validate_reliefs(&free, &h.tooling.pockets).is_err());
        free.contours[0].points = vec![[250., 0.], [520., 10.], [540., 0.]];
        assert!(validate_reliefs(&free, &h.tooling.pockets).is_err());
        for index in 0..7 {
            let mut j = jig.clone();
            match index {
                0 => j.axes[1] = 500.,
                1 => j.fb = 1520.,
                2 => j.drills[1] = j.drills[0],
                3 => j.drills[0][3] = 20.,
                4 => j.drills[2][1] = 11.,
                5 => j.drills[2][0] = 49.,
                _ => j.reference.clear(),
            }
            h.input.mount.as_mut().unwrap().jig = Some(j);
            assert!(prepare(&mut h, 90., 76.).is_err());
        }
        // At X=90 and 48 mm deep the pilot clears the diagonal joint.
        let mut clear = jig.clone();
        clear.drills[2][0] = 90.;
        h.input.mount.as_mut().unwrap().jig = Some(clear);
        prepare(&mut h, 90., 76.).unwrap();
        h.input.mount.as_mut().unwrap().jig = Some(jig);
        prepare(&mut h, 90., 76.).unwrap();
        assert_eq!(h.tooling.drills.len(), 5);
        assert!(h.tooling.review.is_empty());
        assert_eq!(h.tooling.axes[0], 100.);
    }
}
