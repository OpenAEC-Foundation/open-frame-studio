//! PDF export for kozijnstaat, workshop drawing, and production lists.
//!
//! Uses printpdf 0.9 Op-based API.

use printpdf::*;

use super::pdf_font;
use crate::kozijn::{Kozijn, Material, PanelType, Project, WoodType};
use crate::production::ProductionData;
mod workshop_dimensions;

const DEEP_FORGE: (f32, f32, f32) = (0.212, 0.212, 0.243);
const AMBER: (f32, f32, f32) = (0.851, 0.467, 0.024);
const LIGHT_GRAY: (f32, f32, f32) = (0.906, 0.898, 0.906);
const ALT_ROW: (f32, f32, f32) = (0.961, 0.961, 0.957);
const GRID_CLR: (f32, f32, f32) = (0.8, 0.8, 0.8);
const WHITE_C: (f32, f32, f32) = (1.0, 1.0, 1.0);

const A4_W: f32 = 297.0;
const A4_H: f32 = 210.0;
const A3_W: f32 = 420.0;
const A3_H: f32 = 297.0;

fn col(c: (f32, f32, f32)) -> Color {
    Color::Rgb(Rgb { r: c.0, g: c.1, b: c.2, icc_profile: None })
}

fn font() -> PdfFontHandle { pdf_font::regular() }
fn font_bold() -> PdfFontHandle { pdf_font::bold() }

fn text_ops(s: &str, size: f32, x: f32, y: f32, f: PdfFontHandle, c: (f32, f32, f32)) -> Vec<Op> {
    vec![
        Op::SetFillColor { col: col(c) },
        Op::StartTextSection,
        Op::SetFont { font: f, size: Pt(size) },
        Op::SetTextCursor { pos: Point { x: Mm(x).into(), y: Mm(y).into() } },
        Op::ShowText { items: vec![TextItem::Text(pdf_font::shown(s))] },
        Op::EndTextSection,
    ]
}

fn fill_rect_ops(x: f32, y: f32, w: f32, h: f32, c: (f32, f32, f32)) -> Vec<Op> {
    vec![
        Op::SetFillColor { col: col(c) },
        Op::DrawPolygon { polygon: Polygon {
            rings: vec![PolygonRing {
                points: vec![
                    LinePoint { p: Point { x: Mm(x).into(), y: Mm(y).into() }, bezier: false },
                    LinePoint { p: Point { x: Mm(x+w).into(), y: Mm(y).into() }, bezier: false },
                    LinePoint { p: Point { x: Mm(x+w).into(), y: Mm(y+h).into() }, bezier: false },
                    LinePoint { p: Point { x: Mm(x).into(), y: Mm(y+h).into() }, bezier: false },
                ],
            }],
            mode: PaintMode::Fill,
            winding_order: WindingOrder::NonZero,
        }},
    ]
}

fn line_ops(x1: f32, y1: f32, x2: f32, y2: f32, c: (f32, f32, f32), t: f32) -> Vec<Op> {
    vec![
        Op::SetOutlineColor { col: col(c) },
        Op::SetOutlineThickness { pt: Pt(t) },
        Op::DrawLine { line: Line {
            points: vec![
                LinePoint { p: Point { x: Mm(x1).into(), y: Mm(y1).into() }, bezier: false },
                LinePoint { p: Point { x: Mm(x2).into(), y: Mm(y2).into() }, bezier: false },
            ],
            is_closed: false,
        }},
    ]
}

fn save_doc(doc: &PdfDocument, path: &str) -> Result<(), String> {
    let mut warnings = Vec::new();
    let bytes = doc.save(&PdfSaveOptions::default(), &mut warnings);
    std::fs::write(path, bytes).map_err(|e| format!("Kan PDF niet opslaan: {}", e))
}

// ══════════════════════════════════════════════════════════════
// Kozijnstaat PDF
// ══════════════════════════════════════════════════════════════

pub fn generate_kozijnstaat_pdf(project: &Project, output_path: &str) -> Result<(), String> {
    const HEADERS: [&str; 11] = ["Merk", "Naam", "B (mm)", "H (mm)", "Materiaal", "Indeling", "Aantal", "Vaktypen", "Vulling", "Binnen", "Buiten"];
    const WIDTHS: [f32; 11] = [18.0, 48.0, 16.0, 16.0, 30.0, 22.0, 13.0, 30.0, 34.0, 20.0, 20.0];
    let mut doc = pdf_font::document("Kozijnstaat");
    let margin: f32 = 15.0;
    let rh: f32 = 6.0;
    let tw: f32 = WIDTHS.iter().sum();
    let first_row = A4_H - margin - 20.0;
    let per_page = ((first_row - rh - margin - 8.0) / rh) as usize;
    let frames: Vec<&Kozijn> = project.kozijnen.iter().collect();
    let pages: Vec<&[&Kozijn]> = if frames.is_empty() { vec![&[]] } else { frames.chunks(per_page).collect() };
    let info: Vec<&str> = [&project.project_info.number, &project.project_info.client]
        .into_iter().map(|s| s.trim()).filter(|s| !s.is_empty()).collect();

    for (page, rows) in pages.iter().enumerate() {
        let mut ops = Vec::new();
        ops.extend(text_ops(&format!("Kozijnstaat - {}", project.project_info.name), 18.0, margin, A4_H - margin, font_bold(), DEEP_FORGE));
        ops.extend(text_ops(&info.join(" | "), 10.0, margin, A4_H - margin - 8.0, font(), (0.5, 0.5, 0.5)));
        let mut y = first_row;
        ops.extend(fill_rect_ops(margin, y - rh, tw, rh, DEEP_FORGE));
        let mut x = margin;
        for (header, width) in HEADERS.iter().zip(WIDTHS) {
            ops.extend(text_ops(header, 7.0, x + 1.0, y - rh + 1.5, font_bold(), WHITE_C));
            x += width;
        }
        ops.extend(line_ops(margin, y - rh, margin + tw, y - rh, AMBER, 1.5));
        y -= rh;
        for (ri, kozijn) in rows.iter().enumerate() {
            if ri % 2 == 1 {
                ops.extend(fill_rect_ops(margin, y - rh, tw, rh, ALT_ROW));
            }
            let f = &kozijn.frame;
            let values = [
                kozijn.mark.clone(), kozijn.name.clone(),
                format!("{}", f.outer_width as i64), format!("{}", f.outer_height as i64),
                mat_label(&f.material), layout_label(kozijn),
                crate::ifc_marks::count(kozijn).to_string(),
                cell_types(kozijn), cell_infills(kozijn),
                f.color_inside.clone(), f.color_outside.clone(),
            ];
            let mut x = margin;
            for (value, width) in values.iter().zip(WIDTHS) {
                ops.extend(text_ops(&fitted_cell(value, width), 7.0, x + 1.0, y - rh + 1.5, font(), DEEP_FORGE));
                x += width;
            }
            ops.extend(line_ops(margin, y - rh, margin + tw, y - rh, GRID_CLR, 0.3));
            y -= rh;
        }
        let total: usize = frames.iter().map(|k| crate::ifc_marks::count(k)).sum();
        ops.extend(text_ops(
            &format!("{} merken, {total} kozijnen   |   blad {} van {}   |   Open Frame Studio", frames.len(), page + 1, pages.len()),
            8.0, margin, margin, font(), (0.5, 0.5, 0.5),
        ));
        doc.pages.push(PdfPage::new(Mm(A4_W), Mm(A4_H), ops));
    }
    save_doc(&doc, output_path)
}

/// The division of a frame: columns by rows, or the number of cells of a free one.
fn layout_label(kozijn: &Kozijn) -> String {
    if kozijn.layout.is_some() {
        let n = kozijn.vakken().len();
        return format!("vrij, {n} {}", if n == 1 { "vak" } else { "vakken" });
    }
    format!("{} × {}", kozijn.grid.columns.len(), kozijn.grid.rows.len())
}

// ══════════════════════════════════════════════════════════════
// Workshop drawing PDF
// ══════════════════════════════════════════════════════════════

/// Elevation coordinates are y-down. Sampling a circular edge at this scale
/// keeps the sagitta under 0.02 mm on paper and includes each exact end point.
fn workshop_contour(ops: &mut Vec<Op>, contour: &crate::curved_contour::Contour,
    origin: [f32; 2], scale: f32, fill: (f32, f32, f32)) {
    use crate::curved_contour::Segment;
    let mut points = Vec::new();
    for edge in &contour.segments {
        let steps = match edge {
            Segment::Line { .. } => 1,
            Segment::Arc { radius, sweep_angle, .. } => {
                let paper_r = radius * f64::from(scale);
                (sweep_angle.abs() * (paper_r / (8.0 * 0.02)).sqrt()).ceil().max(2.) as usize
            }
        };
        for n in 0..steps {
            let [x, y] = edge.point(n as f64 / steps as f64);
            points.push(LinePoint { p: Point {
                x: Mm(origin[0] + x as f32 * scale).into(),
                y: Mm(origin[1] - y as f32 * scale).into(),
            }, bezier: false });
        }
    }
    if points.len() >= 3 {
        ops.push(Op::SetFillColor { col: col(fill) });
        ops.push(Op::DrawPolygon { polygon: Polygon { rings: vec![PolygonRing { points }],
            mode: PaintMode::FillStroke, winding_order: WindingOrder::NonZero } });
    }
}

fn workshop_infill(cell: &crate::geometry::CellRect, kozijn: &Kozijn) -> Option<&'static str> {
    use crate::layout::Vakvulling;
    match &cell.vulling {
        Some(Vakvulling::Buiten) => None,
        Some(Vakvulling::Glas { .. }) => Some("VG"),
        Some(Vakvulling::Raam { .. }) => Some("Raam"),
        Some(Vakvulling::Deur { .. }) => Some("Deur"),
        Some(Vakvulling::Paneel { .. }) => Some("PN"),
        Some(Vakvulling::Rooster) => Some("VR"),
        None => kozijn.cells.get(cell.cell_index).map(|c| panel_label(c.panel_type)),
    }
}

pub fn generate_workshop_pdf(
    kozijn: &Kozijn,
    project: &Project,
    output_path: &str,
) -> Result<(), String> {
    generate_workshop_pdf_in(kozijn, project, output_path, crate::connection_section::Lang::Nl)
}

