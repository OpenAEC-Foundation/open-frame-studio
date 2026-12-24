//! The ornamental parts and the carvings as they leave the machine: each part
//! sawn to its outline, with its relief cut in and its cut-outs cut through,
//! and the centre lines a cutter follows, per depth.
//!
//! A relief has a flat bottom, as an end mill leaves it. A part is therefore
//! exactly a stack of flat layers, one between each two depths.
use crate::carving::{CarvingLines, CarvingTarget, CarvingTechnique};
use crate::export::dxf_r12::Dxf;
use crate::geometry::{compute_2d_geometry, KozijnGeometry2D, Rect2D};
use crate::kozijn::{Kozijn, TrimPart};
use i_overlay::core::{fill_rule::FillRule, overlay_rule::OverlayRule};
use i_overlay::float::{clip::FloatClip, single::SingleFloatOverlay};
use i_overlay::mesh::float::stroke::offset::StrokeOffset;
use i_overlay::mesh::float::style::{LineCap, LineJoin, StrokeStyle};
use i_overlay::string::clip::ClipRule;
use serde::{Deserialize, Serialize};

type Point = [f64; 2];
type Path = Vec<Point>;
/// An area: its outer edge first, then its holes.
pub type Shape = Vec<Path>;

/// Beyond this many points a part is drawn without its carving: a whole
/// facade of fine leaf work would make every drawing and model too heavy.
const POINT_LIMIT: usize = 40_000;

/// One slice of a part, `from_mm` to `to_mm` above its back.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CarvedLayer {
    pub from_mm: f64,
    pub to_mm: f64,
    pub shapes: Vec<Shape>,
}

/// An ornamental part where it stands in the elevation (mm, y down).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CarvedPart {
    /// Its place among the ornamental parts of the kozijn, and which of a pair.
    pub part_index: usize,
    pub copy: usize,
    /// Its number on the production lists (`S1` is 1).
    pub number: usize,
    /// From the back to the face.
    pub layers: Vec<CarvedLayer>,
    /// Its carving is too fine for the model and is only on the drawings.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub uncut: bool,
}

/// What one carving cuts out of the timber of the frame, from its outside face.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CarvedCut {
    /// Its place among the carvings of the kozijn.
    pub index: usize,
    /// How deep, at most the depth of the frame: then it goes through.
    pub depth_mm: f64,
    pub shapes: Vec<Shape>,
}

pub fn area(path: &[Point]) -> f64 {
    path.iter().zip(path.iter().cycle().skip(1)).map(|(a, b)| a[0] * b[1] - a[1] * b[0]).sum::<f64>() / 2.0
}

fn is_closed(line: &[Point]) -> bool {
    line.len() > 3 && line.first().zip(line.last()).is_some_and(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]) < 0.05)
}

/// The points of a line without those a cutter cannot tell apart.
fn thinned(line: &[Point]) -> Path {
    let mut out: Path = Vec::with_capacity(line.len());
    for p in line {
        if out.last().is_none_or(|q| (p[0] - q[0]).hypot(p[1] - q[1]) > 0.05) {
            out.push(*p);
        }
    }
    out
}

fn tidy(shapes: Vec<Shape>) -> Vec<Shape> {
    shapes
        .into_iter()
        .filter(|s| s.first().is_some_and(|o| area(o).abs() > 0.05))
        .map(|s| s.into_iter().filter(|p| area(p).abs() > 0.05).collect())
        .collect()
}

/// The points of a ring a model needs: what lies within 0.1 mm of the line
/// between its neighbours is left out, as in the 3D view (carveTimber.js).
fn simplified(ring: &[Point]) -> Path {
    if ring.len() < 8 {
        return ring.to_vec();
    }
    let apart = |p: &Point| (p[0] - ring[0][0]).hypot(p[1] - ring[0][1]);
    let far = (0..ring.len()).max_by(|a, b| apart(&ring[*a]).total_cmp(&apart(&ring[*b]))).unwrap_or(0);
    let mut keep = vec![false; ring.len()];
    (keep[0], keep[far]) = (true, true);
    let at = |i: usize| ring[i % ring.len()];
    let mut work = vec![(0, far), (far, ring.len())];
    while let Some((a, b)) = work.pop() {
        let (p, q) = (at(a), at(b));
        let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
        let l = dx.hypot(dy);
        let off = |i: usize| {
            let (x, y) = (ring[i][0] - p[0], ring[i][1] - p[1]);
            if l > 1e-9 { (x * dy - y * dx).abs() / l } else { x.hypot(y) }
        };
        if let Some(i) = (a + 1..b).max_by(|i, j| off(*i).total_cmp(&off(*j))).filter(|i| off(*i) > 0.1) {
            keep[i] = true;
            work.extend([(a, i), (i, b)]);
        }
    }
    if keep.iter().filter(|k| **k).count() < 3 {
        return ring.to_vec();
    }
    ring.iter().zip(keep).filter(|(_, k)| *k).map(|(p, _)| *p).collect()
}

