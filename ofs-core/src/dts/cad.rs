//! Source-space DXF loops are (Z,H,bulge). Only visualization approximates arcs.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;
type Path = Vec<[f64; 3]>;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Profile {
    pub source: String,
    pub sha: String,
    pub rings: Vec<Path>,
    pub end: Path,
    pub area: f64,
    #[serde(default)]
    pub mid: Path,
    #[serde(default)]
    pub wide: Path,
    #[serde(default)]
    pub codes: [u16; 4],
    #[serde(default)]
    pub aux: Option<f64>,
    #[serde(default = "standard_depth")]
    pub depth: f64,
    #[serde(default)]
    pub right: Path,
    #[serde(default)]
    pub fixed: Path,
    #[serde(default)]
    pub reverse: Vec<Path>,
    #[serde(default)]
    pub reverse_codes: Vec<u16>,
    #[serde(default)]
    pub rail: Path,
    #[serde(default)]
    pub rail_sha: String,
}
fn standard_depth() -> f64 {
    114.
}
pub fn get(id: &str) -> Option<&'static Profile> {
    static DATA: OnceLock<BTreeMap<String, Profile>> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut map: BTreeMap<String, Profile> =
            serde_json::from_str(include_str!("../sill_cad.json")).expect("DXF contours");
        let extra: BTreeMap<String, Profile> =
            serde_json::from_str(include_str!("../sill_series.json")).expect("supplier series");
        map.extend(extra);
        let special: BTreeMap<String, Profile> =
            serde_json::from_str(include_str!("../sill_special.json")).expect("special sill views");
        map.extend(special);
        map
    })
    .get(id)
}
/// Chord error at most 0.01 mm, with coordinates snapped only at floating point noise.
pub fn points(r: &[[f64; 3]], swap: bool) -> Vec<[f64; 2]> {
    let mut out = vec![];
    let mut add = |x: f64, y: f64| {
        let snap = |v: f64| (v * 1e7).round() / 1e7;
        out.push(if swap {
            [snap(y), snap(x)]
        } else {
            [snap(x), snap(y)]
        });
    };
    for (i, &[x, y, b]) in r.iter().enumerate() {
        add(x, y);
        if b.abs() < 1e-10 {
            continue;
        }
        let [u, v, _] = r[(i + 1) % r.len()];
        let k = (1. - b * b) / (4. * b);
        let cx = (x + u) / 2. - (v - y) * k;
        let cy = (y + v) / 2. + (u - x) * k;
        let radius = (x - cx).hypot(y - cy);
        let start = (y - cy).atan2(x - cx);
        let sweep = 4. * b.atan();
        let n = (sweep.abs() / (2. * (1. - 0.01 / radius).clamp(-1., 1.).acos())).ceil() as usize;
        for j in 1..n {
            let a = start + sweep * j as f64 / n as f64;
            add(cx + radius * a.cos(), cy + radius * a.sin());
        }
    }
    out
}
impl Profile {
    pub fn section(&self) -> Vec<[f64; 2]> {
        points(&self.rings[0], true)
    }
    pub fn runoff(&self) -> [[f64; 2]; 2] {
        // Find the sloping exterior before the first crest. FOCUS has a
        // circular crown, so take a local tangent rather than a full chord.
        let section = self.section();
        let mut face = None;
        let mut longest = 0.;
        // Closed DXF polylines can start on the high end of the slope (HS139).
        for (&p, &q) in section.iter().zip(section.iter().cycle().skip(1)) {
            let (mut l, mut r) = (p, q);
            if l[1] > r[1] {
                std::mem::swap(&mut l, &mut r);
            }
            let run = r[1] - l[1];
            if l[0] > 25. && l[1] < 40. && r[0] > l[0] && run > longest && r[1] < self.depth - 20. {
                longest = run;
                face = Some([l, r]);
            }
        }
        face.expect("exterior CAD face")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closed_sections_match_dxf_reference_areas() {
        let area = |p: &[[f64; 2]]| {
            p.iter()
                .enumerate()
                .map(|(i, a)| {
                    let b = p[(i + 1) % p.len()];
                    a[0] * b[1] - b[0] * a[1]
                })
                .sum::<f64>()
                .abs()
                / 2.
        };
        for (id, count, min) in [
            ("Premax BU67", 1, -2.),
            ("Trimax BU67", 4, 0.),
            ("PS0100", 3, 0.),
        ] {
            let p = get(id).unwrap();
            assert_eq!(p.rings.len(), count);
            let pts = p.section();
            let net = area(&pts)
                - p.rings
                    .iter()
                    .skip(1)
                    .map(|r| area(&points(r, true)))
                    .sum::<f64>();
            assert!((net - p.area).abs() < 0.8, "{id} {net} {}", p.area);
            assert!((pts.iter().map(|v| v[1]).fold(114., f64::min) - min).abs() < 0.0001);
            let [low, high] = p.runoff();
            assert!(high[0] > low[0] && high[1] > low[1]);
        }
    }
}
