//! The stepped sill and tussendorpels as solids. Everything else in the model
//! is flat in the elevation and goes straight through the wall; these lie along
//! the frame, with the feet of the uprights cut to them, the aluminium profiles
//! on them, and what stands in the light where it really stands.
use super::outline::{carved, rect, Part};
use crate::carved_parts::{common, cut_layers, minus, Shape};
use crate::geometry::{CellRect, KozijnGeometry2D, Rect2D};
use crate::timber_sill::{SillPart, TimberSill};
use std::borrow::Cow;

type Path = Vec<[f64; 2]>;

/// A section that lies along the frame: points down the elevation and into the
/// wall, from `x` over `length`.
#[derive(Clone)]
pub struct Lying {
    pub section: Path,
    pub x: f64,
    pub length: f64,
}

/// A carving deeper than this goes through the thin outside of a stepped sill.
const DEEPEST_CARVING: f64 = 40.0;
/// Glass is held this far from its stop, a sash this far.
const GLASS_GAP: f64 = 4.0;
const SASH_GAP: f64 = 5.0;

struct Step<'a> {
    rect: Rect2D,
    /// The number of its first profile in the lists.
    first: usize,
    made: &'a TimberSill,
}

impl Step<'_> {
    fn bottom(&self) -> f64 {
        self.rect.y + self.rect.height
    }

    fn placed(&self, outline: &[[f64; 2]]) -> Path {
        outline.iter().map(|p| [self.bottom() - p[0], p[1]]).collect()
    }

    fn right(&self) -> f64 {
        self.rect.x + self.rect.width
    }
}

fn steps(g: &KozijnGeometry2D) -> Vec<Step<'_>> {
    let mut steps = Vec::new();
    // in a mitred frame the sill has no straight ends
    if let Some(made) = g.timber_sill.as_ref().filter(|_| g.frame_polygons.is_empty()) {
        let height = made.outline.iter().map(|p| p[0]).fold(0.0, f64::max);
        let o = &g.outer_rect;
        steps.push(Step { first: 0, rect: Rect2D { x: o.x, y: o.y + o.height - height, width: o.width, height }, made });
    }
    let mut first = g.timber_sill.as_ref().map_or(0, |s| s.parts.len());
    for rail in &g.timber_rails {
        steps.push(Step { rect: rail.rect.clone(), first, made: &rail.section });
        first += rail.section.parts.len();
    }
    steps
}

/// Whether the model has anything that is not flat in the elevation.
pub fn any(g: &KozijnGeometry2D) -> bool {
    !steps(g).is_empty()
}

/// The solids of one piece: its carvings cut in and, on a stepped sill or
/// tussendorpel, its own section or its foot.
pub fn solids(part: &Part, g: &KozijnGeometry2D) -> Vec<Part> {
    let steps = steps(g);
    if steps.is_empty() || part.area() < 1e-6 {
        return carved(part, &g.carved_cuts);
    }
    if !matches!(part.role, "FrameMember" | "Divider") {
        return carved(&stood(part, g, &steps), &g.carved_cuts);
    }
    let whole: Shape = std::iter::once(&part.path).chain(&part.holes).cloned().collect();
    let mut rest = vec![whole];
    let mut out = Vec::new();
    for step in &steps {
        let strip = rect(&step.rect);
        let here = common(&rest, &strip);
        let own = here.iter().find(|s| s.len() == 1 && {
            let b = bounds(&s[0]);
            (crate::carved_parts::area(&s[0]).abs() - b.width * b.height).abs() < 1.0 && (b.height - step.rect.height).abs() < 0.01 && b.width > b.height.max(0.6 * step.rect.width)
        });
        if let Some(b) = own.map(|s| bounds(&s[0])) {
            rest = minus(&rest, &strip);
            out.extend(lie(part, step, &b, g));
        }
        // the feet of the uprights that stand on it, down to its fall
        let band = |y: f64| common(&rest, &rect(&Rect2D { x: step.rect.x, y, width: step.rect.width, height: 0.5 }));
        let through = band(step.rect.y);
        for foot in band(step.rect.y - 0.5) {
            let b = bounds(&foot[0]);
            if through.iter().any(|t| { let t = bounds(&t[0]); t.x < b.x + b.width - 0.1 && t.x + t.width > b.x + 0.1 }) {
                continue;
            }
            let Some(high) = step.made.outline.iter().position(|p| (p[1] - step.made.shoulder).abs() < 1e-6 && p[0] >= step.rect.height - 1e-6) else { continue };
            let mut section = vec![[step.rect.height, 0.0]];
            section.extend(step.made.outline[1..=high].iter());
            out.push(lying(part, part.role, step.placed(&section), b.x, b.width));
        }
    }
    for shape in rest {
        let mut shape = shape.into_iter();
        if let Some(path) = shape.next() {
            out.extend(carved(&Part { path, holes: shape.collect(), lying: None, ..*part }, &g.carved_cuts));
        }
    }
    out
}

