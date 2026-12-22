//! The pieces of a frame that are sawn or bent to a contour, each laid flat on
//! its board: the outline to mill, the board it comes out of, its tenons and
//! mortises, and what the workshop has to look at before sawing.
use crate::curved_contour::{Contour, Segment};
use crate::curved_timber::{ArchJointKind, CurvedTimberMember, FrameMemberRef};
use crate::geometry::{compute_2d_geometry, KozijnGeometry2D};
use crate::kozijn::Kozijn;
use serde::{Deserialize, Serialize};

type Point = [f64; 2];

/// Guide values for solid timber, not a standard: beyond these the workshop
/// decides on laminating or on more, shorter pieces.
pub const GRAIN_LIMIT_DEG: f64 = 30.0;
pub const BOARD_WIDTH_LIMIT_MM: f64 = 300.0;
pub const RADIUS_LIMIT_MM: f64 = 150.0;
pub const PIECE_LENGTH_LIMIT_MM: f64 = 250.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShapeCheckKind {
    /// The contour runs this many degrees across the grain: short, weak wood.
    ShortGrain,
    /// A board this wide has to be glued up.
    WideBoard,
    /// An inner bend this tight limits the cutter.
    TightRadius,
    /// Too short to hold and to joint safely.
    ShortPiece,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapeCheck {
    pub piece_id: String,
    pub kind: ShapeCheckKind,
    pub value: f64,
    pub limit: f64,
}

impl ShapeCheck {
    pub fn text_nl(&self) -> String {
        match self.kind {
            ShapeCheckKind::ShortGrain => format!("Loopt {:.0}° uit de draad (richtwaarde {:.0}°): lamineren of in meer stukken delen", self.value, self.limit),
            ShapeCheckKind::WideBoard => format!("Plank {:.0} mm breed (richtwaarde {:.0} mm): plank verlijmen", self.value, self.limit),
            ShapeCheckKind::TightRadius => format!("Binnenradius {:.0} mm (richtwaarde {:.0} mm): freesdiameter controleren", self.value, self.limit),
            ShapeCheckKind::ShortPiece => format!("Stuk {:.0} mm lang (richtwaarde {:.0} mm): opspanning controleren", self.value, self.limit),
        }
    }
}

/// A tenon, a mortise or a slot in the outline of a piece.
pub struct Machining {
    pub label: &'static str,
    pub outline: Vec<Point>,
    pub z_from_inside_mm: Vec<[f64; 2]>,
}

pub struct ShapedPiece {
    pub piece_id: String,
    /// In frame coordinates, y down.
    pub outline: Contour,
    /// Direction of the grain, along the chord of the piece.
    pub grain: Point,
    pub net_length_mm: f64,
    pub grain_deg: f64,
    pub inner_radius_mm: Option<f64>,
    pub machining: Vec<Machining>,
}

impl ShapedPiece {
    /// Lays the piece on its board: grain to the right, y up, as seen in the drawing.
    pub fn on_board(&self, p: Point) -> Point {
        let [c, s] = self.grain;
        [p[0] * c + p[1] * s, p[0] * s - p[1] * c]
    }

    /// Corner and size of the board, joints included.
    pub fn board(&self) -> (Point, Point) {
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        let mut take = |p: Point| for i in 0..2 { lo[i] = lo[i].min(p[i]); hi[i] = hi[i].max(p[i]); };
        for seg in &self.outline.segments {
            let steps = if matches!(seg, Segment::Arc { .. }) { 64 } else { 1 };
            for i in 0..=steps { take(self.on_board(seg.point(i as f64 / steps as f64))); }
        }
        for m in self.machining.iter().filter(|m| m.label == "PEN") {
            for p in &m.outline { take(self.on_board(*p)); }
        }
        (lo, [hi[0] - lo[0], hi[1] - lo[1]])
    }

    pub fn checks(&self) -> Vec<ShapeCheck> {
        let (_, [length, width]) = self.board();
        let mut out = Vec::new();
        let mut add = |kind, value: f64, limit: f64, wrong: bool| if wrong {
            out.push(ShapeCheck { piece_id: self.piece_id.clone(), kind, value, limit });
        };
        add(ShapeCheckKind::ShortGrain, self.grain_deg, GRAIN_LIMIT_DEG, self.grain_deg > GRAIN_LIMIT_DEG + 0.05);
        add(ShapeCheckKind::WideBoard, width, BOARD_WIDTH_LIMIT_MM, width > BOARD_WIDTH_LIMIT_MM);
        if let Some(r) = self.inner_radius_mm {
            add(ShapeCheckKind::TightRadius, r, RADIUS_LIMIT_MM, r < RADIUS_LIMIT_MM);
        }
        add(ShapeCheckKind::ShortPiece, length, PIECE_LENGTH_LIMIT_MM, length < PIECE_LENGTH_LIMIT_MM);
        out
    }
}

fn unit(a: Point, b: Point) -> Point {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0].hypot(d[1]).max(1e-9);
    [d[0] / l, d[1] / l]
}

