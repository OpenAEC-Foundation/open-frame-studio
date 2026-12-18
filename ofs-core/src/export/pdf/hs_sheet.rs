use super::*;
use crate::hs_study::Study;
pub(super) fn append(doc: &mut PdfDocument, mark: &str, h: &Study) {
    let mut o = fill_rect_ops(14., 260., 392., 23., DEEP_FORGE);
    let blue = (0., 0.42, 0.6);
    let orange = (0.76, 0.3, 0.);
    let txt = |s: &str, x, y| text_ops(s, 11., x, y, font(), DEEP_FORGE);
    let head = |s: &str, x, y| text_ops(s, 12., x, y, font_bold(), blue);
    o.extend(text_ops(
        &format!("{mark}   /   {}   /   Beslagstudie", h.title),
        15.,
        20.,
        269.,
        font_bold(),
        WHITE_C,
    ));
    if let Some(m) = &h.installed {
        o.extend(text_ops("GEKOPPELD   /   lokale maten in mm   /   zie montageblad voor kozijncoordinaten   /   geen CNC-vrijgave",12.,20.,246.,font_bold(),orange));
        o.extend(txt(
            &format!(
                "{}    FB {:.1}    FH {:.1}    /    profiel {} x {}",
                m.member, m.moving.width, m.moving.height, m.stile, m.depth
            ),
            20.,
            235.,
        ));
    } else if h.input.mount.is_some() {
        o.extend(text_ops(
            "GEEN MONTAGE   /   controleer de koppeling",
            12.,
            20.,
            246.,
            font_bold(),
            orange,
        ));
    } else {
        o.extend(text_ops("LOS CONTROLEDETAIL   /   mm   /   geen koppeling aan dorpel, geen boormal of productievrijgave",12.,20.,246.,font_bold(),orange));
        o.extend(txt(&h.source, 20., 32.));
        o.extend(txt(
            &format!(
                "Ingevoerde vleugel    FB {}    FH {}    /    onafhankelijk van buitenwerkse maat",
                h.input.fb, h.input.fh
            ),
            20.,
            235.,
        ));
    }
    if let Some(issue) = &h.issue {
        o.extend(txt(issue, 20., 210.));
    } else {
        let gu = h.input.system == "gu";
        o.extend(head(
            if gu {
                "01    Aandrijving / productmaat"
            } else {
                "01    Greep / lokaal boorbeeld 1:2"
            },
            20.,
            219.,
        ));
        o.extend(head("02    Samenstelling en bewerkingen", 171., 219.));
        for (i, row) in h.rows.iter().enumerate() {
            o.extend(txt(row, 171., 205. - i as f32 * 9.));
        }
        o.extend(head("03    Openstaande controles", 171., 142.));
        for (i, row) in h.holds.iter().enumerate() {
            o.extend(text_ops(
                row,
                10.,
                171.,
                131. - i as f32 * 9.,
                font_bold(),
                orange,
            ));
        }
        let rect = |x, y, w, h| {
            let mut v = vec![];
            for (a, b, c, d) in [
                (x, y, x + w, y),
                (x + w, y, x + w, y + h),
                (x + w, y + h, x, y + h),
                (x, y + h, x, y),
            ] {
                v.extend(line_ops(a, b, c, d, blue, 0.85));
            }
            v
        };
        let x = 57.;
        let y = 148.;
        o.extend(line_ops(x, 93., x, 201., DEEP_FORGE, 0.35));
        o.extend(line_ops(20., y, 79., y, DEEP_FORGE, 0.35));
        if gu {
            o.extend(rect(x - 37.5, y - 50., 22., 100.));
            o.extend(rect(x - 5., y - 5., 10., 10.));
            o.extend(txt("Stift 10 x 10", 85., y + 4.));
            o.extend(txt("Principe / DM 37,5", 85., y - 6.));
            o.extend(txt("U-rail 22 x 22", 85., y - 18.));
        } else {
            for [dy, d] in &h.holes {
                let cy = y + *dy as f32 / 2.;
                let r = *d as f32 / 4.;
                let point = |i: f32| {
                    let a = i * std::f32::consts::TAU / 48.;
                    (x + r * a.cos(), cy + r * a.sin())
                };
                for i in 0..48 {
                    let (a, b) = point(i as f32);
                    let (c, d) = point(i as f32 + 1.);
                    o.extend(line_ops(a, b, c, d, blue, 0.8));
                }
                o.extend(line_ops(x + r + 1., cy, 80., cy, DEEP_FORGE, 0.35));
                o.extend(txt(
                    &format!("D{d}     GH {dy:+}     = {}", h.gh + dy),
                    85.,
                    cy - 1.,
                ));
            }
            if let Some([w, l, _, _]) = h.cup {
                let r = w as f32 / 4.;
                let a = l as f32 / 4. - r;
                for side in [-1., 1.] {
                    o.extend(line_ops(
                        x + side * r,
                        y - a,
                        x + side * r,
                        y + a,
                        orange,
                        0.6,
                    ));
                    let mut prev = (x + r, y + side * a);
                    for i in 1..=24 {
                        let t = i as f32 * std::f32::consts::PI / 24.;
                        let next = (x + r * t.cos(), y + side * (a + r * t.sin()));
                        o.extend(line_ops(prev.0, prev.1, next.0, next.1, orange, 0.6));
                        prev = next;
                    }
                }
                o.extend(text_ops(
                    "Oranje = buitenkom",
                    10.,
                    85.,
                    192.,
                    font(),
                    orange,
                ));
            }
        }
        o.extend(head(&format!("GH {} vanaf {}", h.gh, h.datum), 20., 83.));
        o.extend(txt("DM 37,5 vanaf beslagvlak", 20., 73.));
        if let Some([width, length, depth, _]) = h.pocket {
            let w = width as f32 * 0.5;
            let l = length as f32 * 0.5;
            o.extend(txt(
                if h.input.system != "si" {
                    "Kast / aanzicht 1:2"
                } else {
                    "Kast / freesslag 1:2 zonder uitloop"
                },
                20.,
                62.,
            ));
            if h.input.system != "si" {
                let r = w / 2.;
                for sign in [-1., 1.] {
                    let cx = if sign < 0. { 20. + r } else { 20. + l - r };
                    o.extend(line_ops(
                        20. + r,
                        50. + r * sign,
                        20. + l - r,
                        50. + r * sign,
                        blue,
                        0.8,
                    ));
                    let mut prev = (cx, 50. - r);
                    for i in 1..=24 {
                        let angle = std::f32::consts::PI * i as f32 / 24.;
                        let pt = (cx + sign * r * angle.sin(), 50. - r * angle.cos());
                        o.extend(line_ops(prev.0, prev.1, pt.0, pt.1, blue, 0.8));
                        prev = pt;
                    }
                }
            } else {
                o.extend(rect(20., 50. - w / 2., l, w));
            }
            o.extend(txt(
                &format!("{length} x {width}   /   diep {depth:.1}"),
                92.,
                62.,
            ));
        } else {
            o.extend(txt("Relatieve sluitpenafstanden 1:12,5", 20., 62.));
            o.extend(line_ops(20., 50., 136., 50., blue, 0.8));
            for dy in [0., 980., 1450.] {
                let x = 20. + dy / 12.5;
                o.extend(line_ops(x, 47., x, 53., orange, 1.3));
                o.extend(txt(&format!("{dy}"), x, 40.));
            }
        }
        o.extend(head(
            "04    Loopwerk / sluitzijde links in dit detail",
            171.,
            100.,
        ));
        let scale = 220. / h.input.fb as f32;
        o.extend(rect(171., 71., 220., 18.));
        if let Some([a, b, c]) = h.mills {
            for (start, len) in [(0., a), (a + c, b)] {
                o.extend(fill_rect_ops(
                    171. + start as f32 * scale,
                    71.,
                    len as f32 * scale,
                    5.,
                    blue,
                ));
            }
            o.extend(txt(
                &format!("Van sluitkant    {a}    /    vrij {c}    /    {b}    /    eindmaat 60"),
                171.,
                58.,
            ));
        } else {
            for x in [175., 349.] {
                o.extend(rect(x, 68., 38., 8.));
            }
            o.extend(txt(
                "Wagens schematisch / positie via leveranciersmal",
                171.,
                58.,
            ));
        }
    }
    o.extend(fill_rect_ops(14., 12., 392., 12., DEEP_FORGE));
    o.extend(text_ops(
        "Open Frame Studio    /    Hefschuifbeslag    /    referentieblad",
        10.,
        20.,
        16.,
        font_bold(),
        WHITE_C,
    ));
    doc.pages.push(PdfPage::new(Mm(A3_W), Mm(A3_H), o));
    if let Some(m) = &h.installed {
        elevation(doc, h, m);
        template(doc, h, m);
    }
}