/// `body`, `deep` mm deep, with the cuts taken out: its layers from the
/// outside face inwards, as from, to and areas.
pub(crate) fn cut_layers(body: &Shape, deep: f64, cuts: &[CarvedCut]) -> Vec<(f64, f64, Vec<Shape>)> {
    let cuts: Vec<(f64, Vec<Shape>)> = cuts
        .iter()
        .map(|c| (c.depth_mm.min(deep), c.shapes.iter().map(|s| s.iter().map(|p| simplified(p)).collect()).collect()))
        // only what reaches this piece
        .filter(|(_, shapes): &(f64, Vec<Shape>)| {
            let common = tidy(vec![body.clone()].overlay(shapes, OverlayRule::Intersect, FillRule::NonZero));
            !common.is_empty()
        })
        .collect();
    let mut depths: Vec<f64> = cuts.iter().map(|c| c.0).filter(|d| *d > 0.0).chain([deep]).collect();
    depths.sort_by(f64::total_cmp);
    depths.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    let (mut layers, mut from) = (Vec::new(), 0.0);
    for to in depths {
        let gone: Vec<Shape> = cuts.iter().filter(|c| c.0 >= to - 0.01).flat_map(|c| c.1.iter().cloned()).collect();
        let left = if gone.is_empty() { vec![body.clone()] } else { tidy(vec![body.clone()].overlay(&gone, OverlayRule::Difference, FillRule::NonZero)) };
        if !left.is_empty() {
            layers.push((from, to, left));
        }
        from = to;
    }
    layers
}

/// What a round cutter `width` wide leaves when it follows `lines`, as areas
/// that do not overlap.
pub fn swept(lines: &[Path], width: f64) -> Vec<Shape> {
    let style = || StrokeStyle::new(width).line_join(LineJoin::Round(0.35)).start_cap(LineCap::Round(0.35)).end_cap(LineCap::Round(0.35));
    let mut all: Vec<Shape> = Vec::new();
    for closed in [true, false] {
        let some: Vec<Path> = lines
            .iter()
            .filter(|l| is_closed(l) == closed)
            .map(|l| {
                let mut l = thinned(l);
                if closed {
                    l.pop();
                }
                l
            })
            .filter(|l| l.len() >= 2)
            .collect();
        if !some.is_empty() {
            all.extend(some.stroke(style(), closed));
        }
    }
    tidy(all.overlay(&Vec::<Shape>::new(), OverlayRule::Subject, FillRule::NonZero))
}

/// Areas as one drawing: what overlaps is grown together.
pub fn joined(shapes: Vec<Shape>) -> Vec<Shape> {
    tidy(shapes.overlay(&Vec::<Shape>::new(), OverlayRule::Subject, FillRule::NonZero))
}

/// What two areas have in common, and what is left of the one without the other.
/// The outer edges of the result run as those of a drawing, holes against them.
pub(crate) fn common(shapes: &[Shape], with: &Path) -> Vec<Shape> {
    tidy(shapes.to_vec().overlay(&vec![vec![with.clone()]], OverlayRule::Intersect, FillRule::EvenOdd))
}
pub(crate) fn minus(shapes: &[Shape], gone: &Path) -> Vec<Shape> {
    tidy(shapes.to_vec().overlay(&vec![vec![gone.clone()]], OverlayRule::Difference, FillRule::EvenOdd))
}

/// The area a carving takes away. Where a closed line is cut right through,
/// the piece inside it falls out.
fn taken(lines: &[Path], tool: f64, through: bool) -> Vec<Shape> {
    let mut all = swept(lines, tool);
    if through {
        // one by one: two outlines drawn in opposite directions must not cancel
        for l in lines.iter().filter(|l| is_closed(l)) {
            let mut l = thinned(l);
            l.pop();
            if area(&l) < 0.0 {
                l.reverse();
            }
            all.push(vec![l]);
        }
        all = tidy(all.overlay(&Vec::<Shape>::new(), OverlayRule::Subject, FillRule::NonZero));
    }
    all
}