/// The workshop drawing with the texts of the connection page in `lang`. The
/// drawing itself and its title block are still in Dutch.
pub fn generate_workshop_pdf_in(
    kozijn: &Kozijn,
    project: &Project,
    output_path: &str,
    lang: crate::connection_section::Lang,
) -> Result<(), String> {
    let mut doc = pdf_font::document("Werkplaatstekening");
    let mut ops = Vec::new();
    let margin: f32 = 15.0;
    let tb_h: f32 = 40.0;
    let daw = A3_W - 2.0 * margin;
    let dah = A3_H - 2.0 * margin - tb_h;

    let frame = &kozijn.frame;
    let oh = frame.outer_height as f32;
    let geometry = crate::geometry::compute_2d_geometry(kozijn);
    let envelope = geometry.curved_frame.as_ref().map(|curve| curve.outer.bounds());
    let physical = envelope.as_ref().unwrap_or(&geometry.outer_rect);

    // Title block
    ops.extend(fill_rect_ops(margin, margin, daw, tb_h, DEEP_FORGE));
    ops.extend(line_ops(margin, margin + tb_h, margin + daw, margin + tb_h, AMBER, 3.0));
    let pi = &project.project_info;
    ops.extend(text_ops("Open Frame Studio", 14.0, margin + 8.0, margin + tb_h - 14.0, font_bold(), WHITE_C));
    ops.extend(text_ops("OpenAEC Foundation", 8.0, margin + 8.0, margin + tb_h - 20.0, font(), AMBER));

    // Project info
    let px = margin + 90.0;
    ops.extend(text_ops(&pi.name, 10.0, px, margin + tb_h - 14.0, font_bold(), WHITE_C));
    ops.extend(text_ops(
        &format!("Nr: {} | {}", pi.number, pi.client),
        8.0, px, margin + tb_h - 22.0, font(), (0.8, 0.8, 0.8),
    ));

    // Kozijn info
    let kx = margin + 220.0;
    ops.extend(text_ops(&kozijn.mark, 16.0, kx, margin + tb_h - 20.0, font_bold(), AMBER));
    ops.extend(text_ops(&kozijn.name, 9.0, kx + 30.0, margin + tb_h - 18.0, font(), WHITE_C));
    ops.extend(text_ops(
        &format!("{} x {} mm | {}", workshop_dimensions::mm(physical.width),
            workshop_dimensions::mm(physical.height), mat_label(&frame.material)),
        8.0, kx, margin + tb_h - 28.0, font(), (0.8, 0.8, 0.8),
    ));

    // Scale
    let dim_m: f32 = 25.0;
    let aw = daw - 2.0 * dim_m;
    let ah = dah - 2.0 * dim_m;
    // The frame with what stands outside it: a cap above, consoles below (#17).
    let [left, top, right, bottom] = kozijn.trim_extents().map(|v| v as f32);
    let (tw, th) = (right - left, bottom - top);
    let fitted_scale = (aw / tw).min(ah / th) * 0.85;
    let sc = 1.0 / (1.0 / fitted_scale).ceil().max(1.0);
    let ox = margin + dim_m + (aw - tw * sc) / 2.0 - left * sc;
    let oy = margin + tb_h + dim_m + (ah - th * sc) / 2.0 + (bottom - oh) * sc;

    let sx = |v: f32| -> f32 { ox + v * sc };
    let sy = |v: f32| -> f32 { oy + v * sc };

    if let Some(curve) = &geometry.curved_frame {
        let origin = [ox, sy(oh)];
        if geometry.curved_divider_timber.iter().any(|p| p.start.machining_status.is_some()) {
            ops.extend(text_ops("Koppen in aanzicht op de daglijn. Afkortmaat en bewerkingsstatus per kop staan in de zaaglijst.",
                8.0, margin + 35.0, margin + tb_h + 5.0, font(), DEEP_FORGE));
        }
        ops.push(Op::SetOutlineColor { col: col(DEEP_FORGE) });
        ops.push(Op::SetOutlineThickness { pt: Pt(0.45) });
        if geometry.curved_timber.is_empty() {
            workshop_contour(&mut ops, &curve.outer, origin, sc, LIGHT_GRAY);
            workshop_contour(&mut ops, &curve.day, origin, sc, WHITE_C);
        } else {
            for member in &geometry.curved_timber {
                workshop_contour(&mut ops, &member.outline, origin, sc, LIGHT_GRAY);
                for notch in &member.masonry_notches {
                    workshop_contour(&mut ops, &member.outline.clone().clipped(notch), origin, sc, WHITE_C);
                }
            }
        }
        for part in &geometry.curved_divider_timber {
            workshop_contour(&mut ops, &part.outline, origin, sc, LIGHT_GRAY);
        }
        for cell in &geometry.cell_rects {
            let Some(bounds) = &cell.opening_bounds else { continue };
            if bounds.width <= 0. || bounds.height <= 0. { continue; }
            for fit in cell.fits() {
                let Some(edges) = &fit.contours else { continue };
                if let Some(sash) = &edges.sash_outer {
                    workshop_contour(&mut ops, sash, origin, sc, LIGHT_GRAY);
                }
                let inside = fit.bead_position == crate::glaslat::GlaslatPosition::Binnen;
                workshop_contour(&mut ops, if inside { &edges.rebate } else { &edges.day }, origin, sc, LIGHT_GRAY);
                if inside && fit.bead_height < edges.rebate_height {
                    workshop_contour(&mut ops, &edges.bead_inner, origin, sc, LIGHT_GRAY);
                }
                let visible_glass = if fit.bead_height >= edges.rebate_height { &edges.bead_inner } else { &edges.day };
                workshop_contour(&mut ops, visible_glass, origin, sc, WHITE_C);
            }
        }
    } else if frame.shape.shape_type!=crate::kozijn::ShapeType::Rectangular {
        ops.push(Op::SetOutlineColor { col: col(DEEP_FORGE) });
        ops.push(Op::SetOutlineThickness { pt: Pt(0.55) });
        for part in super::outline::parts(kozijn)? {
            if matches!(part.role,"Ornament"|"GlazingBar"){continue}
            for path in std::iter::once(part.path).chain(part.holes){
                if path.len()<3{continue}
                let points=path.iter().map(|&[x,y]|LinePoint{p:Point{x:Mm(sx(x as f32)).into(),y:Mm(sy(oh-y as f32)).into()},bezier:false}).collect();
                ops.push(Op::DrawLine{line:Line{points,is_closed:true}});
            }
        }
    } else {
        // The editor uses y-down elevation coordinates, including unequal dividers and free subdivisions.
        ops.push(Op::SetFillColor { col: col(LIGHT_GRAY) });
        ops.push(Op::SetOutlineColor { col: col(DEEP_FORGE) });
        ops.push(Op::SetOutlineThickness { pt: Pt(0.55) });
        let mut draw_member = |ring: &[[f64; 2]]| {
            let points = ring.iter().map(|&[x, y]| LinePoint {
                p: Point { x: Mm(sx(x as f32)).into(), y: Mm(sy(oh - y as f32)).into() },
                bezier: false,
            }).collect();
            ops.push(Op::DrawPolygon { polygon: Polygon {
                rings: vec![PolygonRing { points }], mode: PaintMode::FillStroke,
                winding_order: WindingOrder::NonZero,
            }});
        };
        for ring in &geometry.frame_polygons { draw_member(ring); }
        let frame_rects = geometry.frame_rects.iter().filter(|_| geometry.frame_polygons.is_empty());
        for r in frame_rects.chain(&geometry.h_dividers).chain(&geometry.v_dividers) {
            if r.width <= 0. || r.height <= 0. { continue; }
            let right = r.x + r.width;
            let bottom = r.y + r.height;
            draw_member(&[[r.x, r.y], [right, r.y], [right, bottom], [r.x, bottom]]);
        }
    }
    for stroke in super::outline::motifs(kozijn){
        if stroke.points.len()<2{continue}
        ops.push(Op::SetOutlineColor { col: col(DEEP_FORGE) });
        ops.push(Op::SetOutlineThickness { pt: Pt((stroke.width as f32*sc*2.8346).max(0.35)) });
        let points=stroke.points.iter().map(|&[x,y]|LinePoint{p:Point{x:Mm(sx(x as f32)).into(),y:Mm(sy(oh-y as f32)).into()},bezier:false}).collect();
        ops.push(Op::DrawLine{line:Line{points,is_closed:false}});
    }
    // Roeden (#17): each bar as a line of its own width along its centre line.
    for cr in &geometry.cell_rects {
        let Some(roeden) = kozijn.roeden_of(cr) else { continue };
        if cr.roeden.is_empty() { continue; }
        ops.push(Op::SetOutlineColor { col: col(DEEP_FORGE) });
        // millimetres on paper to points
        ops.push(Op::SetOutlineThickness { pt: Pt((roeden.width_mm as f32 * sc * 2.8346).max(0.6)) });
        for bar in &cr.roeden {
            let points = bar.points.iter().map(|&[x, y]| LinePoint {
                p: Point { x: Mm(sx(x as f32)).into(), y: Mm(sy(oh - y as f32)).into() },
                bezier: false,
            }).collect();
            ops.push(Op::DrawLine { line: Line { points, is_closed: false } });
        }
    }

    // Ornamental parts (#17): each a block where it stands, with its piece
    // number as on the list of ornamental parts.
    ops.push(Op::SetFillColor { col: col(WHITE_C) });
    ops.push(Op::SetOutlineColor { col: col(DEEP_FORGE) });
    ops.push(Op::SetOutlineThickness { pt: Pt(0.55) });
    for (number, part) in kozijn.made_trim_parts() {
        for (copy, x) in part.places(frame.outer_width).into_iter().enumerate() {
            let x0 = x as f32;
            let (y0, y1) = (oh - part.y as f32, oh - (part.y + part.height_mm) as f32);
            // sawn to its outline, open where it is cut through
            let back = geometry.carved_parts.iter().find(|m| m.number == number && m.copy == copy).and_then(|m| m.layers.first());
            for shape in back.iter().flat_map(|l| &l.shapes) {
                let rings = shape.iter().map(|ring| PolygonRing { points: ring.iter().map(|&[px, py]| LinePoint {
                    p: Point { x: Mm(sx(px as f32)).into(), y: Mm(sy(oh - py as f32)).into() },
                    bezier: false,
                }).collect() }).collect();
                ops.push(Op::DrawPolygon { polygon: Polygon {
                    rings, mode: PaintMode::FillStroke, winding_order: WindingOrder::EvenOdd,
                }});
            }
            ops.extend(text_ops(
                &format!("S{number}"), 6.0, sx(x0) + 1.0, sy((y0 + y1) / 2.0) - 1.0, font(), DEEP_FORGE,
            ));
        }
    }
    // Snijwerk (#17): the lines of each motif where they are cut; a cut-out
    // is drawn heavier than relief.
    ops.push(Op::SetOutlineColor { col: col(DEEP_FORGE) });
    for carved in &geometry.carvings {
        let heavy = carved.technique == crate::carving::CarvingTechnique::CutOut;
        ops.push(Op::SetOutlineThickness { pt: Pt(if heavy { 0.7 } else { 0.3 }) });
        for line in &carved.lines {
            let points = line.iter().map(|&[x, y]| LinePoint {
                p: Point { x: Mm(sx(x as f32)).into(), y: Mm(sy(oh - y as f32)).into() },
                bezier: false,
            }).collect();
            ops.push(Op::DrawLine { line: Line { points, is_closed: false } });
        }
    }
    let mounted=geometry.hs_study.as_ref().and_then(|h|h.installed.as_ref());
    if let Some(m)=mounted {
        for (r,label) in [(&m.moving,"HS"),(&m.fixed,"VAST")] {
            for s in [0.,m.stile] {
                let x=sx((r.x+s) as f32);
                let u=sx((r.x+r.width-s) as f32);
                let y=sy(oh-(r.y+s) as f32);
                let v=sy(oh-(r.y+r.height-s) as f32);
                for (a,b,c,d) in [(x,y,u,y),(u,y,u,v),(u,v,x,v),(x,v,x,y)] {
                    ops.extend(line_ops(a,b,c,d,DEEP_FORGE,0.65));
                }
            }
            ops.extend(text_ops(label,9.,sx((r.x+r.width/2.) as f32)-3.,sy(oh-(r.y+r.height*0.4) as f32),font_bold(),DEEP_FORGE));
        }
        let x=sx(m.handle_x as f32);
        let y=sy(oh-m.handle_y as f32);
        ops.extend(line_ops(x,y-46.*sc,x,y+46.*sc,AMBER,2.));
    }
    if let Some(d)=&geometry.dts {
        if let Some(t)=d.track.as_ref().filter(|_|mounted.is_none()) {
            let top=geometry.cell_rects.iter().filter(|cr|(cr.rect.y+cr.rect.height+d.height-frame.outer_height).abs()<1e-4)
                .map(|cr|oh-cr.rect.y as f32-4.).next().unwrap_or(oh-67.);
            for (moving,span) in [(true,t.sliding),(false,t.fixed)] {
                let gap=if d.hardware.is_some(){0.}else{3.};
                let (l,r)=(span[0] as f32+gap,span[1] as f32-gap);
                let top=d.hardware.as_ref().map_or(top,|h|50.+h.fh as f32);
                let base=if d.hardware.is_some(){50.}else if moving{t.crest as f32+29.}else{d.height as f32+4.};
                let stile=(if d.hardware.is_some(){92_f32}else{67_f32}).min((r-l)/4.).min((top-base)/4.);
                if stile<=0.{continue}
                for inset in [0.,stile] {
                    let (x,y,w,h)=(sx(l+inset),sy(base+inset),sx(r-inset),sy(top-inset));
                    for (a,b,c,e) in [(x,y,w,y),(w,y,w,h),(w,h,x,h),(x,h,x,y)] {
                        ops.extend(line_ops(a,b,c,e,DEEP_FORGE,0.65));
                    }
                }
                let x=sx((l+r)/2.);
                let y=sy(base+0.61*(top-base));
                if moving {
                    if let Some(h)=&d.hardware{
                        let gx=sx(h.handle_x as f32);
                        let gy=sy(50.+h.gh as f32);
                        ops.extend(line_ops(gx,gy-46.*sc,gx,gy+46.*sc,DEEP_FORGE,2.));
                        for bolt in &h.bolts{
                            let end=if d.slide_left{l}else{r};
                            ops.extend(line_ops(sx(end)-2.,sy(65.+*bolt as f32),sx(end)+2.,sy(65.+*bolt as f32),AMBER,1.7));
                        }
                    }
                    let reach=(sx(r)-sx(l))*0.26*if d.slide_left{1.}else{-1.};
                    ops.extend(line_ops(x-reach,y,x+reach,y,DEEP_FORGE,1.3));
                    for dy in [-1.6,1.6]{ops.extend(line_ops(x+reach,y,x+reach*0.68,y+dy,DEEP_FORGE,1.3));}
                }
                ops.extend(text_ops(if moving{"HS"}else{"VAST"},8.,x-3.,y+4.,font_bold(),DEEP_FORGE));
            }
        }
        for b in &d.blocks {
            ops.extend(line_ops(sx(b.x as f32),sy(d.timber_start as f32),sx((b.x+b.width) as f32),sy(d.timber_start as f32),DEEP_FORGE,0.8));
        }
        if let Some(drain)=&d.drain{
            for x in &drain.positions{
                ops.extend(line_ops(sx(*x as f32),sy(drain.outlet[0] as f32-5.),sx(*x as f32),sy(drain.outlet[0] as f32+5.),(0.,0.46,0.62),1.2));
            }
        }
        let label=if d.issue.is_some(){format!("{} {} GEBLOKKEERD - basisprofiel getoond",d.supplier,d.article)}
            else{format!("{} {} / {} - zie montageblad, hout vanaf +{}",d.supplier,d.series,d.article,d.timber_start)};
        ops.extend(text_ops(&label,9.,margin+40.,margin+tb_h+5.,font_bold(),DEEP_FORGE));
    }
    let extra = workshop_dimensions::draw(&mut ops, kozijn, &geometry, [ox, sy(oh)], sc);

    let st = if sc < 1.0 { format!("1:{:.1}", 1.0/sc) } else { format!("{:.1}:1", sc) };
    ops.extend(text_ops(&st, 8.0, margin+5.0, margin+tb_h+5.0, font(), (0.5,0.5,0.5)));

    doc.pages.push(PdfPage::new(Mm(A3_W), Mm(A3_H), ops));
    workshop_dimensions::append_overflow(&mut doc, &kozijn.mark, &extra);
    if let Some(h)=&geometry.hs_study { hs_sheet::append(&mut doc,&kozijn.mark,h); }
    if let Some(d)=&geometry.dts { dts_sheet::append(&mut doc,&kozijn.mark,d); }
    joint_sheet::append(&mut doc, kozijn);
    for ops in connection_pages(kozijn, project, lang) {
        doc.pages.push(PdfPage::new(Mm(A3_W), Mm(A3_H), ops));
    }
    save_doc(&doc, output_path)
}

