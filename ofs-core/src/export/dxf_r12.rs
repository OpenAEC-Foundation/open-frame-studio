//! A small DXF R12 writer: closed polylines with true arcs (bulges), text and
//! layers. R12 needs no handles or object tables, so every CAM package and
//! CAD viewer reads it. Units are millimetres, y up.
use crate::curved_contour::{Contour, Segment};
use std::fmt::Write;

pub struct Dxf {
    layers: Vec<(String, u8)>,
    entities: String,
    low: [f64; 2],
    high: [f64; 2],
}

/// Layer names in R12 hold capitals, digits, - and _ only.
fn layer_name(name: &str) -> String {
    name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c.to_ascii_uppercase() } else { '_' }).take(31).collect()
}

fn plain(text: &str) -> String {
    text.chars().map(|c| match c { '×' => 'x', '·' => '-', '–' => '-', c if c.is_ascii() && !c.is_control() => c, _ => '_' }).collect()
}

impl Default for Dxf {
    fn default() -> Self {
        Self { layers: Vec::new(), entities: String::new(), low: [f64::MAX; 2], high: [f64::MIN; 2] }
    }
}

impl Dxf {
    fn layer(&mut self, name: &str, color: u8) -> String {
        let name = layer_name(name);
        if !self.layers.iter().any(|(n, _)| *n == name) {
            self.layers.push((name.clone(), color));
        }
        name
    }

    fn reach(&mut self, p: [f64; 2]) {
        for i in 0..2 {
            self.low[i] = self.low[i].min(p[i]);
            self.high[i] = self.high[i].max(p[i]);
        }
    }

    /// Vertices with the bulge of the side that follows each of them.
    pub fn polyline(&mut self, layer: &str, color: u8, closed: bool, vertices: &[([f64; 2], f64)]) {
        if vertices.len() < 2 {
            return;
        }
        let layer = self.layer(layer, color);
        let _ = write!(self.entities, "0\nPOLYLINE\n8\n{layer}\n66\n1\n10\n0.0\n20\n0.0\n30\n0.0\n70\n{}\n", u8::from(closed));
        for (p, bulge) in vertices {
            self.reach(*p);
            let _ = write!(self.entities, "0\nVERTEX\n8\n{layer}\n10\n{:.4}\n20\n{:.4}\n30\n0.0\n", p[0], p[1]);
            if bulge.abs() > 1e-9 {
                let _ = write!(self.entities, "42\n{bulge:.8}\n");
            }
        }
        let _ = write!(self.entities, "0\nSEQEND\n8\n{layer}\n");
    }

    pub fn path(&mut self, layer: &str, color: u8, closed: bool, points: &[[f64; 2]]) {
        self.polyline(layer, color, closed, &points.iter().map(|p| (*p, 0.0)).collect::<Vec<_>>());
    }

    /// A closed contour, moved by `place`. An arc keeps its radius; `place`
    /// may turn and mirror but not stretch.
    pub fn contour(&mut self, layer: &str, color: u8, contour: &Contour, place: impl Fn([f64; 2]) -> [f64; 2]) {
        let origin = place([0.0, 0.0]);
        let (x, y) = (place([1.0, 0.0]), place([0.0, 1.0]));
        let mirrored = (x[0] - origin[0]) * (y[1] - origin[1]) - (x[1] - origin[1]) * (y[0] - origin[0]) < 0.0;
        let mut vertices = Vec::new();
        for s in &contour.segments {
            // a bulge describes less than a full turn: halve a wide arc
            let parts = match s { Segment::Arc { sweep_angle, .. } if sweep_angle.abs() > 3.0 => 2, _ => 1 };
            for i in 0..parts {
                let part = s.section(i as f64 / parts as f64, (i + 1) as f64 / parts as f64);
                let bulge = match &part { Segment::Arc { sweep_angle, .. } => (sweep_angle / 4.0).tan() * if mirrored { -1.0 } else { 1.0 }, _ => 0.0 };
                vertices.push((place(part.from()), bulge));
            }
        }
        self.polyline(layer, color, true, &vertices);
    }

    pub fn text(&mut self, layer: &str, color: u8, at: [f64; 2], height: f64, text: &str) {
        let layer = self.layer(layer, color);
        self.reach(at);
        let _ = write!(self.entities, "0\nTEXT\n8\n{layer}\n10\n{:.4}\n20\n{:.4}\n30\n0.0\n40\n{height:.2}\n1\n{}\n", at[0], at[1], plain(text));
    }

    pub fn finish(self) -> String {
        let (low, high) = if self.low[0] > self.high[0] { ([0.0; 2], [0.0; 2]) } else { (self.low, self.high) };
        let mut out = format!("0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1009\n9\n$INSUNITS\n70\n4\n9\n$EXTMIN\n10\n{:.4}\n20\n{:.4}\n9\n$EXTMAX\n10\n{:.4}\n20\n{:.4}\n0\nENDSEC\n", low[0], low[1], high[0], high[1]);
        let _ = write!(out, "0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nLTYPE\n70\n1\n0\nLTYPE\n2\nCONTINUOUS\n70\n0\n3\nSolid line\n72\n65\n73\n0\n40\n0.0\n0\nENDTAB\n0\nTABLE\n2\nLAYER\n70\n{}\n", self.layers.len());
        for (name, color) in &self.layers {
            let _ = write!(out, "0\nLAYER\n2\n{name}\n70\n0\n62\n{color}\n6\nCONTINUOUS\n");
        }
        out.push_str("0\nENDTAB\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n");
        out.push_str(&self.entities);
        out.push_str("0\nENDSEC\n0\nEOF\n");
        out
    }
}
