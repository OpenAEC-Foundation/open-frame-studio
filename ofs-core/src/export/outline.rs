//! Shared elevation solids. Coordinates in mm, origin top left, depth from the face.
use crate::{
    geometry::{compute_2d_geometry, Rect2D},
    kozijn::{Kozijn, PanelType, ShapeType},
    roeden::polygon_of,
};
type Path = Vec<[f64; 2]>;
#[derive(serde::Serialize)]
pub struct Part {
    pub path: Path,
    pub holes: Vec<Path>,
    pub role: &'static str,
    pub depth: f64,
    pub offset: f64,
    /// The vak of a pane, panel or leaf.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cell: Option<usize>,
    /// The line of the cut list this piece is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cut: Option<usize>,
}
impl Part {
    pub fn area(&self) -> f64 {
        area(&self.path).abs()
    }

    /// Triangles of the solid, facing outward. X to the right and Y up from
    /// the bottom left corner of the frame, Z the depth from the face, in mm.
    pub fn mesh(&self, height: f64) -> Result<(Vec<[f64; 3]>, Vec<u32>), String> {
        let (mut points, mut holes): (Path, Vec<usize>) = (vec![], vec![]);
        for (i, path) in std::iter::once(&self.path).chain(&self.holes).enumerate() {
            if path.is_empty() {
                continue;
            }
            if i > 0 {
                holes.push(points.len())
            }
            let mut ring: Path = path.iter().map(|[x, y]| [*x, height - y]).collect();
            if (area(&ring) < 0.) != (i > 0) {
                ring.reverse()
            }
            points.extend(ring);
        }
        let faces = earcutr::earcut(&points.iter().flatten().copied().collect::<Vec<_>>(), &holes, 2)
            .map_err(|_| "Contour kon niet worden verdeeld")?;
        if faces.is_empty() {
            return Err("Lege profielcontour".into());
        }
        let n = points.len() as u32;
        let mut indices = vec![];
        for face in faces.chunks_exact(3) {
            let (a, b, c) = (face[0] as u32, face[1] as u32, face[2] as u32);
            indices.extend([c, b, a, a + n, b + n, c + n]);
        }
        let starts: Vec<usize> = std::iter::once(0).chain(holes).chain([points.len()]).collect();
        for w in starts.windows(2) {
            for j in w[0]..w[1] {
                let (a, b) = (j as u32, if j + 1 == w[1] { w[0] } else { j + 1 } as u32);
                indices.extend([a, b, b + n, a, b + n, a + n]);
            }
        }
        let solid = [self.offset, self.offset + self.depth]
            .iter()
            .flat_map(|z| points.iter().map(move |&[x, y]| [x, y, *z]))
            .collect();
        Ok((solid, indices))
    }
}
fn area(ring: &[[f64; 2]]) -> f64 {
    ring.iter().zip(ring.iter().cycle().skip(1)).map(|(a, b)| a[0] * b[1] - a[1] * b[0]).sum::<f64>() / 2.
}
fn rect(r: &Rect2D) -> Path {
    let (x, y, w, h) = (r.x, r.y, r.width, r.height);
    vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]]
}
fn clip(mut path: Path, r: &Rect2D) -> Path {
    for (axis, limit, sign) in [
        (0, r.x, 1.),
        (1, r.y, 1.),
        (0, r.x + r.width, -1.),
        (1, r.y + r.height, -1.),
    ] {
        let mut next = vec![];
        for (&a, &b) in path.iter().zip(path.iter().cycle().skip(1)) {
            let (u, v) = ((a[axis] - limit) * sign, (b[axis] - limit) * sign);
            if u >= 0. {
                next.push(a)
            }
            if u * v < 0. {
                let t = u / (u - v);
                next.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])])
            }
        }
        path = next;
    }
    path
}
pub fn special(k: &Kozijn) -> bool {
    k.frame.shape.shape_type != ShapeType::Rectangular || !k.ornaments.is_empty() || k.layout.is_some()
}
#[derive(serde::Deserialize, Clone)]
pub struct Stroke {
    pub width: f64,
    pub points: Path,
}
/// Local 100-unit paths sampled from ornamentDesign.js. Drawn paths are normalized to 0..1.
pub fn motifs(k: &Kozijn) -> Vec<Stroke> {
    k.ornaments.iter().flat_map(motif).collect()
}
fn motif(o: &crate::kozijn::FrameOrnament) -> Vec<Stroke> {
    use crate::kozijn::FrameOrnamentKind::Drawn;
    static LIB: std::sync::OnceLock<std::collections::HashMap<String, Vec<Stroke>>> =
        std::sync::OnceLock::new();
    let mut out = vec![];
    {
        let lines: Vec<Stroke> = if o.kind == Drawn {
            o.strokes
                .iter()
                .map(|points| Stroke {
                    width: 1.1,
                    points: points
                        .iter()
                        .map(|[x, y]| [100. * x - 50., 100. * y - 50.])
                        .collect(),
                })
                .collect()
        } else {
            let lib = LIB
                .get_or_init(|| serde_json::from_str(include_str!("ornament_lines.json")).unwrap());
            lib.get(&format!("{:?}", o.kind).to_lowercase())
                .cloned()
                .unwrap_or_default()
        };
        let (s, c) = o.rotation.to_radians().sin_cos();
        let scale = o.size / 100.;
        for line in lines {
            out.push(Stroke {
                width: line.width * scale,
                points: line
                    .points
                    .iter()
                    .map(|[x, y]| [o.x + scale * (c * x - s * y), o.y + scale * (s * x + c * y)])
                    .collect(),
            })
        }
    }
    out
}
/// The area an ornament covers: its lines at their width, grown together.
pub fn ornament_shapes(o: &crate::kozijn::FrameOrnament) -> Vec<crate::carved_parts::Shape> {
    let strokes = motif(o);
    let mut widths: Vec<f64> = strokes.iter().map(|s| s.width).collect();
    widths.sort_by(f64::total_cmp);
    widths.dedup();
    let all = widths
        .iter()
        .flat_map(|w| {
            let same: Vec<Path> = strokes.iter().filter(|s| s.width == *w).map(|s| s.points.clone()).collect();
            crate::carved_parts::swept(&same, *w)
        })
        .collect();
    crate::carved_parts::joined(all)
}