mod dts_sheet;
mod joint_sheet;
mod hs_sheet;
// ── The connection to the wall ─────────────────────────────────

fn section_fill(kind: crate::connection_section::ShapeKind) -> Option<(f32, f32, f32)> {
    use crate::connection_section::ShapeKind::*;
    match kind {
        Frame | Sash => Some((0.85, 0.73, 0.54)),
        Glass => Some((0.74, 0.88, 0.97)),
        Threshold => Some((0.56, 0.80, 1.0)),
        Cavity => Some(WHITE_C),
        Drawn => None,
        Bead => Some((0.72, 0.53, 0.29)),
        Carrier | Lat => Some((0.72, 0.53, 0.29)),
        OuterLeaf => Some((0.71, 0.40, 0.29)),
        InnerLeaf => Some((0.60, 0.60, 0.60)),
        Insulation => Some((0.90, 0.83, 0.42)),
        Seal => Some((0.29, 0.56, 0.85)),
        Existing => Some(WHITE_C),
        Plaster => Some((0.86, 0.86, 0.84)),
        Mortar => Some((0.80, 0.78, 0.73)),
        Trim => Some((0.86, 0.78, 0.63)),
        SillBrick => Some((0.36, 0.36, 0.36)),
        Sheet => Some((0.55, 0.60, 0.65)),
        Floor => Some((0.80, 0.80, 0.80)),
        Water | Folie => None,
    }
}

/// A page with the section of every side that has a connection: drawn at the
/// largest of 1:2, 1:5 and 1:10 that fits, each with its numbered legend.
/// The tussendorpels and tussenstijlen follow them, four sections to a page.
/// No page when no side has a connection.
fn connection_pages(kozijn: &Kozijn, project: &Project, lang: crate::connection_section::Lang) -> Vec<Vec<Op>> {
    use crate::connection_section::side_name;
    let sides = kozijn.frame.connection_sides();
    if sides.is_empty() {
        return Vec::new();
    }
    let mut sections: Vec<_> = sides.iter().map(|side| (side_name(*side, lang).to_string(), kozijn.connection_section_in(*side, lang))).collect();
    sections.extend(kozijn.divider_sections(lang).into_iter().map(|d| (d.title, d.section)));
    sections.chunks(4).map(|four| connection_page_ops(four, kozijn, project, lang)).collect()
}