fn elevation(doc: &mut PdfDocument, h: &Study, m: &crate::hs_study::Installed) {
    let mut o = fill_rect_ops(14., 260., 392., 23., DEEP_FORGE);
    let blue = (0., 0.42, 0.6);
    let orange = (0.76, 0.3, 0.);
    let txt = |s: &str, x, y| text_ops(s, 11., x, y, font(), DEEP_FORGE);
    let head = |s: &str, x, y| text_ops(s, 12., x, y, font_bold(), blue);
    let a = &m.moving;
    let b = &m.fixed;
    let side = if m.left { "links" } else { "rechts" };
    o.extend(text_ops(
        &format!("{}   /   Schuifdeel {side}   /   {}", m.member, h.title),
        15.,
        20.,
        269.,
        font_bold(),
        WHITE_C,
    ));
    o.extend(head("01    Buitenaanzicht / mm", 20., 244.));
    o.extend(head("02    Sluitstijl en greepas", 242., 244.));
    let x0 = a.x.min(b.x);
    let scale =
        (200. / ((a.x + a.width).max(b.x + b.width) - x0)).min(151. / a.height.max(b.height));
    let px = |x: f64| 20. + ((x - x0) * scale) as f32;
    let py = |y: f64| 219. - ((y - a.y) * scale) as f32;
    for (r, colour, label) in [(a, blue, "Schuif"), (b, DEEP_FORGE, "Vast")] {
        for v in [0., m.stile] {
            let x = px(r.x + v);
            let y = py(r.y + v);
            let u = px(r.x + r.width - v);
            let w = py(r.y + r.height - v);
            for (p, q, s, t) in [(x, y, u, y), (u, y, u, w), (u, w, x, w), (x, w, x, y)] {
                o.extend(line_ops(p, q, s, t, colour, 0.85));
            }
        }
        o.extend(txt(
            &format!("{label}  {:.1} x {:.1}", r.width, r.height),
            px(r.x),
            226.,
        ));
    }
    let x = px(m.handle_x);
    let y = py(m.handle_y);
    o.extend(line_ops(x - 4., y, x + 4., y, orange, 1.4));
    o.extend(line_ops(x, y - 4., x, y + 4., orange, 1.4));
    let sign = if m.left { 1. } else { -1. };
    let edge = if m.left { a.x } else { a.x + a.width };
    if let Some([l, r, c]) = h.mills {
        for (start, len) in [(0., l), (l + c, r)] {
            o.extend(line_ops(
                px(edge + sign * start),
                py(a.y + a.height),
                px(edge + sign * (start + len)),
                py(a.y + a.height),
                orange,
                2.,
            ));
        }
    }
    let mut notes = vec![
        format!(
            "Stijl {} x {}   /   sluitkant X {:.1}",
            m.stile, m.depth, edge
        ),
        format!("Vleugel linksboven   X {:.1}   Y {:.1}", a.x, a.y),
        format!(
            "Greepas X {:.1}   Y {:.1}   /   Z hart {:.1}",
            m.handle_x, m.handle_y, m.axis
        ),
        format!(
            "Uit sluitkant {:.1}   /   vanaf onderzijde {:.1}",
            m.spindle, m.height
        ),
        format!(
            "GH {}   /   referentie op {:.1} vanaf onderzijde",
            h.gh,
            m.height - h.gh
        ),
    ];
    if let Some([w, l, d, dy]) = h.pocket {
        notes.push(format!(
            "Kast {w} x {l}   /   hart Y {:.1}   /   diep {:.1}",
            m.handle_y - dy,
            d
        ));
        if h.mills.is_some() {
            notes.push(format!(
                "Vanaf groefbodem {}   /   totaal {:.1}",
                h.input.groove,
                h.input.groove + d
            ));
        }
    }
    if let Some([w, l, d, _]) = h.cup {
        notes.push(format!("Kom buiten {w} x {l}   /   diep {d}"));
    }
    for [dy, diam] in &h.holes {
        notes.push(format!(
            "Binnen D{diam}   /   Y {:.1}   /   vanaf voet {:.1}",
            m.handle_y - dy,
            m.height + dy
        ));
    }
    for (i, s) in notes.iter().enumerate() {
        o.extend(txt(s, 242., 229. - i as f32 * 9.));
    }
    o.extend(head("03    Onderregel / vanaf sluitkant", 242., 102.));
    if let Some([l, r, c]) = h.mills {
        o.extend(txt(
            &format!(
                "Voor 0 - {l:.1}    /    achter {:.1} - {:.1}",
                l + c,
                l + c + r
            ),
            242.,
            91.,
        ));
        let slot = h.input.mount.as_ref().and_then(|v| v.roller_slot);
        o.extend(txt(
            &slot.map_or(
                "Doorsnede ontbreekt. Alleen lengtematen.".into(),
                |[w, d]| format!("Ordermaat {w} breed, {d} diep op Z {:.1}", m.axis),
            ),
            242.,
            81.,
        ));
    } else {
        o.extend(txt("Geen wagenfrezing zonder leveranciersmal.", 242., 91.));
    }
    o.extend(txt(&m.source, 20., 53.));
    o.extend(txt("X vanaf kozijn links, Y vanaf kozijn boven, Z vanaf buiten. Oranje markeert de greepas en eventuele wagenzones.",20.,42.));
    o.extend(text_ops(
        "Controleer passing, mal en profieldoorsnede per order. Geen CNC-vrijgave.",
        12.,
        20.,
        25.,
        font_bold(),
        orange,
    ));
    doc.pages.push(PdfPage::new(Mm(A3_W), Mm(A3_H), o));
}