/// The member itself over the width it has here. Its carvings are cut in a flat
/// layer of its outside face, with the rest of the section behind and above it.
fn lie(part: &Part, step: &Step, over: &Rect2D, g: &KozijnGeometry2D) -> Vec<Part> {
    let section = step.placed(&step.made.outline);
    let face = Rect2D { x: over.x, y: step.bottom() - step.made.face(), width: over.width, height: step.made.face() };
    let deep = if part.role == "FrameMember" {
        g.carved_cuts.iter().filter(|c| !common(&c.shapes, &rect(&face)).is_empty()).map(|c| c.depth_mm).fold(0.0, f64::max)
    } else {
        0.0
    };
    if deep <= 0.0 {
        return vec![lying(part, part.role, section, over.x, over.width)];
    }
    if deep > DEEPEST_CARVING {
        return carved(&Part { path: rect(over), holes: vec![], lying: None, ..*part }, &g.carved_cuts);
    }
    let mut out: Vec<Part> = cut_layers(&vec![rect(&face)], deep, &g.carved_cuts)
        .into_iter()
        .flat_map(|(from, to, shapes)| shapes.into_iter().map(move |s| (s, from, to)))
        .map(|(mut s, from, to)| {
            let path = s.remove(0);
            Part { path, holes: s, depth: to - from, offset: from, lying: None, ..*part }
        })
        .collect();
    let front = rect(&Rect2D { x: face.y, y: -1.0, width: face.height + 1.0, height: deep + 1.0 });
    out.extend(minus(&[vec![section]], &front).into_iter().map(|s| lying(part, part.role, s[0].clone(), over.x, over.width)));
    out
}

fn lying(part: &Part, role: &'static str, section: Path, x: f64, length: f64) -> Part {
    let b = bounds(&section);
    Part {
        path: rect(&Rect2D { x, y: b.x, width: length, height: b.width }),
        holes: vec![],
        role,
        offset: b.y,
        depth: b.height,
        lying: Some(Lying { section, x, length }),
        ..*part
    }
}

/// The aluminium profiles on the stepped members, each with its light and its
/// number in the lists.
pub fn profiles(g: &KozijnGeometry2D) -> Vec<(usize, Part)> {
    let none = Part { path: vec![], holes: vec![], role: "SillProfile", depth: 0.0, offset: 0.0, cell: None, cut: None, lying: None };
    steps(g)
        .iter()
        .flat_map(|step| step.made.parts.iter().enumerate().map(move |(i, p)| (step, step.first + i, p)))
        .filter(|(_, _, p)| p.length_mm > 0.0)
        .map(|(step, i, p): (_, _, &SillPart)| (i, Part { cell: Some(p.cell_index), ..lying(&none, "SillProfile", step.placed(&p.outline), p.x, p.length_mm) }))
        .collect()
}