fn acute(a: Point, b: Point) -> f64 {
    (a[0] * b[1] - a[1] * b[0]).abs().atan2((a[0] * b[0] + a[1] * b[1]).abs()).to_degrees()
}

/// How far the long faces turn away from the grain, and the tightest hollow
/// face. The end cuts do not count.
fn bend(outline: &Contour, grain: Point, ends: &[[Point; 2]]) -> (f64, Option<f64>) {
    let close = |p: Point, q: Point| (p[0] - q[0]).hypot(p[1] - q[1]) < 0.01;
    let mut run_out: f64 = 0.0;
    let mut radius: Option<f64> = None;
    for s in &outline.segments {
        match s {
            Segment::Line { from, to } => {
                if ends.iter().any(|[a, b]| (close(*from, *a) && close(*to, *b)) || (close(*from, *b) && close(*to, *a))) || s.length() < 0.5 {
                    continue;
                }
                // a shoulder of a through piece stands across the grain
                let angle = acute(unit(*from, *to), grain);
                if angle < 80.0 { run_out = run_out.max(angle); }
            }
            Segment::Arc { radius: r, start_angle, sweep_angle, .. } => {
                for t in [0.0, 1.0] {
                    let a = start_angle + t * sweep_angle;
                    run_out = run_out.max(acute([-a.sin(), a.cos()], grain));
                }
                radius = Some(radius.map_or(*r, |q: f64| q.min(*r)));
            }
        }
    }
    (run_out.min(90.0), radius)
}

fn chord(member_ends: [[Point; 2]; 2]) -> Point {
    let mid = |[a, b]: [Point; 2]| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let d = unit(mid(member_ends[0]), mid(member_ends[1]));
    if d[0] < -1e-9 { [-d[0], -d[1]] } else { d }
}

fn frame_machining(g: &KozijnGeometry2D, me: &CurvedTimberMember) -> Vec<Machining> {
    let mut out = Vec::new();
    let is = |r: &FrameMemberRef| r.role == me.role && r.index == me.index;
    for j in &g.arch_joints {
        let Some(t) = &j.tenon else { continue };
        let quad = |face: [Point; 2]| vec![t.shoulder[0], t.shoulder[1], face[1], face[0]];
        let z = t.z_from_inside_mm.clone();
        if is(&j.receiver) {
            out.push(Machining { label: if j.kind == ArchJointKind::LooseTongue { "SLEUF" } else { "GAT" }, outline: quad(t.bottom), z_from_inside_mm: z });
        } else if is(&j.source) {
            if j.kind == ArchJointKind::LooseTongue {
                // the same slot, mirrored in the shared face
                let back = t.bottom.map(|p| {
                    let depth = t.mortise_depth_mm * 2.0;
                    [p[0] - t.direction[0] * depth, p[1] - t.direction[1] * depth]
                });
                out.push(Machining { label: "SLEUF", outline: quad(back), z_from_inside_mm: z });
            } else {
                out.push(Machining { label: "PEN", outline: quad(t.tip), z_from_inside_mm: z });
            }
        }
    }
    // the mortises of the mullions and transoms that end on this piece
    use crate::curved_timber::TenonReceiver;
    for d in &g.curved_divider_timber {
        for end in [&d.start, &d.end] {
            let Some(t) = &end.tenon else { continue };
            if matches!(&t.receiver, TenonReceiver::Frame { role, index } if *role == me.role && *index == me.index) {
                out.push(divider_mortise(d.vertical, t));
            }
        }
    }
    out
}