fn connection_page_ops(sections: &[(String, crate::connection_section::ConnectionSection)], kozijn: &Kozijn, project: &Project, lang: crate::connection_section::Lang) -> Vec<Op> {
    use crate::connection_section::{note_text, text};
    let margin: f32 = 15.0;
    let header: f32 = 22.0;
    let mut ops = Vec::new();
    ops.extend(fill_rect_ops(margin, A3_H - margin - header, A3_W - 2.0 * margin, header, DEEP_FORGE));
    ops.extend(line_ops(margin, A3_H - margin - header, A3_W - margin, A3_H - margin - header, AMBER, 3.0));
    ops.extend(text_ops(text(lang, "pdf.title"), 14.0, margin + 8.0, A3_H - margin - 10.0, font_bold(), WHITE_C));
    ops.extend(text_ops(
        &format!("{} {}", kozijn.mark, kozijn.name), 10.0, margin + 100.0, A3_H - margin - 10.0, font(), AMBER,
    ));
    ops.extend(text_ops(
        &format!("{} | {}", project.project_info.number, project.project_info.client),
        8.0, margin + 8.0, A3_H - margin - 17.0, font(), (0.8, 0.8, 0.8),
    ));

    let cw = (A3_W - 2.0 * margin) / 2.0;
    let ch = (A3_H - 2.0 * margin - header) / 2.0;
    for (index, (name, section)) in sections.iter().enumerate() {
        let cell_x = margin + (index % 2) as f32 * cw;
        let cell_top = A3_H - margin - header - (index / 2) as f32 * ch;
        let [bx0, by0, bx1, by1] = section.bounds.map(|v| v as f32);
        let (area_w, area_h) = (cw * 0.58 - 6.0, ch - 34.0);
        let sc = [0.5_f32, 0.2, 0.1]
            .into_iter()
            .find(|sc| (bx1 - bx0) * sc <= area_w && (by1 - by0) * sc <= area_h)
            .unwrap_or(0.1);
        let px = |x: f64| cell_x + 3.0 + (x as f32 - bx0) * sc;
        let py = |y: f64| cell_top - 14.0 - (y as f32 - by0) * sc;

        ops.extend(text_ops(
            &format!("{name} ({})", text(lang, if section.is_plan() { "pdf.plan" } else { "pdf.vertical" })),
            9.0, cell_x + 3.0, cell_top - 8.0, font_bold(), DEEP_FORGE,
        ));
        ops.extend(text_ops(&format!("1:{}", (1.0 / sc).round() as i32), 8.0, cell_x + 3.0, cell_top - ch + 12.0, font(), (0.5, 0.5, 0.5)));
        ops.extend(text_ops(
            text(lang, if section.is_plan() { "pdf.outTop" } else { "pdf.outLeft" }),
            7.0, cell_x + 3.0, cell_top - ch + 7.0, font(), (0.5, 0.5, 0.5),
        ));

        ops.push(Op::SetOutlineColor { col: col(DEEP_FORGE) });
        for shape in &section.shapes {
            let points: Vec<LinePoint> = shape.points.iter().map(|p| LinePoint {
                p: Point { x: Mm(px(p[0])).into(), y: Mm(py(p[1])).into() },
                bezier: false,
            }).collect();
            let dash = shape.dash.map_or_else(LineDashPattern::default, |(on, off)| LineDashPattern {
                dash_1: Some(on), gap_1: Some(off), ..Default::default()
            });
            ops.push(Op::SetLineDashPattern { dash });
            if shape.line {
                let (colour, thickness) = match shape.kind {
                    crate::connection_section::ShapeKind::Water => ((0.17, 0.42, 0.23), 1.6),
                    crate::connection_section::ShapeKind::Drawn => (DEEP_FORGE, 0.25),
                    _ => ((0.75, 0.22, 0.17), 0.9),
                };
                ops.push(Op::SetOutlineColor { col: col(colour) });
                ops.push(Op::SetOutlineThickness { pt: Pt(thickness) });
                ops.push(Op::DrawLine { line: Line { points, is_closed: false } });
            } else {
                ops.push(Op::SetOutlineColor { col: col(DEEP_FORGE) });
                ops.push(Op::SetOutlineThickness { pt: Pt(0.3) });
                // the material in its hatch, as the detail model draws it
                let hatch = crate::hatch::of_section(shape.kind, &kozijn.frame.material);
                let shade = |c: [u8; 3]| (c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0);
                let fill = hatch.as_ref().map(|h| shade(h.background)).or(section_fill(shape.kind)).unwrap_or(WHITE_C);
                ops.push(Op::SetFillColor { col: col(fill) });
                ops.push(Op::DrawPolygon { polygon: Polygon {
                    rings: vec![PolygonRing { points }], mode: PaintMode::FillStroke,
                    winding_order: WindingOrder::NonZero,
                }});
                if let Some(hatch) = hatch.filter(|h| !h.lines.is_empty()) {
                    let outline: Vec<[f64; 2]> = shape.points.iter().map(|p| [px(p[0]) as f64, py(p[1]) as f64]).collect();
                    ops.push(Op::SetLineDashPattern { dash: LineDashPattern::default() });
                    ops.push(Op::SetOutlineColor { col: col(shade(hatch.color)) });
                    ops.push(Op::SetOutlineThickness { pt: Pt(0.2) });
                    for line in &hatch.lines {
                        for [a, b] in crate::hatch::segments(&outline, line) {
                            let end = |p: [f64; 2]| LinePoint { p: Point { x: Mm(p[0] as f32).into(), y: Mm(p[1] as f32).into() }, bezier: false };
                            ops.push(Op::DrawLine { line: Line { points: vec![end(a), end(b)], is_closed: false } });
                        }
                    }
                }
            }
        }
        ops.push(Op::SetLineDashPattern { dash: LineDashPattern::default() });
        // the numbers on a white disc, with a line to a part they do not fit in
        for tag in &section.tags {
            let (x, y) = (px(tag.tag[0]), py(tag.tag[1]));
            let at = |x: f32, y: f32| LinePoint { p: Point { x: Mm(x).into(), y: Mm(y).into() }, bezier: false };
            ops.push(Op::SetOutlineColor { col: col(AMBER) });
            ops.push(Op::SetOutlineThickness { pt: Pt(0.5) });
            if tag.at != tag.tag {
                ops.push(Op::DrawLine { line: Line { points: vec![at(px(tag.at[0]), py(tag.at[1])), at(x, y)], is_closed: false } });
            }
            let disc = (0..20).map(|i| {
                let (sin, cos) = (i as f32 * std::f32::consts::PI / 10.0).sin_cos();
                at(x + 1.5 * cos, y + 1.5 * sin)
            }).collect();
            ops.push(Op::SetFillColor { col: col(WHITE_C) });
            ops.push(Op::DrawPolygon { polygon: Polygon {
                rings: vec![PolygonRing { points: disc }], mode: PaintMode::FillStroke, winding_order: WindingOrder::NonZero,
            }});
            let label = tag.n.to_string();
            ops.extend(text_ops(&label, 5.5, x - 0.53 * label.len() as f32, y - 0.7, font_bold(), (0.1, 0.1, 0.1)));
        }

        // the legend beside the drawing, with who delivers what
        let lx = cell_x + cw * 0.58 + 1.0;
        let mut ly = cell_top - 14.0;
        for line in &section.legend {
            let delivery = line.delivery.map(|d| format!("  ({d})")).unwrap_or_default();
            let row = format!("{}  {}{}", line.n, line.text, delivery);
            // a long line a little smaller, so that it stays within its half of the page
            let size = 7.5 * ((cw * 0.42 - 4.0) / (row.chars().count() as f32 * 1.32)).min(1.0);
            ops.extend(text_ops(&row, size, lx, ly, font(), DEEP_FORGE));
            ly -= 4.6;
        }
        ly -= 2.0;
        for note in &section.notes {
            ops.extend(text_ops(note_text(note, lang), 6.5, lx, ly, font(), (0.5, 0.5, 0.5)));
            ly -= 4.0;
        }
    }
    ops.extend(text_ops(text(lang, "pdf.footer"), 7.0, margin + 3.0, margin + 2.0, font(), (0.5, 0.5, 0.5)));
    ops
}

// ══════════════════════════════════════════════════════════════
// Production lists PDF
// ══════════════════════════════════════════════════════════════