impl TrimPart {
    /// Its outline in the elevation with its left side at `x`; the second of
    /// a pair is `mirrored`.
    pub fn contour(&self, x: f64, mirrored: bool) -> Path {
        let block = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let tile: &[Point] = if self.outline.len() >= 3 { &self.outline } else { &block };
        tile.iter()
            .map(|&[u, v]| [x + self.width_mm * if mirrored { 1.0 - u } else { u }, self.y + self.height_mm * v])
            .collect()
    }

    /// Why its outline cannot be sawn.
    pub(crate) fn outline_problem(&self) -> Option<&'static str> {
        let o = &self.outline;
        if o.is_empty() {
            return None;
        }
        if o.len() < 3 || o.len() > 2000 {
            return Some("de omtrek moet uit 3 tot 2000 punten bestaan");
        }
        if o.iter().flatten().any(|v| !v.is_finite() || !(-0.001..=1.001).contains(v)) {
            return Some("de omtrek valt buiten de maat van het deel");
        }
        let whole = tidy(vec![vec![o.clone()]].overlay(&Vec::<Shape>::new(), OverlayRule::Subject, FillRule::NonZero).into_iter().map(|s| s.into_iter().map(|p| p.into_iter().map(|[x, y]| [x * 1000.0, y * 1000.0]).collect()).collect()).collect());
        match whole.as_slice() {
            [one] if one.len() == 1 && area(&one[0]).abs() > 1000.0 => None,
            _ => Some("de omtrek kruist zichzelf of heeft geen oppervlak"),
        }
    }
}

/// The lines of `carved` that lie on copy `copy` of `copies`.
fn lines_of(carved: &CarvingLines, copy: usize, copies: usize) -> &[Path] {
    let n = carved.lines.len() / copies.max(1);
    &carved.lines[copy * n..(copy + 1) * n]
}

impl Kozijn {
    /// What the carvings in the jambs, sills and arch pieces take away. One too
    /// fine for a model is left out; it is then only on the drawings.
    pub fn carved_cuts(&self, carvings: &[CarvingLines]) -> Vec<CarvedCut> {
        let deep = self.frame.frame_depth;
        carvings
            .iter()
            .filter(|c| self.carvings.get(c.index).is_some_and(|k| !matches!(k.target, CarvingTarget::Trim { .. })))
            .filter(|c| c.lines.iter().map(Vec::len).sum::<usize>() <= POINT_LIMIT)
            .filter_map(|c| {
                let through = c.technique == CarvingTechnique::CutOut || c.depth_mm >= deep;
                let shapes = taken(&c.lines, c.tool_mm, through);
                (!shapes.is_empty()).then(|| CarvedCut { index: c.index, depth_mm: if through { deep } else { c.depth_mm }, shapes })
            })
            .collect()
    }

    /// Every ornamental part as it is made, with the carvings that are on it.
    pub fn carved_parts(&self, carvings: &[CarvingLines]) -> Vec<CarvedPart> {
        let mut out = Vec::new();
        for (number, part) in self.made_trim_parts() {
            let part_index = self.trim_parts.iter().position(|p| std::ptr::eq(p, part)).unwrap_or(0);
            let places = part.places(self.frame.outer_width);
            let on_it: Vec<&CarvingLines> = carvings
                .iter()
                .filter(|c| self.carvings.get(c.index).is_some_and(|k| k.target == CarvingTarget::Trim { index: part_index }))
                .collect();
            let points: usize = on_it.iter().flat_map(|c| &c.lines).map(Vec::len).sum();
            let thick = part.thickness_mm;
            for (copy, x) in places.iter().enumerate() {
                let body: Vec<Shape> = vec![vec![part.contour(*x, copy > 0)]];
                let uncut = points > POINT_LIMIT;
                let mut cuts: Vec<(f64, Vec<Shape>)> = Vec::new();
                if !uncut {
                    for c in &on_it {
                        let through = c.technique == CarvingTechnique::CutOut || c.depth_mm >= thick;
                        let depth = if through { thick } else { c.depth_mm };
                        cuts.push((depth, taken(lines_of(c, copy, places.len()), c.tool_mm, through)));
                    }
                }
                let mut depths: Vec<f64> = cuts.iter().map(|c| c.0).chain([thick]).collect();
                depths.sort_by(f64::total_cmp);
                depths.dedup_by(|a, b| (*a - *b).abs() < 0.01);
                let mut layers = Vec::new();
                let mut above = 0.0;
                for depth in depths {
                    let gone: Vec<Shape> = cuts.iter().filter(|c| c.0 >= depth - 0.01).flat_map(|c| c.1.iter().cloned()).collect();
                    let shapes = if gone.is_empty() { body.clone() } else { tidy(body.overlay(&gone, OverlayRule::Difference, FillRule::NonZero)) };
                    if !shapes.is_empty() {
                        layers.push(CarvedLayer { from_mm: thick - depth, to_mm: thick - above, shapes });
                    }
                    above = depth;
                }
                layers.reverse();
                out.push(CarvedPart { part_index, copy, number, layers, uncut });
            }
        }
        out
    }
}