/// The ornamental parts as solids on the face of the frame, layer by layer.
pub fn trim_solids(k: &Kozijn) -> Vec<Part> {
    trim_layers(compute_2d_geometry(k).carved_parts.iter())
}
fn trim_layers<'a>(parts: impl Iterator<Item = &'a crate::carved_parts::CarvedPart>) -> Vec<Part> {
    let mut out = vec![];
    for part in parts {
        for layer in &part.layers {
            for shape in &layer.shapes {
                out.push(Part { cell: None, cut: None, role: "TrimPart", path: shape[0].clone(), holes: shape[1..].to_vec(), depth: layer.to_mm - layer.from_mm, offset: -layer.to_mm });
            }
        }
    }
    out
}

/// The layers of one ornamental part, in one of its places.
pub fn trim_solids_of(g: &crate::geometry::KozijnGeometry2D, number: usize, copy: usize) -> Vec<Part> {
    trim_layers(g.carved_parts.iter().filter(|m| m.number == number && m.copy == copy))
}

/// The solids with the frame in one ring, for a model of the whole.
pub fn parts(k: &Kozijn) -> Result<Vec<Part>, String> {
    build(k, false)
}

/// The solids with the frame timber and the dividers as the pieces of the cut
/// list, where those have a contour.
pub fn pieces(k: &Kozijn) -> Result<Vec<Part>, String> {
    build(k, true)
}