pub fn generate_production_pdf(
    production_data: &[ProductionData],
    output_path: &str,
) -> Result<(), String> {
    let mut doc = pdf_font::document("Productiestaten");
    let margin: f32 = 12.0;

    for prod in production_data {
        let mut ops = Vec::new();
        let mut y = A4_H - margin;

        ops.extend(text_ops(
            &format!("Productiestaten - {} {}", prod.kozijn_mark, prod.kozijn_name),
            16.0, margin, y, font_bold(), DEEP_FORGE,
        ));
        if prod.frame_count > 1 {
            y -= 5.5;
            ops.extend(text_ops(&format!("{} kozijnen. De aantallen gelden voor alle kozijnen samen.", prod.frame_count),
                9.0, margin, y, font_bold(), AMBER));
        }
        y -= 10.0;

        if !prod.cut_list.is_empty() {
            let arcs: Vec<_> = prod.cut_list.iter().filter_map(|i| i.arc.as_ref().map(|a| (i, a))).collect();
            ops.extend(text_ops("Kortlijst", 12.0, margin, y, font_bold(), AMBER));
            y -= 6.0;
            if !arcs.is_empty() {
                ops.extend(text_ops("Netto booglengte langs de buitenrand. Bruto ontwikkelde lengte inclusief toeslagen (mm).",
                    8.0, margin, y, font(), DEEP_FORGE));
                y -= 5.0;
                ops.extend(text_ops("Zaaghoeken t.o.v. de lengterichting, bij bogen t.o.v. de raaklijn aan de buitenrand. 90 graden = haaks.",
                    8.0, margin, y, font(), DEEP_FORGE));
                y -= 4.0;
                let h = ["Pos.", "R buiten (mm)", "Boog buiten (mm)", "R hart (mm)", "Boog hart (mm)", "Booghoek buiten (graden)"];
                let w = [25.0, 44.0, 52.0, 44.0, 52.0, 51.0];
                let rows: Vec<_> = arcs.iter().map(|(i, a)| vec![
                    i.piece_id.clone(), format!("{:.1}", a.outer_radius_mm), format!("{:.1}", a.outer_length_mm),
                    format!("{:.1}", a.centerline_radius_mm), format!("{:.1}", a.centerline_length_mm),
                    format!("{:.2}", a.sweep_deg),
                ]).collect();
                y = pdf_table(&mut doc, &mut ops, &prod.kozijn_mark, margin, y, &h, &w, &rows) - 3.0;
            }
            let h = ["Pos.","Onderdeel","Profiel","Materiaal","Netto (mm)","Bruto (mm)","Begin (graden)","Eind (graden)","Aantal"];
            let w = [25.0,36.0,64.0,29.0,21.0,21.0,28.0,28.0,16.0_f32];
            let with_curved_cuts = prod.cut_list.iter().any(|i| i.has_curved_cut());
            if prod.cut_list.iter().any(|i| i.divider_start.is_some()) {
                y = ensure_table_space(&mut doc, &mut ops, &prod.kozijn_mark, y, 17.0);
                ops.extend(text_ops("Meet de nettolengte van lang punt tot lang punt. Bij een ronde of samengestelde kop geldt de hoek tussen de koorde en de lengterichting.",
                    8.0, margin, y, font(), DEEP_FORGE));
                y -= 5.0;
            }
            let mm = if with_curved_cuts { 1 } else { 0 };
            let deg = if with_curved_cuts { 2 } else { 0 };
            let rows: Vec<Vec<String>> = prod.cut_list.iter().map(|i| vec![
                i.piece_id.clone(), i.member_label_nl().into(), i.profile_name.clone(),
                i.material.clone(), format!("{:.*}", mm, i.net_length_mm),
                prod.blank_length_mm(i).map(|v| format!("{:.*}", mm, v)).unwrap_or_else(|| "Onbepaald".into()),
                crate::production::CutListItem::end_text(i.miter_left_deg, i.start_cope_radius_mm, deg),
                crate::production::CutListItem::end_text(i.miter_right_deg, i.end_cope_radius_mm, deg),
                format!("{}", i.quantity),
            ]).collect();
            y = pdf_table(&mut doc, &mut ops, &prod.kozijn_mark, margin, y, &h, &w, &rows);
            y -= 4.0;
            let system_heads: Vec<_> = prod.cut_list.iter().filter(|i| i.has_system_heads()).map(|i| {
                let status = |end: &Option<crate::curved_timber::DividerEnd>| {
                    end.as_ref().and_then(|e| e.machining_status).map_or("", |s| s.label_nl()).to_owned()
                };
                vec![i.piece_id.clone(), status(&i.divider_start), status(&i.divider_end),
                    i.system_saw_cut_mm().map_or_else(|| "Onbepaald".to_owned(), |v| format!("{v:.1}"))]
            }).collect();
            if !system_heads.is_empty() {
                y = ensure_table_space(&mut doc, &mut ops, &prod.kozijn_mark, y, 27.0);
                ops.extend(text_ops("Bewerking T-profielen", 12.0, margin, y, font_bold(), AMBER));
                y -= 5.0;
                ops.extend(text_ops("De kopradius en koordehoek beschrijven de aansluiting in aanzicht. GLM is de PVC-zaagmaat voor de standaardverbinder, exclusief zaagsnede.",
                    8.0, margin, y, font(), DEEP_FORGE));
                y -= 4.5;
                let h = ["Pos.", "Fabrikantbewerking begin", "Fabrikantbewerking eind", "PVC GLM (mm)"];
                let w = [28.0, 98.0, 98.0, 40.0];
                y = pdf_table(&mut doc, &mut ops, &prod.kozijn_mark, margin, y, &h, &w, &wrap_details(&system_heads)) - 4.0;
            }
            if !prod.shape_checks.is_empty() {
                y = ensure_table_space(&mut doc, &mut ops, &prod.kozijn_mark, y, 24.0);
                ops.extend(text_ops("Controle gebogen en gevormde stukken", 12.0, margin, y, font_bold(), AMBER));
                y -= 5.0;
                ops.extend(text_ops("Richtwaarden, geen norm: de werkplaats beslist.", 8.0, margin, y, font(), DEEP_FORGE));
                y -= 3.5;
                let rows: Vec<_> = prod.shape_checks.iter().map(|c| vec![c.piece_id.clone(), c.text_nl()]).collect();
                y = pdf_table(&mut doc, &mut ops, &prod.kozijn_mark, margin, y, &["Pos.", "Aandachtspunt"], &[40.0, 200.0], &rows) - 4.0;
            }
            for kind in super::arch_joints::KINDS {
                let joints: Vec<_> = prod.arch_joints.iter().filter(|j| j.joint.kind == kind).collect();
                if joints.is_empty() { continue; }
                let ring = kind == crate::curved_timber::ArchJointKind::RingSeam;
                use crate::curved_timber::ArchJointKind::{FingerScarf, LooseTongue};
                let side = if ring { "Naad" } else if kind.is_free() { "Hoek" } else { "Voet" };
                y = ensure_table_space(&mut doc, &mut ops, &prod.kozijn_mark, y, if ring { 67.0 } else { 62.0 });
                let title = match kind {
                    LooseTongue => "Hoeken in verstek - losse tong".to_owned(),
                    FingerScarf => "Vingerlassen - vingers 15 mm, steek 3,8 mm, vingertop 0,42 mm".to_owned(),
                    k if k.is_free() => "Haakse hoeken - pen en gat".to_owned(),
                    _ => format!("{} - pen en gat", super::arch_joints::table_name(kind)),
                };
                ops.extend(text_ops(&title, 12.0, margin, y, font_bold(), AMBER));
                y -= 5.0;
                if ring {
                    ops.extend(text_ops("De bovenboog loopt van links naar rechts, de onderboog van rechts naar links. Begin en eind volgen de eigen boog.",
                        8.0, margin, y, font(), DEEP_FORGE));
                    y -= 4.5;
                }
                if kind == LooseTongue {
                    ops.extend(text_ops("De tong is een los deel: beide stukken krijgen een sleuf. Penlengte en gatdiepte gelden per zijde, haaks op het verstek.",
                        8.0, margin, y, font(), DEEP_FORGE));
                    y -= 4.5;
                }
                ops.extend(text_ops("Schouderhoek in graden vanaf de lengteas of buitenraaklijn. Penlengte en gatdiepte in mm langs de insteekas vanaf het hart van de gatmond.",
                    8.0, margin, y, font(), DEEP_FORGE));
                y -= 4.5;
                ops.extend(text_ops("Overmaat telt eenmaal mee in de bruto lengte voorbij het langpunt, bij de boog in de ontwikkelde buitenlengte. Z-banden in mm vanaf het binnenvlak.",
                    8.0, margin, y, font(), DEEP_FORGE));
                y -= 3.5;
                let h = [side, "Penstuk / kop", "Gatstuk / kop", "Hoek pen", "Hoek gat", "Aantal", "Penlengte", "Gatdiepte", "Bodemvrij", "Overmaat", "Breedte", "Z-banden"];
                let w = [14., 40., 40., 20., 20., 12., 18., 18., 18., 17., 16., 39.];
                let mut sizes = Vec::new();
                let mut locations = Vec::new();
                let xy = |[x, y]: [f64; 2]| format!("{x:.1}, {y:.1}");
                for row in &joints {
                    let j = &row.joint;
                    let mut dims = vec![row.side_nl(), format!("{} / {}", row.piece_id, row.end.label_nl()),
                        format!("{} / {}", row.receiver_piece_id, row.receiver_end.label_nl()),
                        format!("{:.2}", j.source_angle_deg), format!("{:.2}", j.receiver_angle_deg)];
                    let mut loc = vec![row.side_nl(), xy(j.shoulder_face[0]), xy(j.shoulder_face[1])];
                    if let Some(t) = &j.tenon {
                        let [a, b] = t.tip;
                        dims.push(t.z_from_inside_mm.len().to_string());
                        dims.extend([t.tenon_length_mm, t.mortise_depth_mm, t.bottom_clearance_mm,
                            t.blank_extension_mm, (a[0] - b[0]).hypot(a[1] - b[1])].map(|n| format!("{n:.1}")));
                        dims.push(crate::production::z_band_text(&t.z_from_inside_mm));
                        let [x, y] = t.shoulder_center;
                        let [ox, oy] = j.shoulder_face[0];
                        let [a, b] = t.bottom;
                        loc.extend([xy(t.shoulder_center), format!("{:.1}", (x - ox).hypot(y - oy)),
                            format!("{:.2}", t.direction[1].atan2(t.direction[0]).to_degrees().rem_euclid(360.)),
                            xy([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5])]);
                    }
                    sizes.push(dims);
                    locations.push(loc);
                }
                y = pdf_table(&mut doc, &mut ops, &prod.kozijn_mark, margin, y, &h, &w, &sizes) - 5.0;
                ops.extend(text_ops("Afstellen gatstuk. X rechts en Y omlaag vanaf kozijn linksboven. Afstand tot het hart langs de schouder vanaf buitenpunt. Insteekhoek rechtsom vanaf X+.",
                    8.0, margin, y, font(), DEEP_FORGE));
                y -= 3.5;
                let h = [side, "Buitenpunt X, Y", "Dagpunt X, Y", "Hart gatmond X, Y", "Afstand tot hart (mm)", "Insteekhoek (graden)", "Hart gatbodem X, Y"];
                let w = [14., 37., 37., 41., 47., 44., 42.];
                y = pdf_table(&mut doc, &mut ops, &prod.kozijn_mark, margin, y, &h, &w, &locations) - 5.0;
                for row in joints {
                    if let Some(issue) = row.joint.issue {
                        y = ensure_table_space(&mut doc, &mut ops, &prod.kozijn_mark, y, 9.0);
                        let note = format!("{}   {} / {}   {}   (opgegeven pen {:.1} mm)",
                            row.side_nl(), row.piece_id, row.receiver_piece_id, issue, row.joint.requested_length_mm);
                        ops.extend(text_ops(&note, 8.0, margin, y, font_bold(), DEEP_FORGE));
                        y -= 5.0;
                    }
                }
            }
            let mut heads = Vec::new();
            for item in &prod.cut_list {
                for (name, end) in [("Begin", &item.divider_start), ("Eind", &item.divider_end)] {
                    let Some(end) = end else { continue };
                    if end.radius_mm.is_none() && end.segments.len() == 1 && (end.angle_deg - 90.0).abs() < 1e-7 { continue; }
                    for edge in &end.segments {
                        use crate::curved_contour::Segment;
                        let xy = |[x, y]: [f64; 2]| format!("{x:.1}, {y:.1}");
                        let (kind, center, radius, sweep) = match edge {
                            Segment::Line { .. } => ("Recht", String::new(), String::new(), String::new()),
                            Segment::Arc { center, radius, sweep_angle, .. } =>
                                ("Ronding", xy(*center), format!("{radius:.1}"), format!("{:.2}", sweep_angle.to_degrees())),
                        };
                        heads.push(vec![item.piece_id.clone(), name.into(), kind.into(), format!("{:.1}", end.edge_offsets_mm[0]),
                            format!("{:.1}", end.edge_offsets_mm[1]), xy(edge.from()), xy(edge.to()), center, radius, sweep]);
                    }
                }
            }
            if !heads.is_empty() {
                y = ensure_table_space(&mut doc, &mut ops, &prod.kozijn_mark, y, 32.0);
                ops.extend(text_ops("Kopprofielen van tussenstijlen en tussendorpels", 12.0, margin, y, font_bold(), AMBER));
                y -= 5.0;
                ops.extend(text_ops("Insprong in mm vanaf het langste punt van de kop. Bij een stijl is rand 1 links en rand 2 rechts. Bij een dorpel is rand 1 boven en rand 2 onder.",
                    8.0, margin, y, font(), DEEP_FORGE));
                y -= 4.5;
                ops.extend(text_ops("Begin is boven bij een stijl en links bij een dorpel. X en Y in mm vanaf kozijn linksboven, naar rechts en omlaag. De booghoek is positief met de klok mee.",
                    8.0, margin, y, font(), DEEP_FORGE));
                y -= 3.5;
                let h = ["Pos.", "Kop", "Vorm", "Insprong rand 1", "Insprong rand 2", "Van X, Y", "Naar X, Y", "Middelpunt X, Y", "Radius (mm)", "Boog (graden)"];
                let w = [26.0, 15.0, 19.0, 26.0, 26.0, 34.0, 34.0, 40.0, 24.0, 24.0];
                y = pdf_table(&mut doc, &mut ops, &prod.kozijn_mark, margin, y, &h, &w, &heads) - 6.0;
            }
            if !prod.divider_joints.is_empty() {
                y = ensure_table_space(&mut doc, &mut ops, &prod.kozijn_mark, y, 34.0);
                ops.extend(text_ops("Pen-en-gatverbindingen tussenhout", 12.0, margin, y, font_bold(), AMBER));
                y -= 5.0;
                ops.extend(text_ops("Penlengte en gatdiepte langs de houtas vanaf het schouderhart. Overmaat is de extra blanklengte voorbij het langste punt van de kop.",
                    8.0, margin, y, font(), DEEP_FORGE));
                y -= 4.5;
                ops.extend(text_ops("Alle maten in mm. Hart X, Y vanaf linksboven in het kozijn. De Z-banden geven per pen en gat de beide wangen vanaf het binnenvlak van het kozijn.",
                    8.0, margin, y, font(), DEEP_FORGE));
                y -= 3.5;
                let h = ["Penstuk", "Kop", "Gatstuk", "Aantal", "Penlengte", "Gatdiepte", "Bodemvrij", "Overmaat", "Penbreedte", "Hart X, Y", "Z-banden"];
                let w = [28.0, 13.0, 28.0, 13.0, 19.0, 19.0, 20.0, 19.0, 20.0, 32.0, 39.0];
                let rows: Vec<_> = prod.divider_joints.iter().filter_map(|j| {
                    let t = j.tenon.as_ref()?;
                    Some(vec![j.piece_id.clone(), j.end.label_nl().into(), j.receiver_piece_id.clone().unwrap_or_default(),
                        t.z_from_inside_mm.len().to_string(), format!("{:.1}", t.tenon_length_mm),
                        format!("{:.1}", t.mortise_depth_mm), format!("{:.1}", t.bottom_clearance_mm),
                        format!("{:.1}", t.blank_extension_mm), format!("{:.1}", t.cross_range_mm[1] - t.cross_range_mm[0]),
                        format!("{:.1}, {:.1}", t.shoulder_center[0], t.shoulder_center[1]), j.z_bands()])
                }).collect();
                if !rows.is_empty() {
                    y = pdf_table(&mut doc, &mut ops, &prod.kozijn_mark, margin, y, &h, &w, &rows) - 7.0;
                }
                for j in prod.divider_joints.iter().filter(|j| j.issue.is_some()) {
                    y = ensure_table_space(&mut doc, &mut ops, &prod.kozijn_mark, y, 9.0);
                    let note = format!("{}   {}   {}", j.piece_id, j.end.label_nl(), j.issue_text());
                    ops.extend(text_ops(&note, 8.0, margin, y, font_bold(), DEEP_FORGE));
                    y -= 5.0;
                }
            }
            for cut in &prod.cut_list {
                for rect in &cut.masonry_notches {
                    if y < 28.0 {
                        doc.pages.push(PdfPage::new(Mm(A4_W), Mm(A4_H), std::mem::take(&mut ops)));
                        y = A4_H - margin;
                    }
                    let note = format!("{}   Uitsparing vanaf linksboven kozijn (mm)   {}",
                        cut.piece_id, crate::production::CutListItem::notch_text(rect));
                    ops.extend(text_ops(&note, 8.0, margin, y, font(), DEEP_FORGE));
                    y -= 6.0;
                }
            }
        }

        if !prod.glass_list.is_empty() {
            let first_rows = prod.glass_list.len().min(2) as f32;
            y = ensure_table_space(&mut doc, &mut ops, &prod.kozijn_mark, y, 11.0 + 5.0 * first_rows);
            ops.extend(text_ops("Glaslijst", 12.0, margin, y, font_bold(), AMBER));
            y -= 6.0;
            let mut h = vec!["Pos.","Type","W","H","D","Ug","m2","Qty"];
            let mut w = vec![18.0,30.0,18.0,18.0,18.0,14.0,16.0,12.0_f32];
            if prod.glass_list.iter().any(|g| g.cut_contour.is_some()) {
                h.push("Snijvorm (mm)");
                w.push(36.0);
            }
            let rows: Vec<Vec<String>> = prod.glass_list.iter().map(|i| vec![
                i.piece_id.clone(),
                if i.production_ready {
                    i.glass_type.clone()
                } else {
                    format!("{} [AFGEKEURD]", i.glass_type)
                },
                i.dimension_text(i.width_mm), i.dimension_text(i.height_mm),
                format!("{:.0}", i.thickness_mm), format!("{:.1}", i.ug_value),
                format!("{:.2}", i.area_m2), format!("{}", i.quantity),
                i.shape_label_nl().replace('Ø', "diam. "),
            ]).collect();
            y = pdf_table(&mut doc, &mut ops, &prod.kozijn_mark, margin, y, &h, &w, &rows);
            y -= 4.0;
        }

        let seals: Vec<_> = prod.gasket_list.iter().filter_map(|item| {
            let r = item.reference.as_ref()?;
            let quantity = if item.quantity == 0 { "opgave".into() } else { item.quantity.to_string() };
            Some(vec![r.piece_id.clone(), r.profile_name.clone(), item.article_label_nl(),
                r.line.label_nl().into(), format!("{:.1}", item.length_mm), quantity])
        }).collect();
        if !seals.is_empty() {
            y = ensure_table_space(&mut doc, &mut ops, &prod.kozijn_mark, y, 25.0);
            ops.extend(text_ops("Rubberlijst", 12.0, margin, y, font_bold(), AMBER));
            y -= 5.0;
            ops.extend(text_ops("Netto modelomtrek in mm. Bepaal groefpositie en snijtoeslag volgens het profielsysteem.",
                8.0, margin, y, font(), DEEP_FORGE));
            y -= 4.0;
            y = pdf_table(&mut doc, &mut ops, &prod.kozijn_mark, margin, y,
                &["Positie", "Profiel", "Dichting", "Meetlijn", "Lengte (mm)", "Aantal"],
                &[29.0, 57.0, 52.0, 47.0, 24.0, 16.0], &wrap_details(&seals)) - 5.0;
        }
        let hardware: Vec<_> = prod.hardware_list.iter().filter(|item| item.quantity > 0).filter_map(|item| {
            let piece = item.piece_id.as_ref()?;
            Some(vec![piece.clone(), item.component.clone(), item.description.clone(), item.quantity.to_string()])
        }).collect();
        if !hardware.is_empty() {
            y = ensure_table_space(&mut doc, &mut ops, &prod.kozijn_mark, y, 22.0);
            ops.extend(text_ops("Beslag per vleugel", 12.0, margin, y, font_bold(), AMBER));
            y -= 6.0;
            y = pdf_table(&mut doc, &mut ops, &prod.kozijn_mark, margin, y,
                &["Positie", "Component", "Montage / omschrijving", "Aantal"],
                &[32.0, 44.0, 72.0, 16.0], &wrap_details(&hardware)) - 5.0;
        }
        for item in prod.hardware_list.iter().filter(|i| i.piece_id.is_some() && i.quantity == 0) {
            y = ensure_table_space(&mut doc, &mut ops, &prod.kozijn_mark, y, 11.0);
            let line = format!("{}   {}   {}", item.piece_id.as_deref().unwrap_or(""), item.component, item.description);
            ops.extend(text_ops(&line, 8.0, margin, y, font_bold(), DEEP_FORGE));
            y -= 6.0;
        }
        if !prod.bom.is_empty() {
            y = ensure_table_space(&mut doc, &mut ops, &prod.kozijn_mark, y, 16.0);
            ops.extend(text_ops("Stuklijst (BOM)", 12.0, margin, y, font_bold(), AMBER));
            y -= 6.0;
            let h = ["Soort","Omschrijving","Eenheid","Aantal"];
            // wide enough for "Aansluiting: Waterkering" and a full description
            let w = [44.0,88.0,16.0,18.0_f32];
            let rows: Vec<Vec<String>> = prod.bom.iter().map(|i| vec![
                i.category.clone(), i.description.clone(), i.unit.clone(), format!("{:.2}", i.quantity),
            ]).collect();
            let rows = if seals.is_empty() { rows } else { wrap_details(&rows) };
            pdf_table(&mut doc, &mut ops, &prod.kozijn_mark, margin, y, &h, &w, &rows);
        }

        doc.pages.push(PdfPage::new(Mm(A4_W), Mm(A4_H), ops));
        // Circular segments of opposite handedness can share W, H and radius.
        // Give the workshop the ordered cut edges on a separate sheet.
        let edges: Vec<_> = prod.glass_list.iter()
            .filter(|i| i.cut_contour.as_ref().is_some_and(|c| c.segments.iter()
                .any(|s| matches!(s, crate::curved_contour::Segment::Line { .. }))))
            .flat_map(|i| i.cut_steps().into_iter().map(move |step| (&i.piece_id, step)))
            .collect();
        for page in edges.chunks(28) {
            let mut ops = text_ops(&format!("Snijcontouren glas - {}", prod.kozijn_mark),
                14.0, margin, A4_H - 20.0, font_bold(), DEEP_FORGE);
            ops.extend(text_ops("mm vanaf linksboven, x naar rechts en y omlaag. M = middelpunt, R = straal.",
                9.0, margin, A4_H - 28.0, font(), DEEP_FORGE));
            for (row, (piece, step)) in page.iter().enumerate() {
                let y = A4_H - 40.0 - row as f32 * 5.5;
                ops.extend(text_ops(piece, 8.0, margin, y, font_bold(), DEEP_FORGE));
                ops.extend(text_ops(&step.replace('°', " graden"), 8.0, margin + 30.0, y, font(), DEEP_FORGE));
            }
            doc.pages.push(PdfPage::new(Mm(A4_W), Mm(A4_H), ops));
        }
    }

    if doc.pages.is_empty() {
        doc.pages.push(PdfPage::new(Mm(A4_W), Mm(A4_H), vec![]));
    }

    save_doc(&doc, output_path)
}