/// A pane, a panel or a sash on such a member: against the stop it closes on
/// and down to what it stands on. Elsewhere it stays in the middle of the frame.
fn stood<'a>(part: &'a Part, g: &KozijnGeometry2D, steps: &[Step]) -> Cow<'a, Part> {
    let stands = |c: &&CellRect| Some(c.cell_index) == part.cell;
    let Some((cell, step)) = g.cell_rects.iter().find(stands).and_then(|c| {
        let foot = c.rect.y + c.rect.height;
        steps.iter().find(|s| (s.rect.y - foot).abs() < 1e-3 && c.rect.x < s.right() - 1e-3 && c.rect.x + c.rect.width > s.rect.x + 1e-3).map(|s| (c, s))
    }) else {
        return Cow::Borrowed(part);
    };
    use crate::glaslat::GlaslatPosition::Buiten;
    let depth = step.made.outline.iter().map(|p| p[1]).fold(0.0, f64::max);
    let (stop, shoulder) = (step.made.jamb_stop, step.made.shoulder);
    let own_profile = |kind| step.made.parts.iter().any(|p| p.cell_index == cell.cell_index && p.kind == kind);
    let foot = cell.rect.y + cell.rect.height;
    let sash = cell.fit.as_ref().and_then(|f| f.sash_outer.as_ref());
    let inward = own_profile(crate::timber_sill::SillPartKind::Stop);
    // where the leaf stands, as thick as there is room for
    let leaf = |thick: f64| if inward {
        let from = stop + SASH_GAP;
        (from, thick.min(depth - from))
    } else {
        let to = shoulder - SASH_GAP;
        (to - thick.min(to), thick.min(to))
    };
    let mut p = part.clone();
    let mut to = None;
    match (part.role, sash) {
        ("Sash", Some(outer)) => {
            (p.offset, p.depth) = leaf(part.depth);
            to = Some(outer.y + outer.height);
        }
        ("Glazing" | "GlazingBar", Some(_)) => {
            // in the middle of its leaf, as it is in the middle of the frame elsewhere
            let (from, thick) = leaf(54.0);
            p.offset += from + thick / 2.0 - depth / 2.0;
        }
        ("Glazing" | "GlazingBar" | "Panel", None) => {
            let thick = cell.fit.as_ref().map_or(part.depth, |f| f.glass_thickness);
            let outside = cell.fit.as_ref().is_some_and(|f| f.bead_position == Buiten);
            let from = if outside { shoulder - GLASS_GAP - thick } else { (stop + GLASS_GAP).min(depth - thick) };
            p.offset = if part.role == "GlazingBar" { from - part.depth } else { from };
            if part.role != "GlazingBar" {
                to = Some(cell.fit.as_ref().map_or(foot - 5.0, |f| f.glass.y + f.glass.height));
            }
        }
        _ => return Cow::Borrowed(part),
    }
    if let Some(to) = to {
        for q in p.path.iter_mut().filter(|q| (q[1] - foot).abs() < 1e-3) {
            q[1] = to;
        }
    }
    Cow::Owned(p)
}

