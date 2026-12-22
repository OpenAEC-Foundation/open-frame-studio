//! The joints of a shaped frame, each drawn on its own at 1:2 (1:5 when it is
//! too large): the two pieces with the tenon and the mortise in the elevation,
//! and beside it where they lie in the depth of the timber.
use super::*;
use crate::roeden::polygon_of;
use crate::shaped_pieces::{joint_details, JointDetail};

const COLS: usize = 3;
const ROWS: usize = 2;
const MARGIN: f32 = 15.0;
const HEAD: f32 = 26.0;
/// The window of the elevation, in mm on paper.
const VIEW: [f32; 2] = [64.0, 72.0];
const SOURCE: (f32, f32, f32) = (0.93, 0.80, 0.60);
const RECEIVER: (f32, f32, f32) = (0.97, 0.91, 0.80);
const TENON: (f32, f32, f32) = (0.85, 0.47, 0.02);
const GREY: (f32, f32, f32) = (0.45, 0.45, 0.45);

pub(super) fn append(doc: &mut PdfDocument, kozijn: &Kozijn) {
    let (joints, missing) = joint_details(kozijn);
    if joints.is_empty() && missing.is_empty() {
        return;
    }
    let pages = joints.len().div_ceil(COLS * ROWS).max(1);
    for page in 0..pages {
        let mut ops = Vec::new();
        let top = A3_H - MARGIN;
        ops.extend(fill_rect_ops(MARGIN, top - 18.0, A3_W - 2.0 * MARGIN, 18.0, DEEP_FORGE));
        ops.extend(text_ops(&format!("Verbindingen  {}", kozijn.mark), 14.0, MARGIN + 8.0, top - 11.5, font_bold(), WHITE_C));
        ops.extend(text_ops(
            &format!("Aanzicht van buiten, zoals het kozijn op de tekening staat. Maten in mm.   {} / {}", page + 1, pages),
            8.0, MARGIN + 110.0, top - 11.0, font(), (0.8, 0.8, 0.8),
        ));
        let (cw, ch) = ((A3_W - 2.0 * MARGIN) / COLS as f32, (A3_H - 2.0 * MARGIN - HEAD) / ROWS as f32);
        for (n, joint) in joints.iter().skip(page * COLS * ROWS).take(COLS * ROWS).enumerate() {
            let x = MARGIN + (n % COLS) as f32 * cw;
            let y = top - HEAD - (n / COLS) as f32 * ch;
            detail(&mut ops, joint, kozijn.frame.frame_depth as f32, x, y);
        }
        if page + 1 == pages && !missing.is_empty() {
            let mut y = MARGIN + 1.0 + 4.0 * (missing.len().min(4) - 1) as f32;
            for (i, text) in missing.iter().take(4).enumerate() {
                let more = if i == 3 && missing.len() > 4 { format!("  (en {} meer)", missing.len() - 4) } else { String::new() };
                ops.extend(text_ops(&format!("Zonder passende verbinding: {text}{more}"), 7.5, MARGIN + 3.0, y, font_bold(), (0.75, 0.22, 0.17)));
                y -= 4.0;
            }
        }
        doc.pages.push(PdfPage::new(Mm(A3_W), Mm(A3_H), ops));
    }
}

/// The part of a polygon inside a box.
fn window(path: &[[f64; 2]], lo: [f64; 2], hi: [f64; 2]) -> Vec<[f64; 2]> {
    let mut path = path.to_vec();
    for (axis, limit, sign) in [(0, lo[0], 1.0), (1, lo[1], 1.0), (0, hi[0], -1.0), (1, hi[1], -1.0)] {
        let mut out = Vec::new();
        for i in 0..path.len() {
            let (a, b) = (path[i], path[(i + 1) % path.len()]);
            let (da, db) = ((a[axis] - limit) * sign, (b[axis] - limit) * sign);
            if da >= 0.0 { out.push(a); }
            if (da > 0.0 && db < 0.0) || (da < 0.0 && db > 0.0) {
                let t = da / (da - db);
                out.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]);
            }
        }
        path = out;
    }
    path
}