fn divider_mortise(vertical: bool, t: &crate::curved_timber::DividerTenon) -> Machining {
    let along = usize::from(vertical);
    let [lo, hi] = t.cross_range_mm;
    let at = |cross: f64, axis: f64| if along == 1 { [cross, axis] } else { [axis, cross] };
    let mouth = |end: usize| {
        let p = if end == 0 { t.shoulder.first().map(Segment::from) } else { t.shoulder.last().map(Segment::to) };
        p.map_or(t.shoulder_center[along], |p| p[along])
    };
    Machining {
        label: "GAT",
        outline: vec![at(lo, mouth(0)), at(hi, mouth(1)), at(hi, t.bottom_axis_mm), at(lo, t.bottom_axis_mm)],
        z_from_inside_mm: t.z_from_inside_mm.clone(),
    }
}

/// The pieces with a contour, named as in the cut list. Straight pieces with a
/// plain saw cut are not among them.
pub fn shaped_pieces(k: &Kozijn) -> Vec<ShapedPiece> {
    let g = compute_2d_geometry(k);
    pieces_of(&g, &crate::production::compute_production_data(k).cut_list)
}

pub(crate) fn pieces_of(g: &KozijnGeometry2D, cuts: &[crate::production::CutListItem]) -> Vec<ShapedPiece> {
    let mut out = Vec::new();
    let nf = g.curved_timber.len();
    if cuts.len() < nf + g.curved_divider_timber.len() {
        return out;
    }
    for (m, cut) in g.curved_timber.iter().zip(cuts) {
        if m.arc.is_none() && m.blank_mm.is_none() { continue; }
        let ends = [m.start_cut, m.end_cut];
        let grain = chord(ends);
        let (grain_deg, inner_radius_mm) = bend(&m.outline, grain, &ends);
        out.push(ShapedPiece {
            piece_id: cut.piece_id.clone(),
            outline: m.outline.clone(),
            grain,
            net_length_mm: m.net_length_mm,
            grain_deg,
            inner_radius_mm,
            machining: frame_machining(g, m),
        });
    }
    for (d, cut) in g.curved_divider_timber.iter().zip(&cuts[nf..]) {
        let head = |e: &crate::curved_timber::DividerEnd| Some([e.segments.first()?.from(), e.segments.last()?.to()]);
        let (Some(a), Some(b)) = (head(&d.start), head(&d.end)) else { continue };
        let square = |e: &crate::curved_timber::DividerEnd| e.radius_mm.is_none() && e.segments.len() == 1 && (e.angle_deg - 90.0).abs() < 1e-6;
        if d.arc.is_none() && square(&d.start) && square(&d.end) { continue; }
        // straight stock with a shaped head lies along its own length
        let grain = if d.arc.is_some() { chord([a, b]) } else if d.vertical { [0.0, 1.0] } else { [1.0, 0.0] };
        let (grain_deg, inner_radius_mm) = if d.arc.is_some() { bend(&d.outline, grain, &[a, b]) } else { (0.0, None) };
        let mut machining = Vec::new();
        for end in [&d.start, &d.end] {
            if let Some(t) = &end.tenon {
                let mut pen = divider_mortise(d.vertical, t);
                pen.label = "PEN";
                let along = usize::from(d.vertical);
                for p in pen.outline.iter_mut().skip(2) { p[along] = t.tip_axis_mm; }
                machining.push(pen);
            }
        }
        use crate::curved_timber::TenonReceiver;
        for other in &g.curved_divider_timber {
            for end in [&other.start, &other.end] {
                let Some(t) = &end.tenon else { continue };
                if matches!(&t.receiver, TenonReceiver::Divider { vertical, source_index, piece_index }
                    if (*vertical, *source_index, *piece_index) == (d.vertical, d.source_index, d.piece_index)) {
                    machining.push(divider_mortise(other.vertical, t));
                }
            }
        }
        out.push(ShapedPiece { piece_id: cut.piece_id.clone(), outline: d.outline.clone(), grain, net_length_mm: d.net_length_mm, grain_deg, inner_radius_mm, machining });
    }
    // the bent rails of the sashes, in the order the cut list names them
    let mut sash_cuts = cuts[nf + g.curved_divider_timber.len()..].iter().filter(|c| matches!(c.member_type,
        crate::production::MemberType::SashArc | crate::production::MemberType::SashTop | crate::production::MemberType::SashBottom
            | crate::production::MemberType::SashLeft | crate::production::MemberType::SashRight));
    for cr in &g.cell_rects {
        for fit in cr.fit.iter().chain(&cr.second_fit) {
            let Some(c) = &fit.contours else { continue };
            for m in &c.sash_timber {
                let Some(cut) = sash_cuts.next() else { return out };
                if m.arc.is_none() && m.blank_mm.is_none() { continue; }
                let ends = [m.start_cut, m.end_cut];
                let grain = chord(ends);
                let (grain_deg, inner_radius_mm) = bend(&m.outline, grain, &ends);
                out.push(ShapedPiece { piece_id: cut.piece_id.clone(), outline: m.outline.clone(), grain, net_length_mm: m.net_length_mm, grain_deg, inner_radius_mm, machining: Vec::new() });
            }
        }
    }
    out
}

