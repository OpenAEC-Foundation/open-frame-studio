//! The four sides of a frame along its real outline: how long the joint with
//! the wall is on each side of an arched, round or free contour, and the
//! lines the joint and the batten follow there.
use crate::curved_contour::{inset_points, Contour, FrameCurve, Segment};
use crate::edge::EdgeConfig;
use crate::free_form_cuts::{pieces, Place};
use crate::kozijn::Frame;
use serde::{Deserialize, Serialize};

/// The line a joint or a batten follows on one side, seen in elevation.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EdgeLine {
    /// 0 left, 1 right, 2 head, 3 sill, as the edges of the frame.
    pub side: usize,
    pub kind: EdgeLineKind,
    /// How far outside the frame it lies: the width of the joint, or the
    /// thickness of the batten.
    pub offset_mm: f64,
    pub path: Vec<Segment>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeLineKind {
    Joint,
    Carrier,
}

/// One side of the frame along a line `offset` outside it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Run {
    pub path: Vec<Segment>,
}

impl Run {
    pub fn length(&self) -> f64 {
        self.path.iter().map(Segment::length).sum()
    }

    /// The tightest radius of a side that bends, `None` for a straight one.
    /// A bend given by many short sides counts by the circle through three
    /// of its points.
    pub fn radius(&self) -> Option<f64> {
        let mut least = f64::MAX;
        for s in &self.path {
            if let Segment::Arc { radius, .. } = s {
                least = least.min(*radius);
            }
        }
        for pair in self.path.windows(2) {
            let (Segment::Line { from: a, to: b }, Segment::Line { to: c, .. }) = (&pair[0], &pair[1]) else { continue };
            let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
            let turn = (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]).abs();
            // more than this is a corner, not a bend
            if turn > 1e-3 && turn < 12f64.to_radians() {
                least = least.min((pair[0].length() + pair[1].length()) / 2.0 / turn);
            }
        }
        (least < f64::MAX).then_some(least)
    }
}

/// The sides of a frame whose outline is no rectangle, `offset` outside it;
/// `None` for a rectangular frame.
pub(crate) fn runs(frame: &Frame, offset: f64) -> Option<[Run; 4]> {
    let curve = FrameCurve::new(frame)?;
    let mut out: [Run; 4] = Default::default();
    if let FrameCurve::Polygon { points } = &curve {
        let moved = inset_points(points, -offset)?;
        let n = moved.len();
        for piece in pieces(points, frame.frame_width) {
            let side = match piece.place {
                Place::Left => 0,
                Place::Right => 1,
                Place::Head => 2,
                Place::Sill => 3,
            };
            out[side].path.extend(piece.run.windows(2).map(|w| Segment::Line { from: moved[w[0] % n], to: moved[w[1] % n] }));
        }
        return Some(out);
    }
    let Contour { segments } = curve.outline(-offset);
    let middle = frame.outer_height / 2.0;
    for s in segments {
        let (a, b) = (s.from(), s.to());
        let side = match &s {
            Segment::Arc { .. } if matches!(curve, FrameCurve::Round { .. }) => if s.point(0.5)[1] < middle { 2 } else { 3 },
            Segment::Arc { .. } => 2,
            Segment::Line { .. } if (b[1] - a[1]).abs() < 1e-6 => 3,
            Segment::Line { .. } => usize::from(b[1] > a[1]),
        };
        out[side].path.push(s);
    }
    Some(out)
}

/// The joint and the batten round a frame that is no rectangle.
pub(crate) fn lines(frame: &Frame) -> Vec<EdgeLine> {
    let mut out = Vec::new();
    for (side, edge) in frame.edges.iter().enumerate().take(4) {
        let mut add = |kind, offset_mm: f64| {
            if !(offset_mm.is_finite() && offset_mm > 0.0) {
                return;
            }
            if let Some(run) = runs(frame, offset_mm).map(|mut r| std::mem::take(&mut r[side])).filter(|r| !r.path.is_empty()) {
                out.push(EdgeLine { side, kind, offset_mm, path: run.path });
            }
        };
        add(EdgeLineKind::Joint, edge.stelruimte_mm);
        add(EdgeLineKind::Carrier, carrier_mm(edge));
    }
    out
}