fn template(doc: &mut PdfDocument, h: &Study, m: &crate::hs_study::Installed) {
    let t = &h.tooling;
    let mut o = fill_rect_ops(14., 260., 392., 23., DEEP_FORGE);
    let blue = (0., 0.42, 0.6);
    let orange = (0.76, 0.3, 0.);
    let txt = |s: &str, x, y| text_ops(s, 10., x, y, font(), DEEP_FORGE);
    let head = |s: &str, x, y| text_ops(s, 12., x, y, font_bold(), blue);
    o.extend(text_ops(
        &format!("{}  /  Loopwagens en boormallen  /  {}", m.member, h.title),
        14.,
        20.,
        269.,
        font_bold(),
        WHITE_C,
    ));
    let jig = h.input.mount.as_ref().and_then(|v| v.jig.as_ref());
    let label = jig.map_or("Geen ordermal. Geen booropdracht.", |j| {
        j.reference.as_str()
    });
    o.extend(head(
        &format!(
            "01    Onderzijde schuifdeel   /   FB {:.1}   /   {label}",
            h.input.fb
        ),
        20.,
        245.,
    ));
    let scale = 370. / h.input.fb;
    let px = |x: f64| {
        if m.left {
            25. + (scale * x) as f32
        } else {
            395. - (scale * x) as f32
        }
    };
    let y = 207.;
    let zscale = 0.25;
    let r = (m.depth * zscale / 2.) as f32;
    for v in [-r, r] {
        o.extend(line_ops(25., y + v, 395., y + v, DEEP_FORGE, 0.6));
    }
    for v in [25., 395., px(m.stile), px(h.input.fb - m.stile)] {
        o.extend(line_ops(v, y - r, v, y + r, DEEP_FORGE, 0.6));
    }
    for [x, l, w, _] in &t.pockets {
        let x1 = px(*x);
        let x2 = px(x + l);
        let a = (w * zscale / 2.) as f32;
        o.extend(fill_rect_ops(
            x1.min(x2),
            y - a,
            (x2 - x1).abs(),
            2. * a,
            (0.77, 0.9, 0.94),
        ));
    }
    for (i, cut) in t.contours.iter().enumerate() {
        let p = &cut.points;
        for (a, b) in p.iter().zip(p.iter().cycle().skip(1)) {
            o.extend(line_ops(
                px(a[0]),
                y + (a[1] * zscale) as f32,
                px(b[0]),
                y + (b[1] * zscale) as f32,
                orange,
                0.8,
            ));
        }
        o.extend(text_ops(
            &format!("F{} / X {} / diep {}", i + 1, p[0][0], cut.depth),
            8.,
            25. + (i % 4) as f32 * 94.,
            191. - (i / 4) as f32 * 5.,
            font(),
            orange,
        ));
    }
    for (i, u) in t.axes.iter().enumerate() {
        o.extend(line_ops(
            px(*u),
            y - r - 2.,
            px(*u),
            y + r + 2.,
            if jig.is_some() { blue } else { orange },
            1.,
        ));
        o.extend(txt(&format!("A{}", i + 1), px(*u) - 2., y + r + 4.));
    }
    for [u, z, _, _] in &t.drills {
        let (a, b) = (px(*u), y + (z * zscale) as f32);
        o.extend(line_ops(a - 1., b, a + 1., b, DEEP_FORGE, 1.));
        o.extend(line_ops(a, b - 1., a, b + 1., DEEP_FORGE, 1.));
    }
    let from = if m.left { "links" } else { "rechts" };
    o.extend(txt(&format!("Schematisch / X vanaf sluitkant {from}, Z vanaf vleugelhart naar binnen, diepte vanaf onbewerkte onderkant / mm"),20.,178.));
    let list = |values: &[f64]| {
        values
            .iter()
            .map(|x| format!("{x:.1}"))
            .collect::<Vec<_>>()
            .join(" / ")
    };
    o.extend(head("02    Wagenassen en boringen", 20., 164.));
    let axes = if t.axes.is_empty() {
        "Geen bemate wielassen".into()
    } else if jig.is_some() {
        format!("Orderassen X   {}", list(&t.axes))
    } else {
        format!("Vectorreferentie X   {}   /   geen boormaat", list(&t.axes))
    };
    o.extend(txt(&axes, 20., 153.));
    if !t.review.is_empty() {
        o.extend(txt(
            &format!(
                "Verzinkingen, alleen ter vergelijking   {}",
                list(&t.review)
            ),
            20.,
            144.,
        ));
    }
    for (i, [x, l, w, d]) in t.pockets.iter().enumerate() {
        o.extend(txt(
            &format!(
                "Groef {}    X {x:.1} tot {:.1}    B {w}    diep {d}",
                i + 1,
                x + l
            ),
            20.,
            134. - 8. * i as f32,
        ));
    }
    for (i, [x, z, d, b]) in t.drills.iter().enumerate() {
        o.extend(txt(
            &format!("B{}    X {x}    Z {z}    D {d}    diep {b}", i + 1),
            20.,
            114. - 6. * i as f32,
        ));
    }
    o.extend(head("03    Mallen en sluitpunten", 211., 164.));
    for (i, s) in t.notes.iter().enumerate() {
        o.extend(txt(s, 211., 153. - 9. * i as f32));
    }
    o.extend(txt(&t.origin, 211., 99.));
    o.extend(txt(&format!("Hoogtes   {}", list(&t.locks)), 211., 90.));
    if !t.optional.is_empty() {
        o.extend(txt(
            &format!("Optioneel   {}", list(&t.optional)),
            211.,
            81.,
        ));
    }
    for (i, s) in t.hold.iter().enumerate() {
        o.extend(text_ops(
            s,
            10.,
            20.,
            46. - 7. * i as f32,
            font_bold(),
            orange,
        ));
    }
    o.extend(text_ops(
        "Controleblad / geen boormal op ware grootte / geen CNC-vrijgave",
        10.,
        20.,
        17.,
        font_bold(),
        DEEP_FORGE,
    ));
    doc.pages.push(PdfPage::new(Mm(A3_W), Mm(A3_H), o));
}