fn build(k: &Kozijn, by_piece: bool) -> Result<Vec<Part>, String> {
    let g = compute_2d_geometry(k);
    let by_piece = by_piece && !g.curved_timber.is_empty();
    let vakken: std::collections::HashMap<usize, crate::kozijn::Cell> = k.vakken().into_iter().collect();
    let f = &k.frame;
    let (w, h, d, t) = (f.outer_width, f.outer_height, f.frame_depth, f.frame_width);
    let mut result = vec![];
    let (current_cell, current_cut) = (std::cell::Cell::new(None), std::cell::Cell::new(None));
    let mut add = |role, path: Path, hole: Path, depth: f64, offset: f64| {
        if path.len() >= 3 && depth > 0. {
            result.push(Part {
                cell: current_cell.get(),
                cut: current_cut.get(),
                role,
                path,
                holes: if hole.is_empty() { vec![] } else { vec![hole] },
                depth,
                offset,
            })
        }
    };
    let day = if f.shape.shape_type != ShapeType::Rectangular {
        let (outer, inner) = if let Some(c) = &g.curved_frame {
            (polygon_of(&c.outer), polygon_of(&c.day))
        } else if matches!(f.shape.shape_type, ShapeType::Elliptical | ShapeType::Round) {
            let rx = f.shape.ellipse_rx.unwrap_or(w / 2.);
            let ry = f.shape.ellipse_ry.unwrap_or(h / 3.);
            if rx <= t || ry <= t {
                return Err("Ellips kleiner dan profiel".into());
            }
            let ellipse = |s: f64| -> Path {
                (0..256)
                    .map(|i| {
                        let (sn, cs) = (i as f64 * std::f64::consts::TAU / 256.).sin_cos();
                        [w / 2. + (rx - s) * cs, h / 2. + (ry - s) * sn]
                    })
                    .collect()
            };
            (ellipse(0.), ellipse(t))
        } else {
            (g.trapezoid_outer.clone(), g.trapezoid_inner.clone())
        };
        if outer.len() < 3 || inner.len() < 3 {
            return Err("Geen geldige buiten- en dagcontour voor export".into());
        }
        if by_piece {
            for (i, piece) in g.curved_timber.iter().enumerate() {
                current_cut.set(Some(i));
                add("FrameMember", polygon_of(&piece.outline), vec![], d, 0.);
            }
            current_cut.set(None);
        } else {
            add("FrameMember", outer, inner.clone(), d, 0.);
        }
        inner
    } else {
        if g.frame_polygons.is_empty() {
            for r in &g.frame_rects {
                add("FrameMember", rect(r), vec![], d, 0.)
            }
        } else {
            for p in &g.frame_polygons {
                add("FrameMember", p.clone(), vec![], d, 0.)
            }
        }
        vec![]
    };
    let trim = |r: &Rect2D| {
        if day.is_empty() {
            rect(r)
        } else {
            clip(day.clone(), r)
        }
    };
    // With a binnenboog (#17) the dividers are the pieces as they are cut:
    // the bent transom, and each mullion under it and as a stub above it.
    let divider_pieces = g.inner_arch.is_some() || (by_piece && !g.curved_divider_timber.is_empty());
    if divider_pieces {
        for (i, piece) in g.curved_divider_timber.iter().enumerate() {
            current_cut.set(by_piece.then_some(g.curved_timber.len() + i));
            add("Divider", polygon_of(&piece.outline), vec![], d, 0.)
        }
        current_cut.set(None);
    }
    for (i, r) in g.v_dividers.iter().chain(&g.h_dividers).enumerate().filter(|_| !divider_pieces) {
        // The grid rectangle starts at the spring line. Use the same head
        // contour as the viewer, including intentionally empty splitters.
        let path = g
            .curved_dividers
            .get(i)
            .map(polygon_of)
            .unwrap_or_else(|| trim(r));
        add("Divider", path, vec![], d, 0.)
    }
    for c in &g.cell_rects {
        let cell = vakken.get(&c.cell_index).ok_or("Onbekend vak")?;
        current_cell.set(Some(c.cell_index));
        let mut pane = c
            .opening_contour
            .as_ref()
            .map(polygon_of)
            .unwrap_or_else(|| {
                if !day.is_empty() && g.cell_rects.len() == 1 {
                    day.clone()
                } else {
                    trim(&c.rect)
                }
            });
        if pane.len() < 3 {
            continue;
        }
        if !matches!(
            cell.panel_type,
            PanelType::FixedGlass | PanelType::Panel | PanelType::Ventilation
        ) {
            let depth = cell
                .sash_depth
                .unwrap_or(if cell.panel_type == PanelType::Door {
                    40.
                } else {
                    54.
                })
                .min(d);
            let border = cell
                .sash_width
                .unwrap_or(67.)
                .min(c.rect.width.min(c.rect.height) * 0.4);
            let mut opening = c.rect.clone();
            opening.x += border;
            opening.y += border;
            opening.width -= 2. * border;
            opening.height -= 2. * border;
            let inner = if let Some(ct) = c.fit.as_ref().and_then(|fit| fit.contours.as_ref()) {
                polygon_of(&ct.day)
            } else if !day.is_empty() {
                return Err("Beweegbaar vak zonder passende vleugelcontour".into());
            } else {
                rect(&opening)
            };
            add(
                if cell.panel_type == PanelType::Door {
                    "DoorLeaf"
                } else {
                    "Sash"
                },
                pane,
                inner.clone(),
                depth,
                (d - depth) / 2.,
            );
            pane = inner;
        }
        let solid = matches!(cell.panel_type, PanelType::Panel | PanelType::Ventilation);
        let depth = if solid {
            d.min(40.)
        } else {
            cell.glazing.thickness_mm
        };
        add(
            if solid { "Panel" } else { "Glazing" },
            pane,
            vec![],
            depth,
            (d - depth) / 2.,
        );
        let half = k.roeden_of(c).map_or(10., |r| r.width_mm / 2.);
        for bar in &c.roeden {
            for seg in bar.points.windows(2) {
                let (a, b) = (seg[0], seg[1]);
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let len = dx.hypot(dy);
                if len < 0.01 {
                    continue;
                }
                let (x, y) = (-dy * half / len, dx * half / len);
                add(
                    "GlazingBar",
                    vec![
                        [a[0] + x, a[1] + y],
                        [b[0] + x, b[1] + y],
                        [b[0] - x, b[1] - y],
                        [a[0] - x, a[1] - y],
                    ],
                    vec![],
                    12.,
                    (d - depth) / 2. - 12.,
                );
            }
        }
    }
    current_cell.set(None);
    // each ornament as one sawn shape, its lines grown together
    for o in &k.ornaments {
        for mut shape in ornament_shapes(o) {
            let path = shape.remove(0);
            result.push(Part { cell: None, cut: None, role: "Ornament", path, holes: shape, depth: 2., offset: -2. });
        }
    }
    if result.len() < 2 {
        return Err("Onvolledige exportcontour".into());
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exported_mullion_reaches_arch_crown() {
        let mut k = Kozijn::new("boog", "B", 3060., 1624.);
        k.add_column(1530.);
        k.frame.shape.shape_type = ShapeType::Arched;
        k.frame.shape.arch_height = Some(535.);
        let solids = parts(&k).unwrap();
        let mullion = solids.iter().find(|p| p.role == "Divider").unwrap();
        let top = mullion.path.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
        assert!((top - k.frame.frame_width).abs() < 1., "{top}");
    }
    #[test]
    fn round_and_sloped_exports_have_real_holes() {
        for shape in [
            ShapeType::Round,
            ShapeType::Elliptical,
            ShapeType::Arched,
            ShapeType::Triangle,
            ShapeType::Trapezoid,
            ShapeType::ArchedTrapezoid,
        ] {
            let mut k = Kozijn::new("vorm", "V", 1200., 1200.);
            k.frame.shape.shape_type = shape;
            k.frame.shape.arch_height = Some(240.);
            k.frame.shape.left_angle = Some(80.);
            let p = parts(&k).unwrap();
            assert!(p[0].holes[0].len() >= 3);
            assert!(p.iter().any(|v| v.role == "Glazing" && v.path.len() >= 3));
            assert!(p
                .iter()
                .flat_map(|v| v.path.iter().flatten())
                .all(|n| n.is_finite()));
        }
    }
    #[test]
    fn resolve_wood_sash_only_if_unset() {
        let mut k = Kozijn::new("raam", "R", 1100., 1400.);
        k.cells[0].panel_type = PanelType::TurnTilt;
        k.resolve_missing_sashes();
        assert_eq!(
            k.cells[0].sash_profile.as_ref().unwrap().id,
            "raamhout-69x90"
        );
        k.cells[0].sash_width = Some(80.);
        k.resolve_missing_sashes();
        assert_eq!(k.cells[0].sash_width, Some(80.));
    }
    #[test]
    fn different_beads_split_the_list_per_edge() {
        let mut k = Kozijn::new("profiel", "P", 1200., 1500.);
        k.studio = serde_json::json!({"details":[{"bead":"straight"},{"bead":"straight"},{"bead":"slope"},{"bead":"nose"}]});
        let p = crate::production::compute_production_data(&k);
        let b = &p.glaslat_list;
        assert_eq!(b.len(), 4);
        assert_eq!(b[3].width_mm, 30.);
        assert!(b[3].material.contains("NL-30"));
        assert!(b.iter().all(|i| i.production_issue.is_some()));
        let g = compute_2d_geometry(&k);
        assert_eq!(
            b[0].total_length_mm,
            g.cell_rects[0].fit.as_ref().unwrap().rebate.height - 17. - 18. - 5. - 4.
        );
    }
}