fn area_ops(points: Vec<[f32; 2]>, fill: Option<(f32, f32, f32)>, line: (f32, f32, f32), thickness: f32, dashed: bool) -> Vec<Op> {
    if points.len() < 3 {
        return Vec::new();
    }
    let points: Vec<LinePoint> = points.iter().map(|p| LinePoint { p: Point { x: Mm(p[0]).into(), y: Mm(p[1]).into() }, bezier: false }).collect();
    let mut ops = vec![
        Op::SetLineDashPattern { dash: if dashed { LineDashPattern { dash_1: Some(4), gap_1: Some(3), ..Default::default() } } else { LineDashPattern::default() } },
        Op::SetOutlineColor { col: col(line) },
        Op::SetOutlineThickness { pt: Pt(thickness) },
    ];
    match fill {
        Some(fill) => {
            ops.push(Op::SetFillColor { col: col(fill) });
            ops.push(Op::DrawPolygon { polygon: Polygon { rings: vec![PolygonRing { points }], mode: PaintMode::FillStroke, winding_order: WindingOrder::NonZero } });
        }
        None => ops.push(Op::DrawLine { line: Line { points, is_closed: true } }),
    }
    ops.push(Op::SetLineDashPattern { dash: LineDashPattern::default() });
    ops
}

/// A dimension between two points on paper, its line moved aside by `off`.
fn measure(ops: &mut Vec<Op>, a: [f32; 2], b: [f32; 2], off: [f32; 2], text: &str) {
    let (p, q) = ([a[0] + off[0], a[1] + off[1]], [b[0] + off[0], b[1] + off[1]]);
    let ink = (0.1, 0.1, 0.1);
    for (s, e) in [(a, p), (b, q), (p, q)] {
        ops.extend(line_ops(s[0], s[1], e[0], e[1], ink, 0.25));
    }
    for c in [p, q] {
        ops.extend(line_ops(c[0] - 0.8, c[1] - 0.8, c[0] + 0.8, c[1] + 0.8, ink, 0.6));
    }
    let (mx, my) = ((p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0);
    // a white patch keeps the figure readable over the timber
    let wide = text.len() as f32 * 1.55;
    let (tx, ty) = (mx + off[0].signum() * if off[0].abs() > 1.0 { 1.2 } else { 0.0 } - if off[0] < -1.0 { wide } else if off[0] > 1.0 { 0.0 } else { wide / 2.0 }, my + if off[1] > 1.0 { 1.2 } else if off[1] < -1.0 { -3.4 } else { -1.0 });
    ops.extend(fill_rect_ops(tx - 0.3, ty - 0.5, wide + 0.6, 2.9, WHITE_C));
    ops.extend(text_ops(text, 7.0, tx, ty, font_bold(), ink));
}

fn detail(ops: &mut Vec<Op>, j: &JointDetail, depth: f32, x: f32, y: f32) {
    let (first, last) = (j.shoulder[0], j.shoulder[j.shoulder.len() - 1]);
    let face = (first[0] - last[0]).hypot(first[1] - last[1]) as f32;
    let sc = if face.max(2.0 * j.mortise_mm as f32) * 0.5 < VIEW[0] - 14.0 { 0.5 } else { 0.2 };
    let half = [VIEW[0] / sc / 2.0, VIEW[1] / sc / 2.0].map(f64::from);
    let mid = j.center;
    let (lo, hi) = ([mid[0] - half[0], mid[1] - half[1]], [mid[0] + half[0], mid[1] + half[1]]);
    let (x0, y0) = (x + 3.0, y - 14.0);
    let at = |p: [f64; 2]| [x0 + (p[0] - lo[0]) as f32 * sc, y0 - (p[1] - lo[1]) as f32 * sc];

    ops.extend(text_ops(&format!("{}   {} {} {}", j.title, j.pieces[0], if j.loose_tongue || j.fingers { "aan" } else { "in" }, j.pieces[1]), 9.0, x + 3.0, y - 5.0, font_bold(), DEEP_FORGE));
    ops.extend(text_ops(j.method, 7.5, x + 3.0, y - 9.5, font(), GREY));

    for (outline, fill) in [(&j.outlines[1], RECEIVER), (&j.outlines[0], SOURCE)] {
        let part = window(&polygon_of(outline), lo, hi);
        ops.extend(area_ops(part.into_iter().map(at).collect(), Some(fill), DEEP_FORGE, 0.4, false));
    }
    let cut = |path: &[[f64; 2]]| window(path, lo, hi).into_iter().map(at).collect::<Vec<_>>();
    let [c, s] = j.direction;
    let local = |u: f64, v: f64| [mid[0] + u * c - v * s, mid[1] + u * s + v * c];
    if j.fingers {
        // the fingers at their real pitch, as one line over the shoulder
        let count = (j.width_mm / 3.8).floor().max(1.0) as usize * 2;
        let reach = j.tenon_mm / 2.0;
        for i in 0..count {
            let v = |n: usize| j.width_mm * (n as f64 / count as f64 - 0.5);
            let u = |n: usize| if n % 2 == 0 { -reach } else { reach };
            let (p, q) = (at(local(u(i), v(i))), at(local(u(i + 1), v(i + 1))));
            ops.extend(line_ops(p[0], p[1], q[0], q[1], TENON, 0.6));
        }
    } else if !j.loose_tongue {
        ops.extend(area_ops(cut(&j.source_cut), Some(TENON), DEEP_FORGE, 0.5, false));
    } else {
        // the tongue itself: its length on both sides of the mitre
        let (w, l) = (j.width_mm / 2.0, j.tenon_mm);
        let tongue = [local(-l, -w), local(l, -w), local(l, w), local(-l, w)];
        ops.extend(area_ops(cut(&tongue), Some(TENON), DEEP_FORGE, 0.5, false));
        ops.extend(area_ops(cut(&j.source_cut), None, DEEP_FORGE, 0.6, true));
    }
    ops.extend(area_ops(cut(&j.receiver_cut), None, DEEP_FORGE, 0.6, true));
    if !j.fingers {
        for pair in j.shoulder.windows(2) {
            let inside = |p: &[f64; 2]| (0..2).all(|i| p[i] >= lo[i] && p[i] <= hi[i]);
            if !pair.iter().all(inside) { continue; }
            let (a, b) = (at(pair[0]), at(pair[1]));
            ops.extend(line_ops(a[0], a[1], b[0], b[1], (0.75, 0.22, 0.17), 0.8));
        }
    }
    // the frame of the window
    ops.extend(area_ops(vec![[x0, y0], [x0 + VIEW[0], y0], [x0 + VIEW[0], y0 - VIEW[1]], [x0, y0 - VIEW[1]]], None, (0.8, 0.8, 0.8), 0.3, false));

    // the depth: the shoulder seen along the insertion axis, inside on the left
    let dsc = if depth * 0.5 <= 54.0 { 0.5 } else { 0.2 };
    let (sx, sw) = (x0 + VIEW[0] + 5.0, depth * dsc);
    let sh = (face * dsc).min(VIEW[1] - 22.0);
    let sy = y0 - 10.0 - sh;
    ops.extend(area_ops(vec![[sx, sy], [sx + sw, sy], [sx + sw, sy + sh], [sx, sy + sh]], Some(SOURCE), DEEP_FORGE, 0.4, false));
    let off = ((mid[0] - j.shoulder[0][0]).hypot(mid[1] - j.shoulder[0][1]) as f32 * dsc).clamp(0.0, sh);
    let tw = (j.width_mm as f32 * dsc).min(sh);
    let ty = (sy + sh - off - tw / 2.0).clamp(sy, (sy + sh - tw).max(sy));
    let mut marks = vec![0.0_f32];
    for z in &j.z_from_inside_mm {
        let (z0, z1) = (z[0] as f32, z[1] as f32);
        ops.extend(area_ops(vec![[sx + z0 * dsc, ty], [sx + z1 * dsc, ty], [sx + z1 * dsc, ty + tw], [sx + z0 * dsc, ty + tw]], Some(TENON), DEEP_FORGE, 0.4, false));
        marks.extend([z0, z1]);
    }
    marks.push(depth);
    // every wall and tongue in the depth, under each other in two rows
    for (i, pair) in marks.windows(2).enumerate() {
        let (p, q) = (sx + pair[0] * dsc, sx + pair[1] * dsc);
        let line = sy - if i % 2 == 0 { 4.0 } else { 9.0 };
        ops.extend(line_ops(p, line, q, line, (0.1, 0.1, 0.1), 0.25));
        for c in [p, q] { ops.extend(line_ops(c, line - 0.8, c, line + 0.8, (0.1, 0.1, 0.1), 0.5)); }
        ops.extend(text_ops(&number(f64::from(pair[1] - pair[0])), 6.5, (p + q) / 2.0 - 2.0, line - 3.2, font(), (0.1, 0.1, 0.1)));
    }
    ops.extend(text_ops("binnen", 6.5, sx, sy + sh + 1.5, font(), GREY));
    ops.extend(text_ops("buiten", 6.5, sx + sw - 6.5, sy + sh + 1.5, font(), GREY));

    // length of the tenon along its axis, and its width across it
    let w = j.width_mm / 2.0;
    let side = |u: f64, v: f64| at(local(u, v));
    let shift = |u: f32, v: f32| [(u * c as f32 - v * s as f32), -(u * s as f32 + v * c as f32)];
    let start = if j.fingers { -j.tenon_mm / 2.0 } else { 0.0 };
    measure(ops, side(start, w), side(start + j.tenon_mm, w), shift(0.0, 9.0), &number(j.tenon_mm));
    measure(ops, side(j.tenon_mm, -w), side(j.tenon_mm, w), shift(((j.mortise_mm - j.tenon_mm) as f32) * sc + 6.0, 0.0), &number(j.width_mm));

    let mut line = y0 - VIEW[1] - 5.0;
    let mut say = |t: String| { ops.extend(text_ops(&t, 7.5, x0, line, font(), DEEP_FORGE)); line -= 4.2; };
    say(if j.fingers {
        format!("Vingers {}, over de hele naad van {}", number(j.tenon_mm), number(j.width_mm))
    } else if j.loose_tongue {
        format!("Tong {} per zijde ({} totaal), sleuf {} diep, breed {}", number(j.tenon_mm), number(2.0 * j.tenon_mm), number(j.mortise_mm), number(j.width_mm))
    } else {
        format!("Pen {}, gat {} diep, breed {}, overmaat op de plank {}", number(j.tenon_mm), number(j.mortise_mm), number(j.width_mm), number(j.extension_mm))
    });
    if !j.fingers { say(format!("Vanaf binnen (Z): {}", crate::production::z_band_text(&j.z_from_inside_mm).replace('.', ","))); }
    say(format!("Hart op de schouder: X {} / Y {} vanaf kozijn linksboven", number(mid[0]), number(mid[1])));
    if let Some([p, q]) = j.angles_deg {
        say(format!("Hoek met de schouder: {} {} gr. / {} {} gr.", j.pieces[0], format!("{p:.2}").replace('.', ","), j.pieces[1], format!("{q:.2}").replace('.', ",")));
    }
    say(format!("Aanzicht 1:{}, diepte 1:{}", (1.0 / sc).round(), (1.0 / dsc).round()));
}

/// A size as the workshop reads it: a comma, and no empty decimal.
fn number(v: f64) -> String {
    let text = format!("{v:.1}");
    text.strip_suffix(".0").map_or_else(|| text.replace('.', ","), str::to_owned)
}
