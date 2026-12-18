//! Independent supplier detail, never a substitution for the selected sill.
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Input {
    pub system: String,
    pub fb: f64,
    pub fh: f64,
    pub groove: f64,
    pub packer: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mount: Option<Mount>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Study {
    #[serde(default)]
    pub tooling: tooling::Tooling,
    pub input: Input,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installed: Option<Installed>,
    pub title: String,
    pub source: String,
    pub datum: String,
    pub gh: f64,
    pub dm: f64,
    pub holes: Vec<[f64; 2]>,
    pub rows: Vec<String>,
    pub holds: Vec<String>,
    pub issue: Option<String>,
    /// Width, overall length, depth, centre relative to spindle.
    pub cup: Option<[f64; 4]>,
    pub pocket: Option<[f64; 4]>,
    /// End-relative milling lengths and remaining web.
    pub mills: Option<[f64; 3]>,
}
pub fn calculate(input: &Input) -> Study {
    let Input {
        fb,
        fh,
        groove: g,
        packer: p,
        ..
    } = *input;
    let mut h = Study {
        tooling: Default::default(),
        installed: None,
        input: input.clone(),
        title: String::new(),
        source: String::new(),
        datum: String::new(),
        gh: 0.,
        dm: 37.5,
        holes: vec![],
        rows: vec![],
        holds: vec![],
        issue: None,
        cup: None,
        pocket: None,
        mills: None,
    };
    let whole = input.mount.is_some() || (fb.fract() == 0. && fh.fract() == 0.);
    match input.system.as_str() {
        "gu" => {
            h.title = "GU-934  /  Schema A  /  hout".into();
            h.source = "GU 6-30021-24-0, 6-30015-01, 6-30017-01 / G34777 p. 7, 43-46".into();
            h.datum = "onderkant dekrail".into();
            h.gh = 980.;
            if !whole || !(600.0..=3300.).contains(&fb) || !(1836.0..=2364.).contains(&fh) {
                h.issue = Some("Controlebereik FB 600-3300, FH 1836-2364 mm.".into());
                return h;
            }
            h.rows = vec![
                "Aandrijving 6-30021-24-0-1 / PZ / stift 10 vierkant".into(),
                "U-rail 22 x 22, voorraad 2270 / kastdiepte totaal 52".into(),
                "Sluitpennen t.o.v. onderste pen +980 en +1450".into(),
                "Voor 6-30015-01 / achter 6-30017-01".into(),
                "BS1 en BS2 / bevestiging 5 x 50 / BS3 koppelt de wagens".into(),
                format!(
                    "Stang {} (selectie reparatieblad)",
                    if fb <= 2350. {
                        "9-25476-18"
                    } else {
                        "9-25476-33"
                    }
                ),
            ];
            h.holds = vec![
                "Wagenfreesdiepte 56 alleen volgens reparatieblad, breedte en lengte open.".into(),
                "Kast is een productcontour. Boor- en freesmal 0-48511/12/67-FJ ontbreken.".into(),
            ];
        }
        "si" => {
            h.title = "SIEGENIA PORTAL HS 300  /  ECO PASS 92-30".into();
            h.source = "H48.HS_HZS103DE / KH0130-01 / 05.2014 p. 4, 6, 22-23, 30-31".into();
            h.datum = "vleugelonderkant".into();
            if !whole
                || !(720.0..=3335.).contains(&fb)
                || !(1208.0..=2675.).contains(&fh)
                || (fh > 1775. && fh <= 1790.)
            {
                h.issue=Some("FB 720-3335, FH 1208-2675. FH 1776-1790 geblokkeerd wegens verschil blad 4 en 6.".into());
                return h;
            }
            let (size, code) = if fh <= 1775. {
                (170, 1)
            } else if fh <= 2275. {
                (220, 2)
            } else {
                (260, 3)
            };
            h.gh = if size == 170 { 410. } else { 1010. };
            h.holes = vec![[40., 12.], [0., 20.], [-40., 12.], [-69., 20.], [-85., 20.]];
            h.pocket = Some([22., 100., 62., -20.]);
            h.cup = Some([26., 92., 12., 0.]);
            h.rows = vec![
                format!("PZ {size} / PGKB00{code}0-52401 / standaard t/m 200 kg"),
                "PMKB0300-10001 / V + H / pen 6 x 16 / schroef 4,8 x 50".into(),
                format!("Stang FB - 620 = {} / aandrijving M5 x 13", fb - 620.),
                "As 45,5 uit kant / DM 37,5 vanaf 8 / mal EB 650-3".into(),
                "Kast 22 breed, 62 diep / slag -70 tot +30 / frees D >= 200".into(),
                "Kom 26 x 92, 12 diep / frees D20, kopieerring D27".into(),
            ];
            h.holds = vec![
                format!(
                    "Conflict aandrijving: blad 6 FH-115 = {}, blad 23 FH-120 = {}. Niet afkorten.",
                    fh - 115.,
                    fh - 120.
                ),
                "Normale drempel. Controleer boormal en loopwagengroef op profieltekening.".into(),
            ];
        }
        "ro" => {
            h.title = "Roto Patio Lift  /  Standard 300  /  kunststof".into();
            h.source = "IMO_324_DE_v1 / 03.2021 p. 37, 75-81 / s20a1287-900".into();
            h.datum = "oplegvlak loopwagen".into();
            let a = 405. + g - p;
            let web = fb - a - 425.;
            if !whole
                || !(720.0..=3000.).contains(&fb)
                || !(1801.0..=3100.).contains(&fh)
                || !(0.0..=60.).contains(&g)
                || !(0.0..32.).contains(&p)
                || fb < 930. - g + p
                || web < 100.
            {
                h.issue=Some("FB 720-3000, FH 1801-3100. Groef 0-60, onderlegger 0 tot <32. FB >= 930 - groef + onderlegger en reststuk >= 100.".into());
                return h;
            }
            h.gh = 953.;
            let gear = if fh <= 2200. {
                840378
            } else if fh <= 2600. {
                840379
            } else {
                840382
            };
            h.holes = vec![[40., 12.], [0., 18.], [-40., 12.], [-69., 20.], [-85., 20.]];
            h.pocket = Some([22., 232., 32. - p, -2.]);
            h.cup = Some([30., 96., 14., 0.]);
            h.mills = Some([a, 365., web]);
            h.rows =
                vec![format!("PZ {gear} / set 840245 met adapter / tot 300 kg"),
 format!("Groef {g} / onderlegger {p} / stang FB - groef + onderlegger - 710 = {:.2}",fb-g+p-710.),
 format!("Voor {a} / achter 365 op 60 uit einde / rest {web}"),
 format!("Kast 22 x 232, diep 32 - {p} = {} / boven GH +114",32.-p),
 "Kom ovaal 30 x 96 / gekozen diepte 14".into(),
 "Penverbinding / aanhaalmoment adapter 8-12 Nm".into()];
            h.holds = vec![
                "Alleen kunststof. Controleer as t.o.v. profiel, versterking en komdiepte.".into(),
                "Wagenfrezing 22 breed. Controleer diepte volgens profielblad.".into(),
            ];
        }
        _ => h.issue = Some("Onbekend beslag".into()),
    }
    if h.issue.is_none() {
        h.tooling = tooling::reference(&h);
    }
    h
}
#[path = "hs_tooling.rs"]
pub mod tooling;
#[cfg(test)]
mod tests {
    use super::*;
    fn study(system: &str, fb: f64, fh: f64) -> Study {
        calculate(&Input {
            system: system.into(),
            fb,
            fh,
            groove: 20.,
            packer: 5.,
            mount: None,
        })
    }
    #[test]
    fn ranges() {
        assert!(study("gu", 1500., 2365.).issue.is_some());
        assert_eq!(study("gu", 1500., 2364.).holes.len(), 0);
        assert_eq!(study("si", 1200., 1775.).gh, 410.);
        assert!(study("si", 1200., 1780.).issue.is_some());
        assert_eq!(study("si", 1200., 1791.).gh, 1010.);
        assert!(study("ro", 930., 2200.).issue.is_some());
        let r = study("ro", 945., 2200.);
        assert_eq!(r.mills, Some([420., 365., 100.]));
        assert_eq!(r.pocket.unwrap()[2], 27.);
        assert_eq!(r.holes[1], [0., 18.]);
        assert!(study("unknown", 2000., 2000.).issue.is_some());
    }
}

use crate::{
    dts::Assembly,
    geometry::{CellRect, Rect2D},
    kozijn::{Kozijn, Material, PanelType},
    layout::Vakvulling,
};

/// Order datums are relative to the moving leaf, never the outer frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mount {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clearance: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jig: Option<tooling::Jig>,
    pub datum: f64,
    pub spindle: f64,
    #[serde(default)]
    pub gu_slot: Option<[f64; 4]>,
    #[serde(default)]
    pub roller_slot: Option<[f64; 2]>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Installed {
    pub cell: usize,
    pub left: bool,
    pub moving: Rect2D,
    pub fixed: Rect2D,
    pub depth: f64,
    pub stile: f64,
    pub axis: f64,
    pub fixed_axis: f64,
    pub handle_x: f64,
    pub handle_y: f64,
    pub spindle: f64,
    pub height: f64,
    pub source: String,
    pub member: String,
}
pub fn resolve(
    k: &Kozijn,
    cells: &mut [CellRect],
    sill: Option<&Assembly>,
    irregular: bool,
) -> Option<Study> {
    let edge = k.frame.edges.get(3)?;
    let input = edge.hs_study.as_ref()?;
    let Some(order) = &input.mount else {
        return Some(calculate(input));
    };
    let mut h = calculate(input);
    let outcome = install(k, cells, sill, irregular, input, order, edge.slide_left);
    match outcome {
        Ok(study) => Some(study),
        Err(e) => {
            h.issue = Some(format!("Koppeling geblokkeerd. {e}"));
            Some(h)
        }
    }
}

fn install(
    k: &Kozijn,
    cells: &mut [CellRect],
    sill: Option<&Assembly>,
    irregular: bool,
    input: &Input,
    order: &Mount,
    left: bool,
) -> Result<Study, String> {
    let f = &k.frame;
    let si = input.system == "si";
    let ro = input.system == "ro";
    if irregular {
        return Err("Alleen rechthoekige puien.".into());
    }
    if !matches!(
        (&f.material, ro),
        (Material::Pvc, true) | (Material::Wood(_), false)
    ) {
        return Err("Roto vereist kunststof, GU en SIEGENIA vereisen hout.".into());
    }
    if let Some(d) = sill {
        if d.hardware.is_some() || d.issue.is_some() || d.track.is_none() {
            return Err("Controleer de dorpel. Geen combinatie met een andere beslagset.".into());
        }
    }
    let lower = f.outer_height - sill.map_or(f.frame_width, |d| d.height);
    let mut candidates = cells.iter_mut().filter(|cr| {
        let lift = match &cr.vulling {
            Some(Vakvulling::Deur { door_kind, .. }) => door_kind == "hefschuif",
            Some(Vakvulling::Raam { open_type, .. }) => open_type == "hefschuif",
            None => k
                .cells
                .get(cr.cell_index)
                .is_some_and(|c| c.panel_type == PanelType::LiftSlide),
            _ => false,
        };
        lift && (cr.rect.y + cr.rect.height - lower).abs() < 0.001
    });
    let cr = candidates
        .next()
        .ok_or("Geen hefschuifvak aan de onderzijde.")?;
    if candidates.next().is_some() || cr.opening_contour.is_some() {
        return Err("Kies één rechthoekig hefschuifvak onderaan.".into());
    }
    let cell = k
        .cells
        .get(cr.cell_index)
        .ok_or("Vleugelprofiel ontbreekt.")?;
    let depth = cell.sash_depth.ok_or("Stel de vleugeldiepte in.")?;
    if !(48.0..=180.).contains(&depth) || si && depth != 92. {
        return Err(format!(
            "Vleugeldiepte {depth} mm. SIEGENIA vereist 92 mm, overige modellen 48-180 mm."
        ));
    }
    let r = &cr.rect;
    let mid = r.x + r.width / 2.;
    let (slide, fixed, axis, bottom, source) = if let Some(d) = sill {
        let t = d.track.as_ref().unwrap();
        (
            t.sliding,
            t.fixed,
            t.axis,
            f.outer_height - t.crest - 29.,
            format!("{} {} / {}", d.supplier, d.article, t.source),
        )
    } else {
        let a = [r.x, mid];
        let b = [mid, r.x + r.width];
        let (s, v) = if left { (a, b) } else { (b, a) };
        (
            s,
            v,
            f.frame_depth - depth / 2.,
            lower - 4.,
            "Schema A / middenverdeling / zijspeling 3, boven en onder 4".into(),
        )
    };
    let fixed_axis = if let Some(gap) = order.clearance {
        if input.system != "gu" || sill.is_some() || !gap.is_finite() || gap < 1. {
            return Err("Vrije tussenruimte kan alleen bij GU zonder gekoppelde dorpel. Controleer het spoor.".into());
        }
        axis - depth - gap
    } else if si {
        axis - depth - 30.
    } else {
        depth / 2.
    };
    if fixed_axis < depth / 2.
        || axis + depth / 2. > f.frame_depth + 0.001
        || axis - fixed_axis < depth + 1.
    {
        return Err(format!("Twee vleugels van {depth} passen niet op deze sporen. Controleer kozijn- en vleugeldiepte."));
    }
    let leaf = |span: [f64; 2], end: f64| Rect2D {
        x: span[0] + 3.,
        y: r.y + 4.,
        width: span[1] - span[0] - 6.,
        height: end - r.y - 4.,
    };
    let moving = leaf(slide, bottom);
    let fixed = leaf(fixed, lower - 4.);
    let mut actual = input.clone();
    actual.fb = moving.width;
    actual.fh = moving.height;
    let mut h = calculate(&actual);
    if let Some(msg) = &h.issue {
        return Err(format!("FB {} / FH {}. {msg}", actual.fb, actual.fh));
    }
    let fit = |outer: &Rect2D| {
        crate::glazing_fit::glazing_fits(outer, f, Some(cell), cr.vulling.as_ref(), None)
            .0
            .ok_or("Ongeldige glas- of vleugelmaat.")
    };
    let a = fit(&moving)?;
    let b = fit(&fixed)?;
    let stile = a.day.x - moving.x;
    let spindle = if si { 45.5 } else { order.spindle };
    let height = h.gh + if si { 0. } else { order.datum };
    if a.day.width <= 0.
        || b.day.width <= 0.
        || a.day.height <= 0.
        || b.day.height <= 0.
        || !(16.0..=stile - 16.).contains(&spindle)
        || !(stile + 175.0..=moving.height - stile - 175.).contains(&height)
    {
        return Err("Greepas of frezing buiten de sluitstijl. Controleer de ordermaten.".into());
    }
    if input.system == "gu" {
        h.holds[1] = "GU boormal ontbreekt. Zonder ordermaat geen kastfrezing.".into();
        if let Some([w, l, d, dy]) = order.gu_slot {
            if !(1.0..depth - 4.).contains(&w)
                || l < w
                || d < spindle
                || d >= stile
                || height + dy - l / 2. < stile
                || height + dy + l / 2. > moving.height - stile
            {
                return Err("GU orderfrezing buiten de sluitstijl.".into());
            }
            h.holds[1] = "Kast uitsluitend uit orderinvoer. GU boormal ontbreekt.".into();
            h.pocket = Some([w, l, d, dy]);
            h.rows
                .push(format!("Orderkast {w} x {l} diep {d}, hart GH {dy:+}"));
        }
    }
    if si && stile <= 62. {
        return Err("Stijl moet breder zijn dan de kastfrezing van 62 mm.".into());
    }
    if ro {
        if cell.sash_profile.as_ref().is_none_or(|s| {
            !crate::glazing_fit::system_profile_pair_compatible(
                &f.material,
                &f.profile.id,
                f.profile_snapshot.as_ref(),
                &s.id,
                cell.sash_profile_snapshot.as_ref(),
            )
        }) {
            h.holds
                .push("Profielpaar niet bevestigd. Glas en bewerkingen niet vrijgeven.".into());
        }
        let reach = input.groove + 32. - input.packer;
        if reach >= stile || spindle - 9. >= reach || spindle + 9. <= input.groove {
            return Err("Roto greepboring bereikt de kast niet of kast raakt de dagkant.".into());
        }
        if let Some([width, deep]) = order.roller_slot {
            if width != 22. {
                return Err(
                    "Roto s20a1287-900 vereist 22 mm breed. Controleer oude invoer.".into(),
                );
            }
            if !(1.0..depth - 2.).contains(&width) || !(1.0..stile - 2.).contains(&deep) {
                return Err("Wagenfrezing buiten de onderregel.".into());
            }
            h.holds[1] =
                "Wagendiepte volgens orderinvoer. Controleer kamers en versterking.".into();
            h.rows
                .push(format!("Ordergroef wagens {width} breed x {deep} diep"));
        }
    }
    tooling::prepare(&mut h, stile, depth)?;
    // Schachermayer GU-934 H FD68 P1786/P1850, FERCO 05.1.7 & 05.1.20.
    // These are comparison dimensions, never adjustments to the order.
    if input.system == "gu" && (depth - 68.).abs() < 0.001 {
        let clearance = axis - fixed_axis - depth;
        if (clearance - 28.).abs() > 0.001 {
            h.tooling.hold.push(format!(
                "Profielcontrole GU-934 H 68 / P1786 of P1850: tussenruimte {clearance:.2} mm, referentie 28 mm. Controleer sporen."
            ));
        }
        if (1865.0..=2365.).contains(&moving.height) && (height - 1010.).abs() > 0.001 {
            h.tooling.hold.push(format!(
                "FERCO 05.1.7 / 6-30021-24: greephoogte {height:.2} mm, referentie 1010 mm. Controleer nulpunt en order."
            ));
        }
    }
    let handle_x = if left {
        moving.x + spindle
    } else {
        moving.x + moving.width - spindle
    };
    let side = if left { "L" } else { "R" };
    let prefix = if matches!(cr.vulling, Some(Vakvulling::Deur { .. })) {
        "D"
    } else {
        "R"
    };
    h.installed = Some(Installed {
        cell: cr.cell_index,
        left,
        handle_x,
        handle_y: bottom - height,
        spindle,
        height,
        moving,
        fixed,
        axis,
        fixed_axis,
        stile,
        depth,
        source,
        member: format!("{}-V{}-{side}-{prefix}S{side}", k.mark, cr.cell_index + 1),
    });
    let (first, second) = if left { (a, b) } else { (b, a) };
    cr.fit = Some(first);
    cr.second_fit = Some(second);
    cr.hardware_leaves.clear();
    Ok(h)
}

#[cfg(test)]
mod installed_tests {
    use super::*;
    use crate::{geometry::compute_2d_geometry, production::compute_production_data};
    fn sample() -> Kozijn {
        let mut k = Kozijn::new("Pui", "HS1", 3200., 2300.);
        k.cells[0].panel_type = PanelType::LiftSlide;
        k.frame.frame_depth = 214.;
        k.cells[0].sash_depth = Some(92.);
        k.cells[0].sash_width = Some(90.);
        k.frame.edges.resize_with(4, Default::default);
        k.frame.edges[3].hs_study = Some(Input {
            system: "si".into(),
            fb: 888.,
            fh: 1310.,
            packer: 5.,
            groove: 20.,
            mount: Some(Mount {
                clearance: None,
                jig: None,
                datum: 0.,
                spindle: 45.5,
                gu_slot: None,
                roller_slot: None,
            }),
        });
        k
    }
    #[test]
    fn gu_68_reference_does_not_move_the_order() {
        let mut k = sample();
        k.cells[0].sash_depth = Some(68.);
        let input = k.frame.edges[3].hs_study.as_mut().unwrap();
        input.system = "gu".into();
        input.mount.as_mut().unwrap().datum = 25.;
        k.frame.frame_depth = 170.;
        let h = compute_production_data(&k).hs_installation.unwrap();
        assert_eq!(h.installed.unwrap().height, 1005.);
        assert!(h.tooling.hold.iter().any(|s| s.contains("34.00 mm")));
        assert!(h.tooling.hold.iter().any(|s| s.contains("1005.00 mm")));
        k.frame.edges[3]
            .hs_study
            .as_mut()
            .unwrap()
            .mount
            .as_mut()
            .unwrap()
            .clearance = Some(28.);
        let preview = compute_production_data(&k).hs_installation.unwrap();
        assert_eq!(preview.installed.unwrap().fixed_axis, 40.);
        k.frame.edges[3]
            .hs_study
            .as_mut()
            .unwrap()
            .mount
            .as_mut()
            .unwrap()
            .clearance = Some(38.);
        assert!(compute_2d_geometry(&k).hs_study.unwrap().issue.is_some());
        k.frame.edges[3]
            .hs_study
            .as_mut()
            .unwrap()
            .mount
            .as_mut()
            .unwrap()
            .clearance = None;
        k.frame.frame_depth = 164.;
        k.frame.edges[3]
            .hs_study
            .as_mut()
            .unwrap()
            .mount
            .as_mut()
            .unwrap()
            .datum = 30.;
        let h = compute_production_data(&k).hs_installation.unwrap();
        assert!(!h.tooling.hold.iter().any(|s| s.contains("referentie ")));
        assert!(h.tooling.hold.iter().any(|s| s.contains("Geen ordermal")));
    }
    #[test]
    fn mirrored_cut_list_and_glass() {
        let mut k = sample();
        let mut sum = 0.;
        for left in [true, false] {
            k.frame.edges[3].slide_left = left;
            let p = compute_production_data(&k);
            let h = p.hs_installation.unwrap();
            assert!(h.issue.is_none(), "{:?}", h.issue);
            let m = h.installed.unwrap();
            assert_eq!(p.glass_list.len(), 2);
            assert!(p
                .cut_list
                .iter()
                .any(|c| c.piece_id == m.member && c.net_length_mm == m.moving.height));
            assert_eq!(
                p.hardware_list
                    .iter()
                    .filter(|v| v.piece_id.as_ref() == Some(&m.member))
                    .count(),
                1
            );
            assert_eq!(m.height, 1010.);
            assert_eq!(m.moving.width, h.input.fb);
            sum += m.handle_x;
        }
        assert_eq!(sum, 3200.);
    }
    #[test]
    fn profile_material_and_study_isolation() {
        let mut k = sample();
        k.frame.material = Material::Pvc;
        let h = compute_2d_geometry(&k).hs_study.unwrap();
        assert!(h.installed.is_none() && h.issue.is_some());
        k = sample();
        k.cells[0].sash_depth = Some(68.);
        assert!(compute_2d_geometry(&k).hs_study.unwrap().issue.is_some());
        k.frame.edges[3].hs_study.as_mut().unwrap().mount = None;
        let p = compute_production_data(&k);
        assert!(p.hs_installation.is_none());
        assert_eq!(p.glass_list.len(), 1);
    }
    #[test]
    fn gu_without_order_has_no_machining() {
        let mut k = sample();
        k.frame.edges[3].hs_study.as_mut().unwrap().system = "gu".into();
        let h = compute_2d_geometry(&k).hs_study.unwrap();
        assert!(h.installed.is_some() && h.holes.is_empty() && h.pocket.is_none());
    }
}