/// A piece that is carved, with everything the machine needs of it.
struct Job {
    title: String,
    outline: Path,
    thickness: f64,
    /// Depth (`None`: right through), cutter and centre lines.
    passes: Vec<(Option<f64>, f64, Vec<Path>)>,
}

fn jobs(k: &Kozijn, g: &KozijnGeometry2D) -> Vec<Job> {
    let mut jobs: Vec<(String, Job)> = Vec::new();
    for c in &g.carvings {
        let Some(carving) = k.carvings.get(c.index) else { continue };
        let rect = |r: &Rect2D| vec![[r.x, r.y], [r.x + r.width, r.y], [r.x + r.width, r.y + r.height], [r.x, r.y + r.height]];
        // where the piece lies, as often as it is drawn
        let (outlines, thickness): (Vec<Path>, f64) = match carving.target {
            CarvingTarget::Trim { index } => {
                let Some(part) = k.trim_parts.get(index) else { continue };
                let places = part.places(k.frame.outer_width);
                (places.iter().enumerate().map(|(i, x)| part.contour(*x, i > 0)).collect(), part.thickness_mm)
            }
            CarvingTarget::FrameArc => {
                let Some(m) = g.curved_timber.iter().find(|m| format!("{}-BO{}", k.mark, m.index + 1) == c.piece_id && m.role == crate::curved_timber::TimberRole::Arc) else { continue };
                (vec![crate::roeden::polygon_of(&m.outline)], k.frame.frame_depth)
            }
            frame => {
                let slot = match frame { CarvingTarget::FrameTop => 0, CarvingTarget::FrameBottom => 1, CarvingTarget::FrameLeft => 2, _ => 3 };
                let Some(r) = g.frame_rects.get(slot) else { continue };
                (vec![rect(r)], k.frame.frame_depth)
            }
        };
        let through = c.technique == CarvingTechnique::CutOut || c.depth_mm >= thickness;
        let copies = outlines.len();
        for (copy, outline) in outlines.into_iter().enumerate() {
            let lines = on_the_piece(lines_of(c, copy, copies), &outline);
            let key = format!("{}#{copy}", c.piece_id);
            let pass = (if through { None } else { Some(c.depth_mm) }, c.tool_mm, lines);
            if let Some((_, job)) = jobs.iter_mut().find(|(k, _)| *k == key) {
                job.passes.push(pass);
            } else {
                let title = format!("{} {}{}", c.piece_id, c.member, if copy > 0 { " (spiegelbeeld)" } else { "" });
                jobs.push((key, Job { title, outline, thickness, passes: vec![pass] }));
            }
        }
    }
    jobs.into_iter().map(|(_, j)| j).collect()
}

/// The lines, cut off where they leave the piece.
fn on_the_piece(lines: &[Path], outline: &Path) -> Vec<Path> {
    let inside = |p: &Point| {
        let mut odd = false;
        for (a, b) in outline.iter().zip(outline.iter().cycle().skip(1)) {
            if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]) {
                odd = !odd;
            }
        }
        odd
    };
    let mut out = Vec::new();
    for line in lines {
        if line.iter().all(inside) {
            out.push(line.clone());
        } else {
            out.extend(thinned(line).clip_by(outline, FillRule::NonZero, ClipRule { invert: false, boundary_included: false }));
        }
    }
    out
}