fn ensure_table_space(doc: &mut PdfDocument, ops: &mut Vec<Op>, mark: &str, y: f32, needed: f32) -> f32 {
    if y - needed >= 12.0 { return y; }
    doc.pages.push(PdfPage::new(Mm(A4_W), Mm(A4_H), std::mem::take(ops)));
    ops.extend(text_ops(&format!("Productiestaten - {mark} (vervolg)"), 14.0, 12.0, A4_H - 12.0, font_bold(), DEEP_FORGE));
    A4_H - 22.0
}

// The workshop table renderer permits 30 characters per cell. Keep the full
// system/stock designation by flowing long values onto continuation lines.
fn wrap_details(rows: &[Vec<String>]) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    for row in rows {
        let columns: Vec<Vec<String>> = row.iter().map(|value| {
            let mut lines = Vec::new();
            let mut rest = value.as_str();
            while let Some((end, _)) = rest.char_indices().nth(30) {
                let split = rest[..end].rfind(' ').filter(|i| *i > 0).unwrap_or(end);
                lines.push(rest[..split].to_owned());
                rest = rest[split..].trim_start();
            }
            lines.push(rest.to_owned());
            lines
        }).collect();
        for i in 0..columns.iter().map(Vec::len).max().unwrap_or(0) {
            out.push(columns.iter().map(|column| column.get(i).cloned().unwrap_or_default()).collect());
        }
    }
    out
}