/// One joint of a shaped frame, enough to draw it on its own.
pub struct JointDetail {
    pub title: String,
    pub method: &'static str,
    /// The piece with the tenon (or the first of two alike) and the other.
    pub pieces: [String; 2],
    pub outlines: [Contour; 2],
    /// The tenon, or the slot in the first piece for a loose tongue.
    pub source_cut: Vec<Point>,
    pub receiver_cut: Vec<Point>,
    pub loose_tongue: bool,
    /// Vingerlas: no tenon, the fingers run over the whole shoulder.
    pub fingers: bool,
    /// From one edge of the first piece to the other.
    pub shoulder: Vec<Point>,
    pub center: Point,
    pub direction: Point,
    pub width_mm: f64,
    pub tenon_mm: f64,
    pub mortise_mm: f64,
    pub extension_mm: f64,
    pub angles_deg: Option<[f64; 2]>,
    pub z_from_inside_mm: Vec<[f64; 2]>,
}

/// The joints that ask for a drawing: every corner and springing of a shaped
/// frame, and the heads of mullions and transoms that are shaped or land on a
/// shaped piece. The second list names those that could not be made.
pub fn joint_details(k: &Kozijn) -> (Vec<JointDetail>, Vec<String>) {
    use crate::curved_timber::TenonReceiver;
    let g = compute_2d_geometry(k);
    let data = crate::production::compute_production_data(k);
    let (mut out, mut missing) = (Vec::new(), Vec::new());
    let frame = |r: &FrameMemberRef| g.curved_timber.iter().find(|m| m.role == r.role && m.index == r.index);
    for row in &data.arch_joints {
        let j = &row.joint;
        let name = format!("{}: {} / {}", row.side_nl(), row.piece_id, row.receiver_piece_id);
        if let (ArchJointKind::FingerScarf, None, Some(a), Some(b)) = (j.kind, j.issue, frame(&j.source), frame(&j.receiver)) {
            let [p, q] = j.shoulder_face;
            let [c, s] = unit(p, q);
            out.push(JointDetail {
                title: row.side_nl(),
                method: "Vingerlas, steek 3,8 mm, vingertop 0,42 mm",
                pieces: [row.piece_id.clone(), row.receiver_piece_id.clone()],
                outlines: [a.outline.clone(), b.outline.clone()],
                source_cut: Vec::new(),
                receiver_cut: Vec::new(),
                loose_tongue: false,
                fingers: true,
                shoulder: vec![p, q],
                center: [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0],
                direction: [-s, c],
                width_mm: (p[0] - q[0]).hypot(p[1] - q[1]),
                tenon_mm: j.requested_length_mm,
                mortise_mm: j.requested_length_mm,
                extension_mm: 0.0,
                angles_deg: Some([j.source_angle_deg, j.receiver_angle_deg]),
                z_from_inside_mm: vec![[0.0, k.frame.frame_depth]],
            });
            continue;
        }
        let (Some(t), Some(a), Some(b)) = (&j.tenon, frame(&j.source), frame(&j.receiver)) else {
            missing.push(j.issue.map_or(name.clone(), |i| format!("{name}: {i}")));
            continue;
        };
        let loose = j.kind == ArchJointKind::LooseTongue;
        let quad = |face: [Point; 2]| vec![t.shoulder[0], t.shoulder[1], face[1], face[0]];
        let back = t.bottom.map(|p| {
            let depth = t.mortise_depth_mm * 2.0;
            [p[0] - t.direction[0] * depth, p[1] - t.direction[1] * depth]
        });
        out.push(JointDetail {
            title: row.side_nl(),
            method: match j.kind {
                ArchJointKind::Springing => "Boogvoet, pen en gat",
                ArchJointKind::RingSeam => "Ringnaad, pen en gat",
                ArchJointKind::FreeTenon => "Haakse hoek, pen en gat",
                ArchJointKind::LooseTongue => "Verstek met losse tong",
                ArchJointKind::FingerScarf => "Vingerlas",
            },
            pieces: [row.piece_id.clone(), row.receiver_piece_id.clone()],
            outlines: [a.outline.clone(), b.outline.clone()],
            source_cut: quad(if loose { back } else { t.tip }),
            receiver_cut: quad(t.bottom),
            loose_tongue: loose,
            fingers: false,
            shoulder: j.shoulder_face.to_vec(),
            center: t.shoulder_center,
            direction: t.direction,
            width_mm: (t.tip[0][0] - t.tip[1][0]).hypot(t.tip[0][1] - t.tip[1][1]),
            tenon_mm: t.tenon_length_mm,
            mortise_mm: t.mortise_depth_mm,
            extension_mm: t.blank_extension_mm,
            angles_deg: Some([j.source_angle_deg, j.receiver_angle_deg]),
            z_from_inside_mm: t.z_from_inside_mm.clone(),
        });
    }

    let nf = g.curved_timber.len();
    if data.cut_list.len() < nf + g.curved_divider_timber.len() {
        return (out, missing);
    }
    let shaped: Vec<String> = pieces_of(&g, &data.cut_list).into_iter().map(|p| p.piece_id).collect();
    let dividers = || g.curved_divider_timber.iter().zip(&data.cut_list[nf..]);
    for (d, cut) in dividers() {
        for (end, at_end) in [(&d.start, false), (&d.end, true)] {
            let place = match (d.vertical, at_end) {
                (true, false) => "boven",
                (true, true) => "onder",
                (false, false) => "links",
                (false, true) => "rechts",
            };
            let Some(t) = &end.tenon else {
                let row = data.divider_joints.iter().find(|j| j.piece_id == cut.piece_id && matches!(j.end, crate::production::DividerJointEnd::End) == at_end);
                if let Some(row) = row.filter(|r| r.issue.is_some() && shaped.contains(&cut.piece_id)) {
                    missing.push(format!("{} {place}: {}", cut.piece_id, row.issue_text()));
                }
                continue;
            };
            let receiver = match &t.receiver {
                TenonReceiver::Frame { role, index } => g.curved_timber.iter().zip(&data.cut_list)
                    .find(|(m, _)| m.role == *role && m.index == *index).map(|(m, c)| (c.piece_id.clone(), m.outline.clone())),
                TenonReceiver::Divider { vertical, source_index, piece_index } => dividers()
                    .find(|(o, _)| (o.vertical, o.source_index, o.piece_index) == (*vertical, *source_index, *piece_index))
                    .map(|(o, c)| (c.piece_id.clone(), o.outline.clone())),
            };
            let Some((receiver_id, receiver_outline)) = receiver else { continue };
            if !shaped.contains(&cut.piece_id) && !shaped.contains(&receiver_id) {
                continue;
            }
            let along = usize::from(d.vertical);
            let mortise = divider_mortise(d.vertical, t).outline;
            let mut tenon = mortise.clone();
            for p in tenon.iter_mut().skip(2) { p[along] = t.tip_axis_mm; }
            let mut direction = [0.0; 2];
            direction[along] = if at_end { 1.0 } else { -1.0 };
            let mut shoulder: Vec<Point> = end.segments.first().map(Segment::from).into_iter().collect();
            for s in &end.segments {
                let steps = if matches!(s, Segment::Arc { .. }) { 24 } else { 1 };
                shoulder.extend((1..=steps).map(|i| s.point(i as f64 / steps as f64)));
            }
            if shoulder.len() < 2 { continue; }
            out.push(JointDetail {
                title: format!("Kop {place}"),
                method: "Tussenhout, pen en gat",
                pieces: [cut.piece_id.clone(), receiver_id],
                outlines: [d.outline.clone(), receiver_outline],
                source_cut: tenon,
                receiver_cut: mortise,
                loose_tongue: false,
                fingers: false,
                shoulder,
                center: t.shoulder_center,
                direction,
                width_mm: t.cross_range_mm[1] - t.cross_range_mm[0],
                tenon_mm: t.tenon_length_mm,
                mortise_mm: t.mortise_depth_mm,
                extension_mm: t.blank_extension_mm,
                angles_deg: None,
                z_from_inside_mm: t.z_from_inside_mm.clone(),
            });
        }
    }
    (out, missing)
}