/// The centre lines of every carving as DXF R12, 1:1, seen on the face that is
/// carved: each piece with its outline, and the lines on a layer per depth. No
/// cutter offset and no feeds: those belong to the machine.
pub fn dxf(k: &Kozijn) -> Result<String, String> {
    let g = compute_2d_geometry(k);
    let jobs = jobs(k, &g);
    if jobs.is_empty() {
        return Err("Dit kozijn heeft geen snijwerk".into());
    }
    let mut out = Dxf::default();
    let mut top = 0.0;
    for job in &jobs {
        let low = job.outline.iter().fold([f64::MAX; 2], |l, p| [l[0].min(p[0]), l[1].min(p[1])]);
        let high = job.outline.iter().fold([f64::MIN; 2], |h, p| [h[0].max(p[0]), h[1].max(p[1])]);
        let base = top - (high[1] - low[1]);
        // lower left corner of the piece at the left of its row, y up
        let place = |p: &Point| [p[0] - low[0], base + high[1] - p[1]];
        out.path("STUK", 7, true, &job.outline.iter().map(place).collect::<Path>());
        let mut notes = vec![format!("{} {:.0}x{:.0}x{:.0} mm", job.title, high[0] - low[0], high[1] - low[1], job.thickness)];
        for (i, (depth, tool, lines)) in job.passes.iter().enumerate() {
            let (layer, color, note) = match depth {
                Some(d) => (format!("HARTLIJN_{d:.1}MM").replace('.', "_"), 3 + (i % 4) as u8, format!("{d:.1} mm diep")),
                None => ("HARTLIJN_DOOR".to_string(), 1, "door en door".to_string()),
            };
            for line in lines {
                let closed = is_closed(line);
                let points: Path = line[..line.len() - usize::from(closed)].iter().map(place).collect();
                out.path(&layer, color, closed, &points);
            }
            notes.push(format!("{layer}: {note}, frees {tool:.1} mm"));
        }
        for (i, note) in notes.iter().enumerate() {
            out.text("TEKST", 8, [0.0, base - 14.0 - 12.0 * i as f64], 8.0, note);
        }
        top = base - 40.0 - 12.0 * notes.len() as f64;
    }
    Ok(out.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn total(shapes: &[Shape]) -> f64 {
        shapes.iter().map(|s| area(&s[0]).abs() - s[1..].iter().map(|h| area(h).abs()).sum::<f64>()).sum()
    }

    fn with_trim(outline: &str, carvings: &str) -> Kozijn {
        let mut k = Kozijn::new("Sier", "K01", 1000.0, 1400.0);
        k.set_trim_parts(&format!(r#"[{{"kind":"cap","material":"meranti","widthMm":400,"heightMm":200,"thicknessMm":28,"x":0,"y":-200,"quantity":2,"outline":{outline}}}]"#)).unwrap();
        k.set_carvings(carvings).unwrap();
        k
    }

    const SQUARE: &str = r#"[[0.25,0.25],[0.75,0.25],[0.75,0.75],[0.25,0.75],[0.25,0.25]]"#;

    fn carving(technique: &str, depth: f64) -> String {
        format!(r#"{{"on":"trim","index":0,"technique":"{technique}","depthMm":{depth},"toolMm":4,"paths":[{SQUARE}],"aspect":1,"repeat":1,"marginMm":0}}"#)
    }

    #[test]
    fn a_plain_part_is_one_block_and_a_sawn_one_follows_its_outline() {
        let g = compute_2d_geometry(&with_trim("[]", "[]"));
        assert_eq!(g.carved_parts.len(), 2, "the pair");
        assert_eq!(g.carved_parts[0].layers.len(), 1);
        assert!((total(&g.carved_parts[0].layers[0].shapes) - 80_000.0).abs() < 1.0);

        let g = compute_2d_geometry(&with_trim("[[0,1],[1,1],[0.8,0]]", "[]"));
        let [a, b] = &g.carved_parts[..] else { panic!() };
        assert!((total(&a.layers[0].shapes) - 40_000.0).abs() < 1.0);
        // the second is the mirror image: its top lies at the other side
        let top = |p: &CarvedPart| p.layers[0].shapes[0][0].iter().find(|q| (q[1] + 200.0).abs() < 0.01).unwrap()[0];
        assert!((top(a) - 320.0).abs() < 0.01 && (top(b) - 680.0).abs() < 0.01);
    }

    #[test]
    fn relief_leaves_a_floor_and_a_cut_out_drops_the_piece_inside() {
        let k = with_trim("[]", &format!("[{}]", carving("relief", 6.0)));
        let part = &compute_2d_geometry(&k).carved_parts[0];
        let [floor, face] = &part.layers[..] else { panic!("{:?}", part.layers.len()) };
        assert_eq!((floor.from_mm, floor.to_mm, face.from_mm, face.to_mm), (0.0, 22.0, 22.0, 28.0));
        assert!((total(&floor.shapes) - 80_000.0).abs() < 1.0);
        // a groove 4 wide along a square of 100
        assert!((total(&face.shapes) - (80_000.0 - 1600.0)).abs() < 5.0, "{}", total(&face.shapes));
        assert_eq!(face.shapes.len(), 2, "the field inside the groove stands");

        let k = with_trim("[]", &format!("[{}]", carving("cut_out", 6.0)));
        let part = &compute_2d_geometry(&k).carved_parts[0];
        assert_eq!(part.layers.len(), 1);
        let shapes = &part.layers[0].shapes;
        assert_eq!((shapes.len(), shapes[0].len()), (1, 2), "one piece with one hole");
        assert!((total(shapes) - (80_000.0 - 104.0 * 104.0)).abs() < 10.0);
    }

    #[test]
    fn two_depths_give_three_layers() {
        let mut other: serde_json::Value = serde_json::from_str(&carving("relief", 10.0)).unwrap();
        other["paths"] = serde_json::json!([[[0.0, 0.5], [1.0, 0.5]]]);
        let k = with_trim("[]", &format!("[{},{other}]", carving("relief", 4.0)));
        let layers = &compute_2d_geometry(&k).carved_parts[0].layers;
        assert_eq!(layers.iter().map(|l| (l.from_mm, l.to_mm)).collect::<Vec<_>>(), vec![(0.0, 18.0), (18.0, 24.0), (24.0, 28.0)]);
        assert!(total(&layers[0].shapes) > total(&layers[1].shapes) && total(&layers[1].shapes) > total(&layers[2].shapes));
    }

    #[test]
    fn an_outline_that_cannot_be_sawn_is_refused() {
        let mut k = Kozijn::new("Sier", "K01", 1000.0, 1400.0);
        for bad in ["[[0,0],[1,1]]", "[[0,0],[1,1],[1,0],[0,1]]", "[[0,0],[2,0],[1,1]]", "[[0,0],[0.5,0],[1,0]]"] {
            let json = format!(r#"[{{"kind":"cap","material":"eiken","widthMm":400,"heightMm":200,"thicknessMm":28,"x":0,"y":0,"outline":{bad}}}]"#);
            assert!(k.set_trim_parts(&json).unwrap_err().contains("omtrek"), "{bad}");
        }
        assert!(k.trim_parts.is_empty());
    }

    #[test]
    fn the_dxf_has_the_centre_lines_on_a_layer_per_depth() {
        let mut k = with_trim("[[0,1],[1,1],[0.8,0]]", &format!(r#"[{},{},{{"on":"frame_top","depthMm":2.5,"paths":[[[0,1],[0.5,0],[1,1]]],"aspect":2}}]"#, carving("relief", 6.0), carving("cut_out", 6.0)));
        let text = dxf(&k).unwrap();
        for layer in ["STUK", "HARTLIJN_6_0MM", "HARTLIJN_2_5MM", "HARTLIJN_DOOR"] {
            assert!(text.contains(&format!("2\n{layer}\n")), "{layer}");
        }
        assert!(text.contains("K01-S1") && text.contains("K01-DB") && text.contains("spiegelbeeld"));
        // nothing is cut beside the piece it belongs to
        assert!(!text.contains("NaN") && text.contains("frees 4.0 mm"));
        k.carvings.clear();
        assert!(dxf(&k).is_err());
    }

    #[test]
    fn a_line_beside_the_piece_is_cut_off_at_its_edge() {
        let outline = vec![[0.0, 0.0], [100.0, 0.0], [100.0, 100.0], [0.0, 100.0]];
        let lines = on_the_piece(&[vec![[-50.0, 50.0], [150.0, 50.0]]], &outline);
        assert_eq!(lines.len(), 1);
        let (a, b) = (lines[0][0], lines[0][lines[0].len() - 1]);
        assert!(((a[0] - b[0]).abs() - 100.0).abs() < 0.01, "{lines:?}");
    }

    #[test]
    fn an_ornament_is_one_shape_instead_of_hundreds_of_strips() {
        let mut k = Kozijn::new("Sier", "K01", 1400.0, 1400.0);
        k.ornaments = serde_json::from_str(r#"[{"kind":"iris","size":560,"x":700,"y":500,"rotation":0}]"#).unwrap();
        let shapes = crate::export::outline::ornament_shapes(&k.ornaments[0]);
        assert!(!shapes.is_empty() && shapes.len() < 12, "{}", shapes.len());
    }
}