fn pdf_table(doc: &mut PdfDocument, ops: &mut Vec<Op>, mark: &str, x0: f32, y0: f32, headers: &[&str], widths: &[f32], rows: &[Vec<String>]) -> f32 {
    let rh: f32 = 5.0;
    let tw: f32 = widths.iter().sum();

    let header = |ops: &mut Vec<Op>, y: f32| {
        ops.extend(fill_rect_ops(x0, y - rh, tw, rh, DEEP_FORGE));
        let mut x = x0;
        for (i, h) in headers.iter().enumerate() {
            ops.extend(text_ops(h, 7.0, x + 1.0, y - rh + 1.5, font_bold(), WHITE_C));
            x += widths[i];
        }
        y - rh
    };

    let top = ensure_table_space(doc, ops, mark, y0, 2.0 * rh);
    let mut y = header(ops, top);
    for (ri, row) in rows.iter().enumerate() {
        let next = ensure_table_space(doc, ops, mark, y, rh);
        if next != y { y = header(ops, next); }
        if ri % 2 == 0 {
            ops.extend(fill_rect_ops(x0, y - rh, tw, rh, ALT_ROW));
        }
        ops.extend(line_ops(x0, y - rh, x0 + tw, y - rh, GRID_CLR, 0.3));
        let mut x = x0;
        for (i, v) in row.iter().enumerate() {
            if i < widths.len() {
                ops.extend(text_ops(&fitted_cell(v, widths[i]), 7.0, x + 1.0, y - rh + 1.5, font(), DEEP_FORGE));
                x += widths[i];
            }
        }
        y -= rh;
    }
    y
}

/// The text of a table cell as it fits a column `width` mm wide at the size
/// the tables are set in: cut short with an ellipsis where it would run into
/// the next column.
pub(super) fn fitted_cell(text: &str, width: f32) -> String {
    let room = width - 2.0;
    if super::pdf_font::width_mm(text, 7.0, false) <= room {
        return text.to_string();
    }
    let mut kept: Vec<char> = text.chars().collect();
    while !kept.is_empty() {
        kept.pop();
        let short: String = kept.iter().collect::<String>() + "…";
        if super::pdf_font::width_mm(&short, 7.0, false) <= room {
            return short;
        }
    }
    String::new()
}

/// The kinds of cells of a kozijn, each once, in the order they occur: `VG, DR`.
fn cell_types(kozijn: &Kozijn) -> String {
    let mut seen: Vec<&str> = Vec::new();
    for (_, cell) in kozijn.vakken() {
        let label = panel_label(cell.panel_type);
        if !seen.contains(&label) {
            seen.push(label);
        }
    }
    seen.join(", ")
}

/// What fills the cells of a kozijn, each once: the glass types, and the panel
/// of a panel cell, a grille or a door whose leaf holds a panel (#14).
pub(super) fn cell_infills(kozijn: &Kozijn) -> String {
    let mut seen: Vec<String> = Vec::new();
    for (_, cell) in kozijn.vakken() {
        let filled = matches!(cell.panel_type, PanelType::Panel | PanelType::Ventilation);
        let label = match (cell.door_panel(), filled) {
            (Some(filling), _) => filling.filling_type.label_nl().to_string(),
            (None, true) => cell
                .panel_filling
                .as_ref()
                .map_or("Paneel", |f| f.filling_type.label_nl())
                .to_string(),
            (None, false) => cell.glazing.glass_type.clone(),
        };
        if !label.is_empty() && !seen.contains(&label) {
            seen.push(label);
        }
    }
    seen.join(", ")
}

fn panel_label(pt: PanelType) -> &'static str {
    match pt {
        PanelType::FixedGlass => "VG", PanelType::TurnTilt => "DK",
        PanelType::Turn => "D", PanelType::Tilt => "K",
        PanelType::Sliding => "S", PanelType::Door => "DR",
        PanelType::Panel => "P", PanelType::Ventilation => "V",
        PanelType::TopHung => "KL", PanelType::BottomHung => "TM",
        PanelType::LiftSlide => "HS", PanelType::Pivot => "TA",
        PanelType::SashWindow => "VS",
    }
}

pub(super) fn mat_label(m: &Material) -> String {
    match m {
        Material::Wood(w) => format!("Hout ({})", match w {
            WoodType::Meranti => "meranti", WoodType::Accoya => "accoya",
            WoodType::Vuren => "vuren", WoodType::Eiken => "eiken",
        }),
        Material::Aluminum => "Aluminium".into(),
        Material::Pvc => "Kunststof".into(),
        Material::WoodAluminum => "Hout-Aluminium".into(),
    }
}

#[cfg(test)]
mod kozijnstaat_columns {
    use super::*;

    /// The Types and Glass columns of the kozijnstaat (#14): a front door with a
    /// fanlight says both of its cells, and a closed door its panel instead of glass.
    #[test]
    fn a_front_door_says_its_cells_and_what_fills_them() {
        let mut k = Kozijn::new("Voordeur", "D01", 1000.0, 2400.0);
        k.add_row(400.0);
        let door = k.cells.len() - 1;
        k.cells[door].panel_type = PanelType::Door;
        assert_eq!(cell_types(&k), "VG, DR");
        assert_eq!(cell_infills(&k), "HR++");
        k.cells[door].panel_filling = Some(crate::panel_filling::PanelFilling {
            filling_type: crate::panel_filling::FillingType::DoorPanel,
            ..Default::default()
        });
        assert_eq!(cell_infills(&k), "HR++, Deurpaneel");
    }
}

#[cfg(test)]
mod connection_pages {
    use super::*;
    use crate::edge::EdgeConfig;