fn carrier_mm(edge: &EdgeConfig) -> f64 {
    edge.carrier.as_ref().filter(|c| c.kind.is_made()).map_or(0.0, |c| c.height)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edge::SealType;
    use crate::kozijn::{Kozijn, ShapeType};

    fn with_edges(shape: ShapeType) -> Kozijn {
        let mut k = Kozijn::new("Boog", "K50", 1200.0, 2000.0);
        k.frame.shape.shape_type = shape;
        k.frame.shape.arch_height = Some(600.0);
        k.frame.aansluiting.supply.afdichting = crate::edge::Delivery::Los;
        for side in 0..4 {
            let edge = EdgeConfig { seals: crate::edge::Seals { buiten: SealType::Kit, midden: SealType::Geen, binnen: SealType::Geen }, ..Default::default() };
            k.frame.set_edge_config(side, &serde_json::to_string(&edge).unwrap()).unwrap();
        }
        k
    }

    fn kit(k: &Kozijn) -> Vec<(String, f64)> {
        k.frame.aansluiting_items("K50").into_iter().filter(|i| i.category == "Afdichting").map(|i| (i.side, i.length_mm)).collect()
    }

    #[test]
    fn the_joint_round_an_arch_is_as_long_as_the_arch() {
        let k = with_edges(ShapeType::Arched);
        let got = kit(&k);
        let half_round = (600.0 * std::f64::consts::PI).round();
        assert_eq!(got.iter().map(|g| g.1).collect::<Vec<_>>(), [1400.0, 1400.0, half_round, 1200.0], "{got:?}");
        // the batten over the arch is measured along its outer face and says it is bent
        let items = k.frame.aansluiting_items("K50");
        let batten = items.iter().filter(|i| i.category == "Drager").nth(2).unwrap();
        let height = k.frame.edges[2].carrier.as_ref().unwrap().height;
        assert_eq!(batten.length_mm, ((600.0 + height) * std::f64::consts::PI).round());
        assert!(batten.description.contains("gebogen, straal 600 mm"), "{}", batten.description);
        // the lines to draw: a joint and a batten on each side
        let g = crate::geometry::compute_2d_geometry(&k);
        assert_eq!(g.edge_lines.len(), 8);
        // a rectangular frame draws its own
        assert!(crate::geometry::compute_2d_geometry(&with_edges(ShapeType::Rectangular)).edge_lines.is_empty());
    }

    #[test]
    fn a_free_contour_and_a_circle_are_measured_along_their_outline() {
        let mut k = with_edges(ShapeType::Polygon);
        k.frame.shape.polygon_points = Some(vec![[0.0, 2000.0], [0.0, 500.0], [600.0, 0.0], [1200.0, 500.0], [1200.0, 2000.0]]);
        let got = kit(&k);
        let slope = 600f64.hypot(500.0);
        assert_eq!(got.iter().map(|g| g.1).collect::<Vec<_>>(), [1500.0, 1500.0, (2.0 * slope).round(), 1200.0], "{got:?}");
        assert!(k.frame.aansluiting_items("K50").iter().all(|i| !i.description.contains("gebogen")));
        let mut round = with_edges(ShapeType::Round);
        round.frame.outer_height = 1200.0;
        let all: f64 = kit(&round).iter().map(|g| g.1).sum();
        assert!((all - 1200.0 * std::f64::consts::PI).abs() < 1.5, "{all}");
        // no jambs on a circle, so nothing is asked for them
        assert!(kit(&round).iter().all(|g| g.0 != "Links" && g.0 != "Rechts"), "{:?}", kit(&round));
    }
}