/// All shaped pieces of a frame as one DXF, 1:1 in mm, under each other.
pub fn dxf(k: &Kozijn) -> Result<String, String> {
    let pieces = shaped_pieces(k);
    if pieces.is_empty() {
        if k.frame.shape.shape_type == crate::kozijn::ShapeType::Elliptical {
            return Err("Voor een ellips zijn er nog geen productiecontouren: de rand bestaat niet uit cirkelbogen".into());
        }
        return Err("Dit kozijn heeft geen gebogen of gevormde stukken".into());
    }
    let mut out = crate::export::dxf_r12::Dxf::default();
    let mut top = 0.0;
    for p in &pieces {
        let (low, [length, width]) = p.board();
        let base = top - width;
        let place = |q: Point| { let f = p.on_board(q); [f[0] - low[0], f[1] - low[1] + base] };
        out.path("PLANK", 8, true, &[[0.0, base], [length, base], [length, base + width], [0.0, base + width]]);
        out.contour("CONTOUR", 7, &p.outline, place);
        for m in &p.machining {
            let points: Vec<_> = m.outline.iter().map(|q| place(*q)).collect();
            for z in &m.z_from_inside_mm {
                // the depth from the inside face is part of the layer name
                let layer = format!("{}_Z{:.0}-{:.0}", m.label, z[0], z[1]);
                out.path(&layer, if m.label == "PEN" { 1 } else { 5 }, true, &points);
            }
        }
        let mut line = base - 14.0;
        let mut say = |t: String| { out.text("TEKST", 3, [0.0, line], 8.0, &t); line -= 12.0; };
        say(format!("{} · plank {:.0} × {:.0} × {:.0} mm · netto {:.1} mm", p.piece_id, length.ceil(), width.ceil(), k.frame.frame_depth, p.net_length_mm));
        if !p.machining.is_empty() { say("Lagen PEN, GAT en SLEUF: Z in mm vanaf het binnenvlak".into()); }
        for c in p.checks() { say(format!("LET OP: {}", c.text_nl().replace('°', " gr."))); }
        top = line - 20.0;
    }
    Ok(out.finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kozijn::ShapeType;

    fn half_round() -> Kozijn {
        let mut k = Kozijn::new("Boog", "K2", 1000.0, 1500.0);
        let mut outline = vec![[0.0, 1500.0], [1000.0, 1500.0], [1000.0, 500.0]];
        for i in 1..48 {
            let a = std::f64::consts::PI * i as f64 / 48.0;
            outline.push([500.0 + 500.0 * a.cos(), 500.0 - 500.0 * a.sin()]);
        }
        outline.push([0.0, 500.0]);
        k.frame.shape.shape_type = ShapeType::Polygon;
        k.frame.shape.polygon_points = Some(outline);
        k
    }

    #[test]
    fn every_joint_of_a_shaped_frame_has_a_detail_that_fits_its_pieces() {
        let mut k = half_round();
        k.add_column(450.0);
        let (joints, missing) = joint_details(&k);
        assert!(missing.is_empty(), "{missing:?}");
        assert!(joints.iter().any(|j| j.method.starts_with("Haakse hoek")) && joints.iter().any(|j| j.title == "Kop boven"));
        assert_eq!(joints.iter().filter(|j| j.fingers).count(), 3);
        for j in joints.iter().filter(|j| !j.fingers) {
            assert!(j.mortise_mm >= j.tenon_mm && j.width_mm > 0.0 && !j.z_from_inside_mm.is_empty());
            // the cut lies within the piece it is made in or enters
            let tip = [(j.source_cut[2][0] + j.source_cut[3][0]) / 2.0, (j.source_cut[2][1] + j.source_cut[3][1]) / 2.0];
            let b = j.outlines[if j.loose_tongue { 0 } else { 1 }].bounds();
            assert!(tip[0] > b.x - 1.0 && tip[0] < b.x + b.width + 1.0 && tip[1] > b.y - 1.0 && tip[1] < b.y + b.height + 1.0, "{} {tip:?}", j.title);
        }
        // a gable: its slanted corners are mitred with a loose tongue
        let mut k = Kozijn::new("Punt", "K3", 1200.0, 1800.0);
        k.frame.shape.shape_type = ShapeType::Polygon;
        k.frame.shape.polygon_points = Some(vec![[0.0, 1800.0], [1200.0, 1800.0], [1200.0, 600.0], [600.0, 0.0], [0.0, 600.0]]);
        assert_eq!(joint_details(&k).0.iter().filter(|j| j.loose_tongue).count(), 3);
        assert!(joint_details(&Kozijn::new("Recht", "K1", 1000.0, 1500.0)).0.is_empty());
    }

    #[test]
    fn a_shaped_piece_lies_flat_on_its_board_with_its_own_size() {
        let k = half_round();
        let pieces = shaped_pieces(&k);
        assert_eq!(pieces.len(), 2);
        assert_eq!(pieces[0].piece_id, "K2-VS1");
        for p in &pieces {
            let (low, [length, width]) = p.board();
            // a quarter of a ring of 500 outside: the chord runs at 45 degrees
            assert!(length > 700.0 && length < 720.0 && width > 180.0 && width < 200.0, "{length} x {width}");
            for s in &p.outline.segments {
                let q = p.on_board(s.from());
                assert!(q[0] >= low[0] - 1e-6 && q[1] >= low[1] - 1e-6);
            }
            assert!((p.grain_deg - 45.0).abs() < 3.0, "{}", p.grain_deg);
            assert!(p.checks().iter().any(|c| c.kind == ShapeCheckKind::ShortGrain));
        }
    }

    #[test]
    fn the_dxf_holds_closed_contours_and_true_arcs() {
        let mut k = Kozijn::new("Toog", "K3", 1200.0, 1500.0);
        k.frame.shape.shape_type = ShapeType::Arched;
        k.frame.shape.arch_height = Some(300.0);
        k.add_column(500.0);
        let text = dxf(&k).unwrap();
        assert!(text.starts_with("0\nSECTION\n2\nHEADER") && text.ends_with("0\nEOF\n"));
        assert_eq!(text.matches("\nPOLYLINE\n").count(), text.matches("\nSEQEND\n").count());
        assert!(text.contains("\n42\n"), "the head keeps its radius");
        assert!(text.contains("K3-BO1") && text.contains("K3-TS1"));
        assert!(text.contains("GAT_Z") && text.contains("PEN_Z"));
        // pairs of lines, as every DXF
        assert_eq!(text.lines().count() % 2, 0);
        assert!(dxf(&Kozijn::new("Recht", "K4", 1000.0, 1200.0)).is_err());
    }
}