    #[test]
    fn the_workshop_drawing_has_a_page_of_sections_where_there_is_a_connection() {
        let project = Project::new("P", "1");
        let mut kozijn = Kozijn::new("Raam", "K11", 1000.0, 1400.0);
        use crate::connection_section::Lang;
        assert!(connection_pages(&kozijn, &project, Lang::Nl).is_empty(), "nothing to show");
        for side in 0..4 {
            kozijn.frame.set_edge_config(side, &serde_json::to_string(&EdgeConfig::default()).unwrap()).unwrap();
        }
        kozijn.frame.set_aansluiting(r#"{"wall":{"outerLeafMm":100,"neggeMm":70,"cavityMm":140,"insulationMm":120,"innerLeafMm":150}}"#).unwrap();
        let ops = connection_pages(&kozijn, &project, Lang::Nl).remove(0);
        let mut divided = kozijn.clone();
        divided.add_row(700.0);
        assert_eq!(connection_pages(&divided, &project, Lang::Nl).len(), 2, "the tussendorpel on the next page");
        let polygons = ops.iter().filter(|op| matches!(op, Op::DrawPolygon { .. })).count();
        // the header band, and per side the wall (3), the member and the carrier, the seal
        assert!(polygons >= 1 + 4 * 6, "{polygons}");
        // each material in its hatch: the lines of the wood, the wall and the insulation
        let hatch_lines = ops.iter().filter(|op| matches!(op, Op::DrawLine { line } if line.points.len() == 2 && !line.is_closed)).count();
        assert!(hatch_lines > 200, "{hatch_lines}");
        if let Ok(keep) = std::env::var("OFS_KEEP_PDF") {
            generate_workshop_pdf(&kozijn, &project, &keep).unwrap();
        }
        // a line each for the water layer and the foils, dashed once for the dampopen one
        assert_eq!(ops.iter().filter(|op| matches!(op, Op::DrawLine { .. })).count() >= 4 * 3, true);
        let dashed = ops.iter().filter(|op| matches!(op, Op::SetLineDashPattern { dash } if dash.dash_1.is_some())).count();
        assert_eq!(dashed, 4, "one dashed foil a side");
        let texts: Vec<String> = ops.iter().filter_map(|op| match op {
            Op::ShowText { items } => Some(items.iter().filter_map(|i| if let TextItem::Text(t) = i { Some(t.clone()) } else { None }).collect::<String>()),
            _ => None,
        }).collect();
        assert!(texts.iter().any(|t| t.starts_with("Links (horizontale doorsnede)")), "{texts:?}");
        assert!(texts.iter().any(|t| t.starts_with("Onder (verticale doorsnede)")));
        // the page is in an embedded font: the sign is the sign, not an x and not two wrong letters
        assert!(texts.iter().any(|t| t.contains("Spouwlat 38 × 100 vuren  (Af fabriek)")), "{texts:?}");
        assert!(texts.iter().all(|t| !t.contains('?')), "the font has every character: {texts:?}");
        assert!(texts.iter().any(|t| t == "1:2" || t == "1:5"));

        // the same page in the other languages: the texts change, and the page stays
        let page_texts = |lang| -> Vec<String> {
            connection_pages(&kozijn, &project, lang)[0].iter().filter_map(|op| match op {
                Op::ShowText { items } => Some(items.iter().filter_map(|i| if let TextItem::Text(t) = i { Some(t.clone()) } else { None }).collect::<String>()),
                _ => None,
            }).collect()
        };
        let english = page_texts(Lang::En);
        assert!(english.iter().any(|t| t == "Connection to the wall"), "{english:?}");
        assert!(english.iter().any(|t| t.starts_with("Left (horizontal section)")));
        assert!(english.iter().any(|t| t.starts_with("Bottom (vertical section)")));
        assert!(english.iter().any(|t| t.contains("Cavity batten 38 × 100 vuren  (Factory-fitted)")));
        assert!(english.iter().any(|t| t == "outside at the top") && english.iter().any(|t| t == "outside on the left"));
        assert!(english.iter().all(|t| !t.contains("doorsnede") && !t.contains("Aansluiting op")));
        let german = page_texts(Lang::De);
        assert!(german.iter().any(|t| t.contains("Hohlraumlatte 38 × 100 vuren  (Ab Werk montiert)")), "{german:?}");
        assert!(german.iter().any(|t| t.contains("Dämmung")) && german.iter().all(|t| !t.contains("Daemmung") && !t.contains('?')), "{german:?}");
        // Turkish keeps its own letters
        let turkish = page_texts(Lang::Tr);
        assert!(turkish.iter().any(|t| t.contains("Boşluk çıtası 38 × 100 vuren")), "{turkish:?}");
        assert!(turkish.iter().all(|t| !t.contains('?')), "{turkish:?}");
        let dutch = page_texts(Lang::Nl);
        assert!(dutch.iter().any(|t| t == "Aansluiting op de wand"));
        assert_eq!(dutch.len(), english.len());

        let dir = std::env::temp_dir().join(format!("ofs_connection_pdf_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let with = dir.join("with.pdf");
        generate_workshop_pdf(&kozijn, &project, with.to_str().unwrap()).unwrap();
        let plain = Kozijn::new("Gewoon", "K12", 1000.0, 1400.0);
        let without = dir.join("without.pdf");
        generate_workshop_pdf(&plain, &project, without.to_str().unwrap()).unwrap();
        assert!(std::fs::metadata(&with).unwrap().len() > std::fs::metadata(&without).unwrap().len());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod trim_exports {
    use super::*;

    fn ornate() -> Kozijn {
        let mut k = Kozijn::new("Sierkozijn", "K07", 1000.0, 1400.0);
        k.set_trim_parts(
            r#"[{"kind":"cap","material":"meranti","widthMm":1120,"heightMm":180,"thicknessMm":28,"x":-60,"y":-180},
                {"kind":"console","material":"meranti","widthMm":80,"heightMm":160,"thicknessMm":70,"x":0,"y":1400,"quantity":2}]"#,
        )
        .unwrap();
        k
    }

    /// The workshop drawing of a frame with ornamental parts (#17) is made,
    /// and is larger than the one without: the parts are drawn on it.
    #[test]
    fn the_workshop_drawing_draws_the_ornamental_parts() {
        let project = Project::new("Test", "001");
        let dir = std::env::temp_dir();
        let size = |k: &Kozijn| {
            let path = dir.join(format!("ofs_workshop_{}.pdf", k.id));
            generate_workshop_pdf(k, &project, path.to_str().unwrap()).unwrap();
            let bytes = std::fs::read(&path).unwrap();
            let _ = std::fs::remove_file(&path);
            assert!(bytes.starts_with(b"%PDF"));
            bytes.len()
        };
        let plain = Kozijn::new("Sierkozijn", "K07", 1000.0, 1400.0);
        assert!(size(&ornate()) > size(&plain));
    }

    /// The production lists as CSV carry a list of the ornamental parts, and
    /// only when there are any.
    #[test]
    fn the_csv_export_has_a_list_of_ornamental_parts() {
        let dir = std::env::temp_dir().join(format!("ofs_trim_csv_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let lists = |k: &Kozijn| vec![crate::production::compute_production_data(k)];
        crate::export::csv_production::generate_production_csv(&lists(&ornate()), dir.to_str().unwrap()).unwrap();
        let text = std::fs::read_to_string(dir.join("sierdelen.csv")).unwrap();
        let rows: Vec<&str> = text.lines().collect();
        assert_eq!(rows.len(), 3, "{text}");
        assert!(rows[0].contains("Soort") && rows[0].contains("Dikte_mm"));
        assert!(rows[1].contains("K07-S1") && rows[1].contains("Kap") && rows[1].contains("1120"));
        assert!(rows[2].contains("K07-S2") && rows[2].contains("Console") && rows[2].contains("1.79"));
        let _ = std::fs::remove_dir_all(&dir);

        let dir = std::env::temp_dir().join(format!("ofs_trim_csv_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let plain = Kozijn::new("Gewoon", "K08", 1000.0, 1400.0);
        crate::export::csv_production::generate_production_csv(&lists(&plain), dir.to_str().unwrap()).unwrap();
        assert!(!dir.join("sierdelen.csv").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod roeden_exports {
    use super::*;

    fn barred() -> Kozijn {
        let mut k = Kozijn::new("Roedenraam", "K03", 1000.0, 1400.0);
        k.set_cell_roeden(0, r#"{"pattern":"grid","vertical":1,"horizontal":2,"kind":"dividing","widthMm":28}"#).unwrap();
        k
    }

    /// The geometry carries the bars of a cell (#17), and none for a cell without.
    #[test]
    fn the_geometry_carries_the_bars_of_a_cell() {
        let geometry = crate::geometry::compute_2d_geometry(&barred());
        assert_eq!(geometry.cell_rects[0].roeden.len(), 3);
        let json = serde_json::to_value(&geometry).unwrap();
        assert_eq!(json["cellRects"][0]["roeden"].as_array().unwrap().len(), 3);
        assert!(json["cellRects"][0]["roeden"][0]["lengthMm"].as_f64().unwrap() > 1000.0);
        let plain = crate::geometry::compute_2d_geometry(&Kozijn::new("Gewoon", "K04", 1000.0, 1400.0));
        assert!(serde_json::to_value(&plain).unwrap()["cellRects"][0].get("roeden").is_none());
    }

    #[test]
    fn the_workshop_drawing_and_the_csv_carry_the_bars() {
        let project = Project::new("Test", "001");
        let dir = std::env::temp_dir().join(format!("ofs_roeden_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let size = |k: &Kozijn| {
            let path = dir.join(format!("{}.pdf", k.id));
            generate_workshop_pdf(k, &project, path.to_str().unwrap()).unwrap();
            std::fs::read(&path).unwrap().len()
        };
        assert!(size(&barred()) > size(&Kozijn::new("Roedenraam", "K03", 1000.0, 1400.0)));

        let lists = vec![crate::production::compute_production_data(&barred())];
        crate::export::csv_production::generate_production_csv(&lists, dir.to_str().unwrap()).unwrap();
        let text = std::fs::read_to_string(dir.join("roedenlijst.csv")).unwrap();
        let rows: Vec<&str> = text.lines().collect();
        assert_eq!(rows.len(), 4, "{text}");
        assert!(rows[1].contains("K03-V1-R1") && rows[1].contains("Glasdelend") && rows[1].contains("28") && rows[1].contains("nee"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_ifc_export_says_the_bars_of_a_cell() {
        let k = barred();
        let path = std::env::temp_dir().join(format!("ofs_roeden_{}.ifc", k.id));
        crate::export::ifc::generate_ifc(&k, path.to_str().unwrap()).unwrap();
        let content = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(content.contains("'Cel_1_Roeden','',IFCLABEL('raster')"), "{content}");
        assert!(content.contains("'Cel_1_RoedeUitvoering','',IFCLABEL('Glasdelend')"));
        assert!(content.contains("'Cel_1_RoedeBreedte_mm','',IFCREAL(28.000000)"));
        assert!(content.contains("'Cel_1_RoedeAantal','',IFCINTEGER(3)"));
        assert!(content.contains("'Cel_1_RoedeLengte_mm'"));
    }
}

#[cfg(test)]
mod carving_exports {
    use super::*;

    fn carved() -> Kozijn {
        let mut k = Kozijn::new("Sierkozijn", "K07", 1000.0, 1400.0);
        k.set_carvings(r#"[{"on":"frame_top","name":"Bladrank","technique":"cut_out","depthMm":12,"paths":[[[0,1],[0.5,0],[1,1]]],"aspect":2,"repeat":3}]"#).unwrap();
        k
    }

    #[test]
    fn the_workshop_drawing_the_csv_and_the_ifc_carry_the_carvings() {
        let project = Project::new("Test", "001");
        let dir = std::env::temp_dir().join(format!("ofs_snijwerk_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let size = |k: &Kozijn| {
            let path = dir.join(format!("{}.pdf", k.id));
            generate_workshop_pdf(k, &project, path.to_str().unwrap()).unwrap();
            std::fs::read(&path).unwrap().len()
        };
        assert!(size(&carved()) > size(&Kozijn::new("Sierkozijn", "K07", 1000.0, 1400.0)));

        let lists = vec![crate::production::compute_production_data(&carved())];
        crate::export::csv_production::generate_production_csv(&lists, dir.to_str().unwrap()).unwrap();
        let text = std::fs::read_to_string(dir.join("snijwerk.csv")).unwrap();
        let rows: Vec<&str> = text.lines().collect();
        assert_eq!(rows.len(), 2, "{text}");
        for word in ["K07-B1", "K07-DB", "Bovendorpel", "Bladrank", "Uitgezaagd", "12"] {
            assert!(rows[1].contains(word), "{word} in {}", rows[1]);
        }

        let path = dir.join("snijwerk.ifc");
        crate::export::ifc::generate_ifc(&carved(), path.to_str().unwrap()).unwrap();
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.contains("'OFS_KozijnSnijwerk'"));
        assert!(content.contains("'Snijwerk_1_OpStuk','',IFCLABEL('K07-DB')"));
        assert!(content.contains("'Snijwerk_1_Motief','',IFCLABEL('Bladrank')"));
        assert!(content.contains("'Snijwerk_1_Herhalingen','',IFCINTEGER(3)"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A table cell never runs into the next column: what does not fit is cut
    /// short, and the categories of the bill of materials fit as they are.
    #[test]
    fn a_table_cell_stays_within_its_column() {
        let width = |s: &str| crate::export::pdf_font::width_mm(s, 7.0, false);
        for category in ["Aansluiting: Waterkering", "Aansluiting: Afdichting", "Aansluiting: Los hout", "Profiel", "Roede"] {
            assert_eq!(fitted_cell(category, 44.0), category);
            assert!(width(category) <= 42.0, "{category}: {} mm", width(category));
        }
        let long = "Een omschrijving die veel te lang is voor de kolom waar zij in moet staan, met Dämmung en ç";
        let cut = fitted_cell(long, 30.0);
        assert!(cut.ends_with('…') && cut.len() < long.len());
        assert!(width(&cut) <= 28.0, "{} mm", width(&cut));
        // the ellipsis is a letter of the embedded font, not a question mark
        assert_eq!(crate::export::pdf_font::shown("…"), "…");
        assert_eq!(fitted_cell("", 30.0), "");
        assert_eq!(fitted_cell("x", 1.0), "");
    }
}