fn bounds(path: &[[f64; 2]]) -> Rect2D {
    let of = |i: usize| path.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(p[i]), hi.max(p[i])));
    let ((x, r), (y, b)) = (of(0), of(1));
    Rect2D { x, y, width: r - x, height: b - y }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::outline::carved_solids;
    use crate::kozijn::{Kozijn, OpeningDirection, PanelType, ShapeType};

    fn volume(p: &Part) -> f64 {
        let (points, faces) = p.mesh(2000.0).unwrap();
        faces.chunks_exact(3).map(|f| {
            let [a, b, c] = [f[0], f[1], f[2]].map(|i| points[i as usize]);
            (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0
        }).sum()
    }

    fn two_high() -> Kozijn {
        let mut k = Kozijn::new("Trap", "T1", 1200.0, 1800.0);
        k.add_row(800.0);
        k.add_column(560.0);
        k.cells[0].panel_type = PanelType::TurnTilt;
        k.cells[0].opening_direction = Some(OpeningDirection::Inward);
        k
    }

    /// Every solid faces outward, and the sill has the volume of its section.
    #[test]
    fn a_stepped_sill_is_one_solid_with_the_volume_of_its_section() {
        let k = two_high();
        let g = crate::geometry::compute_2d_geometry(&k);
        let solids = carved_solids(&k).unwrap();
        assert!(solids.iter().all(|p| volume(p) > 0.0));
        let section = crate::carved_parts::area(&g.timber_sill.as_ref().unwrap().outline).abs();
        let sill = solids.iter().filter(|p| p.lying.is_some() && p.role == "FrameMember").max_by(|a, b| volume(a).total_cmp(&volume(b))).unwrap();
        assert!((volume(sill) - section * sill.lying.as_ref().unwrap().length).abs() < 1.0);
        assert_eq!(sill.lying.as_ref().unwrap().length, 1200.0);
        // four profiles on four lights, and the feet of the uprights under them
        assert_eq!(solids.iter().filter(|p| p.role == "SillProfile").count(), 4);
        assert!(solids.iter().filter(|p| p.role == "FrameMember" && p.lying.is_some()).count() >= 3);
    }

    /// Glass stands behind the profile it leans on, a sash behind its gutter.
    #[test]
    fn what_stands_on_it_is_where_the_section_has_it() {
        let k = two_high();
        let g = crate::geometry::compute_2d_geometry(&k);
        let solids = carved_solids(&k).unwrap();
        let stop = g.timber_sill.as_ref().unwrap().jamb_stop;
        let pane = solids.iter().find(|p| p.role == "Glazing" && p.cell == Some(2)).unwrap();
        assert_eq!(pane.offset, stop + 4.0);
        let low = pane.path.iter().map(|p| p[1]).fold(0.0, f64::max);
        assert!((1800.0 - 67.0 - 5.0 - low).abs() < 1.1, "{low}");
        let sash = solids.iter().find(|p| p.role == "Sash").unwrap();
        assert_eq!((sash.offset, sash.offset + sash.depth), (stop + 5.0, 114.0));
        // the elevation is not touched by it
        let flat = crate::export::outline::parts(&k).unwrap();
        assert!(flat.iter().all(|p| p.lying.is_none() && p.role != "SillProfile"));
    }

    /// The ring of an arched frame loses its square sill and nothing else.
    #[test]
    fn an_arched_frame_stands_on_it_too() {
        let mut k = Kozijn::new("Boog", "B1", 1000.0, 1500.0);
        k.frame.shape.shape_type = ShapeType::Arched;
        k.frame.shape.arch_height = Some(250.0);
        let g = crate::geometry::compute_2d_geometry(&k);
        let made = g.timber_sill.as_ref().unwrap();
        let sum = |parts: &[Part]| parts.iter().filter(|p| p.role == "FrameMember").map(volume).sum::<f64>();
        let ring: Vec<Part> = crate::export::outline::parts(&k).unwrap().into_iter().filter(|p| p.role == "FrameMember").collect();
        let taken = 1000.0 * (67.0 * 114.0 - crate::carved_parts::area(&made.outline).abs());
        let feet = sum(&carved_solids(&k).unwrap()) - (sum(&ring) - taken);
        // the wedge under both jambs, no more
        assert!(feet > 2.0 * 67.0 * 17.0 * 70.0 && feet < 2.0 * 67.0 * 29.0 * 73.0, "{feet}");
    }

    #[test]
    fn a_carving_stays_in_the_outside_face_of_the_sill() {
        let mut k = two_high();
        k.frame.aansluiting.dorpel = crate::edge::DorpelMake::Hout;
        let g = crate::geometry::compute_2d_geometry(&k);
        assert!(!any(&g) && profiles(&g).is_empty(), "a timber sill stays a block");
    }
}
