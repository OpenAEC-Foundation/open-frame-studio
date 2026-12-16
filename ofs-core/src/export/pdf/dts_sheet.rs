use super::*;
use crate::dts::Assembly;

fn outline(ops: &mut Vec<Op>, p: &[[f64; 2]], project: impl Fn([f64; 2]) -> (f32, f32)) {
    for i in 0..p.len() {
        let (x, y) = project(p[i]);
        let (a, b) = project(p[(i + 1) % p.len()]);
        ops.extend(line_ops(x, y, a, b, DEEP_FORGE, 0.8));
    }
}
pub(super) fn append(doc: &mut PdfDocument, mark: &str, d: &Assembly) {
    if d.hardware.is_some() {
        hautau_pages(doc, mark, d);
        return;
    }
    let mut rows = vec![];
    for b in &d.blocks {
        let coords = b
            .axes
            .iter()
            .map(|[x, z]| format!("{x:.2} / {z}"))
            .collect::<Vec<_>>()
            .join(" en ");
        rows.push(format!(
            "{} B{}   X/Z  {}",
            b.article,
            b.width,
            if coords.is_empty() {
                "mal nodig"
            } else {
                &coords
            }
        ));
    }
    let count: usize = d.blocks.iter().map(|b| b.axes.len()).sum();
    for chunk in d.anchors.chunks(5) {
        rows.push(format!(
            "{} X    {}",
            if d.supplier == "BUVA IsoStone" {
                "Spouwlat"
            } else {
                "Anker"
            },
            chunk
                .iter()
                .map(|x| format!("{x:.2}"))
                .collect::<Vec<_>>()
                .join("   /   ")
        ));
    }
    if let Some(flow) = &d.drain {
        for chunk in flow.positions.chunks(5) {
            rows.push(format!(
                "Afvoer X    {}",
                chunk
                    .iter()
                    .map(|x| format!("{x:.2}"))
                    .collect::<Vec<_>>()
                    .join("   /   ")
            ));
        }
    }
    if let Some(e) = &d.issue {
        rows.push(e.clone());
    }
    let mut types = vec![];
    for b in &d.blocks {
        if !types
            .iter()
            .any(|c: &&crate::dts::Block| c.article == b.article && c.width == b.width)
        {
            types.push(b);
        }
    }
    for (page, chunk) in rows.chunks(11).enumerate() {
        let mut o = fill_rect_ops(14., 260., 392., 23., DEEP_FORGE);
        o.extend(text_ops(
            &format!(
                "{mark}    /    {}    /    {}      L = {} mm",
                d.supplier, d.article, d.length
            ),
            16.,
            21.,
            269.,
            font_bold(),
            WHITE_C,
        ));
        o.extend(text_ops(
            &format!("MONTAGE   {}   /   CONTROLEBLAD", page + 1),
            10.,
            330.,
            269.,
            font_bold(),
            AMBER,
        ));
        if let Some(issue) = &d.issue {
            o.extend(text_ops(
                "GEBLOKKEERD - basisprofiel getoond",
                14.,
                20.,
                235.,
                font_bold(),
                DEEP_FORGE,
            ));
            o.extend(text_ops(issue, 10., 20., 222., font(), DEEP_FORGE));
            doc.pages.push(PdfPage::new(Mm(A3_W), Mm(A3_H), o));
            return;
        }
        o.extend(text_ops(
            "01   Doorsnede   /   1:1",
            12.,
            20.,
            248.,
            font_bold(),
            DEEP_FORGE,
        ));
        let scale = if types.len() > 3 || d.depth > 114. {
            0.6
        } else {
            0.8
        };
        o.extend(text_ops(
            &format!("02   Neuten in bovenaanzicht   /   schaal {scale}:1    /    buiten onder"),
            12.,
            166.,
            248.,
            font_bold(),
            DEEP_FORGE,
        ));
        let origin = if d.depth > 114. { 10. } else { 24. };
        if !d.backing.is_empty() {
            outline(&mut o, &d.backing, |[h, z]| {
                (origin + z as f32, 160. + h as f32)
            });
        }
        outline(&mut o, &d.section, |[h, z]| {
            (origin + z as f32, 160. + h as f32)
        });
        for chamber in &d.chambers {
            outline(&mut o, chamber, |[h, z]| {
                (origin + z as f32, 160. + h as f32)
            });
        }
        let blue = (0., 0.46, 0.62);
        if let Some(f) = &d.drain {
            let rise = (f.diameter / 2. / f.angle.to_radians().cos()) as f32;
            for offset in [-rise, 0., rise] {
                o.extend(line_ops(
                    24.,
                    160. + f.outlet[0] as f32 + offset,
                    origin + f.inlet[1] as f32,
                    160. + f.inlet[0] as f32 + offset,
                    blue,
                    if offset == 0. { 0.4 } else { 1. },
                ));
            }
        } else {
            let [[h0, z0], [h1, z1]] = d.runoff;
            let h = 164. + h0 as f32;
            for (x, y) in [
                (origin + z1 as f32, 164. + h1 as f32),
                (origin + 8., h + 4.),
                (origin + 7., h - 3.),
            ] {
                o.extend(line_ops(x, y, origin + z0 as f32, h, blue, 1.));
            }
        }
        for &[_, z] in &d.blocks[0].axes {
            let x = origin + z as f32;
            o.extend(line_ops(x, 156., x, 236., AMBER, 0.6));
            o.extend(text_ops(
                &format!("Z {z}"),
                8.,
                x - 4.,
                237.,
                font(),
                DEEP_FORGE,
            ));
        }
        let front = origin
            - if d.article.starts_with("Premax") {
                2.
            } else {
                0.
            };
        let back = origin + d.depth as f32;
        o.extend(line_ops(front, 154., back, 154., DEEP_FORGE, 0.4));
        for x in [front, back] {
            o.extend(line_ops(x, 152., x, 156., DEEP_FORGE, 0.5));
        }
        o.extend(text_ops("Buiten", 8., front, 149., font(), DEEP_FORGE));
        o.extend(text_ops(
            &format!("{:.0}", back - front),
            9.,
            (front + back) / 2.,
            149.,
            font_bold(),
            DEEP_FORGE,
        ));
        o.extend(text_ops("Binnen", 8., back - 9., 149., font(), DEEP_FORGE));
        let section_height = d.section.iter().map(|p| p[0]).fold(0., f64::max);
        let top = 160. + section_height as f32;
        o.extend(line_ops(back + 4., 160., back + 4., top, DEEP_FORGE, 0.4));
        for y in [160., top] {
            o.extend(line_ops(back + 2., y, back + 6., y, DEEP_FORGE, 0.5));
        }
        o.extend(text_ops(
            &format!("{:.1}", section_height),
            8.,
            back + 5.,
            (top + 160.) / 2.,
            font_bold(),
            DEEP_FORGE,
        ));
        for (i, b) in types.iter().enumerate() {
            let cx = 166. + (i as f32 + 0.5) * 240. / types.len() as f32;
            let map = |[x, z]: [f64; 2]| {
                (
                    cx + (x - b.width / 2.) as f32 * scale,
                    146. + z as f32 * scale,
                )
            };
            outline(&mut o, &b.plan, map);
            if let Some(iso) = &d.isostone {
                for &z in &iso.auxiliary_z {
                    let (u, v) = map([b.width / 2., z]);
                    o.extend(line_ops(u - 4., v, u + 4., v, (0.8, 0.12, 0.07), 1.));
                }
            }
            for &[x, z] in &b.axes {
                let (cx, y) = map([x - b.x, z]);
                o.extend(line_ops(cx - 9., y, cx + 9., y, AMBER, 0.6));
                o.extend(line_ops(cx, y - 9., cx, y + 9., AMBER, 0.6));
                let Some(diameter) = (if d.supplier == "BUVA IsoStone" {
                    Some(12.)
                } else {
                    d.pilot
                }) else {
                    continue;
                };
                let ring: Vec<_> = (0..36)
                    .map(|i| {
                        let a = i as f64 * std::f64::consts::PI / 18.;
                        [
                            x - b.x + diameter / 2. * a.cos(),
                            z + diameter / 2. * a.sin(),
                        ]
                    })
                    .collect();
                outline(&mut o, &ring, map);
            }
            o.extend(text_ops(
                &format!("{}   /   {} mm", b.article, b.width),
                9.,
                cx - 14.,
                140.,
                font_bold(),
                DEEP_FORGE,
            ));
        }
        let sizes = if d.lift {
            format!(
                "HS / {} / diepte {} / overgang ter controle",
                d.track.as_ref().unwrap().direction,
                d.depth
            )
        } else if d.cad.is_some() {
            format!(
                "{}   /   {} kamers   /   buitenvlak H{:.2} tot H{:.2}",
                d.series,
                d.chambers.len(),
                d.runoff[0][0],
                d.runoff[1][0]
            )
        } else if let Some(f) = &d.drain {
            format!(
                "{}   /   goot Z{} H{}   /   diepte 114   /   hoogte {}",
                d.series, f.inlet[1], f.inlet[0], d.height
            )
        } else {
            "KVT BU67    |    H 38.2 / 50 / 67    |    10 graden".into()
        };
        o.extend(text_ops(&sizes, 9., 24., 140., font(), DEEP_FORGE));
        if let Some(cad) = &d.cad {
            o.extend(text_ops(
                &format!(
                    "{}   /   {} mm2   /   {}",
                    cad.source,
                    cad.area,
                    &cad.sha[..12]
                ),
                8.,
                24.,
                134.,
                font(),
                DEEP_FORGE,
            ));
        }
        if d.article.len() == 7 && d.article.ends_with('5') {
            o.extend(text_ops(
                "Loodsponning 52 x 14 vanaf Z 15",
                9.,
                24.,
                134.,
                font(),
                DEEP_FORGE,
            ));
        }
        o.extend(line_ops(14., 130., 406., 130., AMBER, 1.4));
        o.extend(text_ops(
            "03   Montageplan    /    X vanaf links, Z vanaf buiten, H vanaf onderzijde    /    mm",
            12.,
            20.,
            120.,
            font_bold(),
            DEEP_FORGE,
        ));
        let s = 374. / d.length as f32;
        o.extend(fill_rect_ops(22., 101., 374., 8., LIGHT_GRAY));
        for b in &d.blocks {
            o.extend(fill_rect_ops(
                22. + s * b.x as f32,
                101.,
                s * b.width as f32,
                8.,
                DEEP_FORGE,
            ));
        }
        for x in &d.anchors {
            let x = 22. + s * *x as f32;
            o.extend(line_ops(x, 99., x, 111., AMBER, 1.4));
        }
        if let Some(f) = &d.drain {
            for x in &f.positions {
                let x = 22. + s * *x as f32;
                o.extend(line_ops(x, 96., x, 104., blue, 1.4));
            }
        }
        for (i, line) in chunk.iter().enumerate() {
            o.extend(text_ops(
                line,
                9.,
                21.,
                90. - i as f32 * 5.7,
                font(),
                DEEP_FORGE,
            ));
        }
        let n = if count == 0 {
            "Aantal volgens mal".into()
        } else {
            count.to_string()
        };
        let mut notes = if d.supplier != "DTS" || d.lift {
            let mut list = vec![format!(
                "{n} x {}   /   {} neuten   /   hout H{}",
                d.fixing,
                d.blocks.len(),
                d.timber_start
            )];
            list.extend(d.instructions.clone());
            list.extend(d.release_holds.iter().map(|msg| format!("STOP   {msg}")));
            list
        } else {
            vec![
 format!("{} neuten met dichting    /    {n} x Torx 464440    /    {n} x plug 464441",d.blocks.len()),
 "Neut tot H 96, dichting 1, onderkant hout H 97. Maatvoering in gemonteerde toestand.".into(),
 "Boorassen h.o.h. 54 op hart stijl. Referentie hout D14 +/-0.1, minimaal 75 diep.".into(),
 if d.bores.is_empty(){"KVT BU67 - alleen assen. Verzinkingen opvragen bij leverancier.".into()}else{
 format!("Referentie D14. Dorpel D{} tot H {}. Neut D{} tot H {} vanaf onderzijde neut.",d.bores[0].diameter,d.bores[0].top,d.bores[2].diameter,d.bores[2].top)},
 "Referentie uit attest 20676/24, bijlagen 3 en 4. Controleer actuele mal en verzinkingen.".into(),
 format!("{} ankerposities (oranje) op 100 uit stijlen en maximaal 300 h.o.h.",d.anchors.len()),
 "Kies het ankertype en de bevestiging in de onderconstructie per project.".into(),
 ]
        };
        if d.supplier == "DTS" && !d.lift {
            notes.extend(d.release_holds.iter().map(|s| format!("STOP   {s}")));
        }
        if let Some(f) = &d.drain {
            notes.push(format!(
                "Blauw = afvoer D{} / {} graden, Z{} H{} naar Z0 H{:.1}.",
                f.diameter, f.angle, f.inlet[1], f.inlet[0], f.outlet[0]
            ));
            notes.push("Maatwerk, 30 uit sponningkant, max. 300 h.o.h. Controleer bijlage 2 en actuele mal.".into());
        } else if d.supplier == "DTS" && !d.lift {
            notes.push("Afvoer KVT BU67 en verzinkingen controleren met leverancier.".into());
        }
        for (i, line) in notes.iter().enumerate() {
            o.extend(text_ops(
                line,
                9.,
                200.,
                90. - i as f32 * 5.55,
                font(),
                DEEP_FORGE,
            ));
        }
        o.extend(fill_rect_ops(14., 13., 392., 13., DEEP_FORGE));
        o.extend(text_ops("Open Frame Studio    /    Controleer met actuele leverancierstekening en boormal voor productie. Geen CNC-vrijgave.",10.,21.,18.,font_bold(),WHITE_C));
        doc.pages.push(PdfPage::new(Mm(A3_W), Mm(A3_H), o));
    }
    fixing_page(doc, mark, d);
    track_page(doc, mark, d);
}

// Project both axes of the left block. On a staggered pattern this is an
// offset section, not a single saw cut. H values always refer to the base.
fn fixing_page(doc: &mut PdfDocument, mark: &str, d: &Assembly) {
    let mut o = fill_rect_ops(14., 260., 392., 23., DEEP_FORGE);
    let blue = (0., 0.43, 0.59);
    let gold = (0.76, 0.37, 0.02);
    let note = |s: &str, x, y| text_ops(s, 10., x, y, font(), DEEP_FORGE);
    let title = |s: &str, x, y| text_ops(s, 12., x, y, font_bold(), DEEP_FORGE);
    o.extend(text_ops(
        &format!(
            "{mark}    /    {}   {}    /    Stijlbevestiging",
            d.supplier, d.article
        ),
        16.,
        21.,
        269.,
        font_bold(),
        WHITE_C,
    ));
    o.extend(title(
        "01   Versprongen doorsnede linker stijl   /   1:1",
        20.,
        246.,
    ));
    let x = |z: f64| 34. - (d.depth - 114.).max(0.) as f32 * 0.68 + z as f32;
    let left_section = if d.slide_left || d.fixed_section.is_empty() {
        &d.section
    } else {
        &d.fixed_section
    };
    let y = |h: f64| 48. + h as f32;
    let start = d.timber_start;
    let seal = start - d.seal;
    o.extend(fill_rect_ops(
        x(0.),
        y(start),
        d.depth as f32,
        (177. - start) as f32,
        (0.95, 0.93, 0.88),
    ));
    o.extend(fill_rect_ops(
        x(0.),
        y(seal),
        d.depth as f32,
        d.seal as f32,
        DEEP_FORGE,
    ));
    for z in [0., d.depth] {
        let contact = left_section
            .iter()
            .zip(left_section.iter().cycle().skip(1))
            .filter_map(|(a, b)| {
                if a[1] == z {
                    Some(a[0])
                } else if (a[1] < z) != (b[1] < z) {
                    Some(a[0] + (z - a[1]) * (b[0] - a[0]) / (b[1] - a[1]))
                } else {
                    None
                }
            })
            .fold(0., f64::max);
        o.extend(line_ops(x(z), y(contact), x(z), y(177.), DEEP_FORGE, 0.7));
    }
    o.extend(line_ops(
        x(0.),
        y(177.),
        x(d.depth),
        y(177.),
        DEEP_FORGE,
        0.6,
    ));
    outline(&mut o, left_section, |[h, z]| (x(z), y(h)));
    if !d.backing.is_empty() {
        outline(&mut o, &d.backing, |[h, z]| (x(z), y(h)));
    }
    for chamber in &d.chambers {
        outline(&mut o, chamber, |[h, z]| (x(z), y(h)));
    }
    let iso = d.supplier == "BUVA IsoStone";
    for &[u, z] in &d.blocks[0].axes {
        o.extend(text_ops(
            &format!("X {u} / Z {z}"),
            9.,
            x(z) - 10.,
            231.,
            font_bold(),
            gold,
        ));
        o.extend(line_ops(x(z), y(-4.), x(z), y(179.), gold, 0.5));
        let rect = |o: &mut Vec<Op>, diam: f64, lo: f64, hi: f64, color| {
            let left = x(z - diam / 2.);
            let right = x(z + diam / 2.);
            for xx in [left, right] {
                o.extend(line_ops(xx, y(lo), xx, y(hi), color, 0.75));
            }
            for yy in [y(lo), y(hi)] {
                o.extend(line_ops(left, yy, right, yy, color, 0.6));
            }
        };
        if iso {
            rect(&mut o, 14., start, start + 70., blue);
            rect(&mut o, 13., start, start + 52., gold);
            let data = d.isostone.as_ref().unwrap();
            let seat = data.screw_seats[usize::from(z != d.depths[0])];
            for side in [-1., 1.] {
                let access = z + side * data.access_diameter / 2.;
                let base = if d.lift {
                    0.
                } else {
                    match (z == 30., side < 0.) {
                        (true, true) => 1.,
                        (true, false) => 0.95,
                        (false, true) => 0.,
                        (false, false) => 0.747,
                    }
                };
                o.extend(line_ops(
                    x(access),
                    y(base),
                    x(access),
                    y(if d.lift { 5. } else { 4. }),
                    blue,
                    0.75,
                ));
                let bore = z + side * data.neut_bore / 2.;
                let shell = std::slice::from_ref(&d.section);
                let contact = crate::dts::surface(shell, bore).unwrap_or(d.height);
                o.extend(line_ops(x(bore), y(contact), x(bore), y(seal), blue, 0.75));
                let edge = z + side * data.upper_bore / 2.;
                let Some(bottom) = crate::dts::surface(&d.chambers, edge) else {
                    continue;
                };
                let Some(top) = crate::dts::surface(shell, edge) else {
                    continue;
                };
                o.extend(line_ops(x(edge), y(bottom), x(edge), y(top), blue, 0.75));
            }
            rect(&mut o, 6., seat, seat + 100., gold);
            o.extend(line_ops(x(z - 7.), y(seat), x(z + 7.), y(seat), gold, 2.));
        } else if d.supplier == "DTS" && !d.lift {
            rect(&mut o, 14., start, start + 75., blue);
            if !d.bores.is_empty() {
                let contact = d
                    .section
                    .iter()
                    .zip(left_section.iter().cycle().skip(1))
                    .filter(|(a, b)| (a[1] < z) != (b[1] < z))
                    .map(|(a, b)| a[0] + (z - a[1]) * (b[0] - a[0]) / (b[1] - a[1]))
                    .fold(0., f64::max);
                let shoulder = d.bores[0].top;
                rect(&mut o, 25., 0., shoulder, blue);
                rect(&mut o, 14., shoulder, contact, blue);
                rect(&mut o, 20., contact, 76., blue);
                rect(&mut o, 14., 76., 96., blue);
            }
        } else if let Some(size) = d.pilot {
            o.extend(line_ops(
                x(z - size / 2.),
                y(start),
                x(z + size / 2.),
                y(start),
                blue,
                2.,
            ));
        }
    }
    for h in [
        0.,
        if d.slide_left || d.fixed_section.is_empty() {
            left_section.iter().map(|p| p[0]).fold(0., f64::max)
        } else {
            56.
        },
        start,
    ] {
        o.extend(line_ops(
            x(d.depth),
            y(h),
            x(d.depth) + 7.,
            y(h),
            DEEP_FORGE,
            0.5,
        ));
        o.extend(note(
            &format!("H {h}"),
            x(d.depth) + 8.,
            y(h) - 1.
                + if h == start && start - d.height < 6. {
                    4.
                } else {
                    0.
                },
        ));
    }
    o.extend(note("Buiten", 34., 34.));
    o.extend(note("Binnen", 136., 34.));
    o.extend(title("02   Controlepunten montage", 194., 246.));
    o.extend(text_ops(&d.fixing, 13., 194., 233., font_bold(), gold));
    o.extend(note(
        &format!(
            "{} met {} neuten. Hout vanaf H{}.",
            match d.blocks.iter().map(|b| b.axes.len()).sum::<usize>() {
                0 => "Aantal volgens boormal".to_string(),
                n => format!("{n} verbindingen"),
            },
            d.blocks.len(),
            start
        ),
        194.,
        222.,
    ));
    let lines: &[&str] = if iso {
        &[
            "Blauw is de houtboring, oranje de schroef en QuickConnect-plug.",
            "Plugkern D14 x 52, houtboring 70 diep. Controleer houtdichtheid.",
            "De schotelkopschroeven lopen vanuit de kamers omhoog.",
            if d.lift {
                "Onderwand D18,5 / bovenwand D8,5 / neut D12. Controleer 1399 D01."
            } else {
                "Onderwand D18,5 / bovenwand D8,5 / neut D12. Controleer 1353 D01."
            },
            "Sluit de uiteinden met PE35 en de tussenposities met stopdoppen.",
        ]
    } else if d.supplier == "Holonite" {
        &[
            &d.instructions[2],
            "Controleer het linker en rechter patroon per neut.",
            &d.instructions[0],
            if d.blocks[0].axes.is_empty() {
                "Geen assen ingetekend. Vraag de dieptespecifieke boormal op."
            } else {
                "Het model toont de bevestigingsassen zonder aangenomen boordiepte."
            },
            &d.instructions[1],
        ]
    } else if d.lift {
        &[
            "Oranje geeft de referentieassen op het DTS HS-blad aan.",
            "Controleer plug, schroef, dichting en houtboring met de leverancier.",
            "Geen boordiameters overgenomen uit een ander dorpelsysteem.",
        ]
    } else {
        &[
            "Oranje is de as. Blauw geeft de historische boorreferentie aan.",
            "Controleer D14 +/-0,1 in hout en minimaal 75 mm boordiepte.",
            "Neut tot H96. Gecomprimeerde dichting 1 mm.",
            "Controleer de boormal met de actuele uitvoeringsvariant.",
            "Bron voor de gaten is attest 20676/24, bijlagen 3 en 4.",
        ]
    };
    for (i, s) in lines.iter().enumerate() {
        o.extend(note(s, 194., 210. - i as f32 * 9.));
    }
    o.extend(line_ops(194., 160., 401., 160., AMBER, 1.3));
    o.extend(title("03   Afwatering en ondersteuning", 194., 147.));
    if let Some(flow) = &d.drain {
        let project = |[h, z]: [f64; 2]| (204. + z as f32, 60. + h as f32);
        outline(&mut o, &d.section, project);
        let (a, b) = project(flow.outlet);
        let (c, e) = project(flow.inlet);
        let off = (flow.diameter / 2. / flow.angle.to_radians().cos()) as f32;
        for v in [-off, off] {
            o.extend(line_ops(a, b + v, c, e + v, blue, 1.));
        }
        o.extend(line_ops(a, b, c, e, blue, 0.45));
        o.extend(line_ops(a, b, a + 8., b - 0.8, blue, 1.));
        o.extend(line_ops(a, b, a + 5., b + 6., blue, 1.));
        o.extend(note("Doorsnede tussen de neuten", 331., 124.));
        o.extend(note(
            &format!("D{} onder {} graden", flow.diameter, flow.angle),
            331.,
            114.,
        ));
        o.extend(note(
            &format!("Inlaat Z{} / H{}", flow.inlet[1], flow.inlet[0]),
            331.,
            104.,
        ));
        o.extend(note(
            &format!("Uitloop Z0 / H{:.1}", flow.outlet[0]),
            331.,
            94.,
        ));
        o.extend(note("Uitloop vrijhouden.", 331., 78.));
        o.extend(note(
            "Standaard maatwerk. Controleer de uitloop bij balkon of galerij afzonderlijk.",
            194.,
            40.,
        ));
    } else {
        let notes = if d.lift {
            [
                "Controleer de aansluiting op het vaste en schuivende deel afzonderlijk.",
                "Controleer rail, aanslag en ondersteuning met de beslagleverancier.",
                "Houd de afvoer vrij en controleer de fabrieksopeningen per order.",
            ]
        } else if iso {
            [
                "Vrije afvoer en beluchting voor en onder de dorpel behouden.",
                "Controleer waterdichting en fabrieksopeningen met de ordertekening.",
                "Spouwlatposities zijn geen maatvoering voor constructieve ankers.",
            ]
        } else if d.series.starts_with("KAI") {
            [
                "Controleer B3 9 x 8 voor Kegro Aquasafe.",
                "De fabrieksgaten ontbreken in de geraadpleegde CAD.",
                "Vraag de afwateringsmal op voor vrijgave.",
            ]
        } else if d.supplier == "Holonite" {
            [
                "De pijl op blad 2 volgt het buitenvlak van deze CAD-doorsnede.",
                "Laat de buitenrand vrij. Het profiel krijgt geen extra afvoerboring.",
                "Ondersteun op de stijlen en verdeel de overige beugels op maximaal 400 mm.",
            ]
        } else {
            [
                "Afschot buiten 10 graden. Controleer het afvoerpatroon voor KVT BU67.",
                "Geen BI-boring op het KVT-profiel overgenomen.",
                "Controleer de ankers en de aansluiting op de onderbouw.",
            ]
        };
        for (i, s) in notes.iter().enumerate() {
            o.extend(note(s, 194., 130. - i as f32 * 10.));
        }
        let section = |[h, z]: [f64; 2]| (202. + z as f32 / 2., 60. + h as f32 / 2.);
        outline(&mut o, &d.section, section);
        for hole in &d.chambers {
            outline(&mut o, hole, section);
        }
        if iso {
            o.extend(fill_rect_ops(217., 49., 42., 10., (0.94, 0.89, 0.80)));
            o.extend(line_ops(241., 49., 241., 67.5, gold, 1.3));
            o.extend(line_ops(239., 49., 243., 49., gold, 1.3));
            o.extend(title("Principe spouwlat", 277., 83.));
            o.extend(note("Schroeflengte = latdikte + 15 mm.", 277., 70.));
            o.extend(note(
                "Positie in diepte afstemmen op de aansluiting.",
                277.,
                59.,
            ));
            o.extend(note(
                "Controleer de rode asmarkeringen met BUVA.",
                277.,
                48.,
            ));
        } else {
            o.extend(line_ops(206., 58., 258., 58., blue, 2.));
            o.extend(line_ops(258., 58., 258., 36., blue, 2.));
            o.extend(line_ops(253., 45., 265., 45., gold, 1.5));
            o.extend(line_ops(253., 42., 253., 48., gold, 1.5));
            o.extend(title("Principe hoekbeugel", 277., 83.));
            o.extend(note(
                "Blauw is de ondersteuning onder het profiel.",
                277.,
                70.,
            ));
            o.extend(note(
                "Beugelmaat en verankering volgen uit de onderbouw.",
                277.,
                59.,
            ));
            if d.supplier == "Holonite" {
                o.extend(line_ops(214., 59., 245., 59., gold, 1.5));
                o.extend(note("Kitril tussen de beugel en de onderzijde.", 277., 48.));
            }
        }
    }
    o.extend(fill_rect_ops(14., 13., 392., 13., DEEP_FORGE));
    o.extend(text_ops("Open Frame Studio    /    Controleblad in mm    /    Controleer bevestiging, profieldetails en maatvoering met de leverancier.",10.,21.,18.,font_bold(),WHITE_C));
    doc.pages.push(PdfPage::new(Mm(A3_W), Mm(A3_H), o));
}

fn track_page(doc: &mut PdfDocument, mark: &str, d: &Assembly) {
    let Some(t) = &d.track else { return };
    let mut o = fill_rect_ops(14., 260., 392., 23., DEEP_FORGE);
    let blue = (0., 0.46, 0.62);
    let gold = (0.80, 0.34, 0.02);
    let label = |s: &str, x, y| text_ops(s, 10., x, y, font(), DEEP_FORGE);
    let title = |s: &str, x, y| text_ops(s, 12., x, y, font_bold(), DEEP_FORGE);
    o.extend(text_ops(
        &format!(
            "{mark}    /    {} {}    /    {}    /    buitenaanzicht",
            d.supplier, d.article, t.direction
        ),
        16.,
        21.,
        269.,
        font_bold(),
        WHITE_C,
    ));
    o.extend(title("01   Bovenaanzicht   /   buiten onder   /   X vanaf links   /   rail en loopwagens in oranje",21.,248.));
    let x = |v: f64| 24. + 372. * (v / d.length) as f32;
    let z = |v: f64| 185. + v as f32 * 0.32;
    for b in &d.blocks {
        outline(&mut o, &b.plan, |[u, v]| (x(b.x + u), z(v)));
    }
    for (s, name, h) in [(t.sliding, "SCHUIF", t.axis), (t.fixed, "VAST", 30.)] {
        let mid = (s[0] + s[1]) / 2.;
        o.extend(fill_rect_ops(
            x(s[0]),
            z(h) - 5.,
            x(s[1]) - x(s[0]),
            10.,
            (0.9, 0.92, 0.93),
        ));
        o.extend(title(name, x(mid) - 9., z(h) - 1.5));
    }
    o.extend(line_ops(
        x(t.span[0]),
        z(t.axis) + 6.,
        x(t.span[1]),
        z(t.axis) + 6.,
        gold,
        2.,
    ));
    for v in t.rollers {
        o.extend(fill_rect_ops(x(v) - 4., z(t.axis) + 4., 8., 4., gold));
    }
    o.extend(line_ops(
        x(d.split),
        182.,
        x(d.split),
        234.,
        DEEP_FORGE,
        0.6,
    ));
    o.extend(label(&format!("X {:.1}", d.split), x(d.split) + 2., 235.));
    o.extend(label(&format!("Rail X {:.1} tot {:.1}   /   Z {:.2}   /   top H {:.1}   /   {}   /   plan schematisch",t.span[0],t.span[1],t.axis,t.crest,t.source),22.,174.));
    for (i, (s, name)) in [
        (&d.section, "02   Schuifdeel   /   1:1"),
        (
            if d.fixed_section.is_empty() {
                &d.section
            } else {
                &d.fixed_section
            },
            "03   Vast deel   /   1:1",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let a = 24. + i as f32 * 192.;
        o.extend(title(name, a, 160.));
        let map = |[h, v]: [f64; 2]| (a + v as f32, 73. + h as f32);
        outline(&mut o, s, map);
        for c in &d.chambers {
            outline(&mut o, c, map);
        }
        let part = if i == 1 && !t.strip.is_empty() {
            &t.strip
        } else {
            &t.rail
        };
        for (p, q) in part.iter().zip(part.iter().cycle().skip(1)) {
            let (u, v) = map(*p);
            let (j, k) = map(*q);
            o.extend(line_ops(u, v, j, k, gold, 1.3));
        }
        if i == 0 || d.fixed_section.is_empty() {
            let [[h0, v0], [h1, v1]] = d.runoff;
            let (u, v) = map([h0 + 4., v0]);
            let (j, k) = map([h1 + 4., v1]);
            o.extend(line_ops(u, v, j, k, blue, 1.5));
            for r in [-1., 1.] {
                o.extend(line_ops(u, v, u + 5., v + r * 2., blue, 1.));
            }
            o.extend(label(
                &format!(
                    "Buiten   /   afschot H{h1:.2} naar H{h0:.2}   /   verval {:.2} mm",
                    h1 - h0
                ),
                a,
                65.,
            ));
        } else {
            o.extend(label(
                "Opstand H56   /   afvoer ter plaatse controleren",
                a,
                65.,
            ));
        }
    }
    // Separate longitudinal sketch to avoid confusing it with the 1:1 sections.
    let xw = 347.;
    let yw = 44.;
    o.extend(label("Loopwagen / principe", 323., 56.));
    o.extend(line_ops(313., 36., 386., 36., gold, 2.));
    o.extend(fill_rect_ops(318., 49., 60., 3., DEEP_FORGE));
    for r in [7.6, 2.] {
        let mut last = (xw + r, yw);
        for n in 1..=48 {
            let u = n as f32 * std::f32::consts::TAU / 48.;
            let next = (xw + r * u.cos(), yw + r * u.sin());
            o.extend(line_ops(last.0, last.1, next.0, next.1, DEEP_FORGE, 0.9));
            last = next;
        }
    }
    for dx in [-10., 10.] {
        o.extend(line_ops(xw + dx, 50., xw + dx, 42., DEEP_FORGE, 1.));
    }
    if d.isostone.is_some() {
        o.extend(line_ops(377., 36., 377., 26.5, gold, 1.4));
        o.extend(line_ops(374., 36., 380., 36., gold, 2.4));
        o.extend(label("15", 381., 30.));
    }
    for (i,line) in [t.fixing.as_str(),t.drainage.as_str(),if t.strip.is_empty(){"Loopwagens op kwartpunten zijn een indicatie. Controleer beslagset, draagvermogen en eindstops."}else{"Vast glas met DPS201R en vulstrip als alternatief voor vaste deur. Loopwagens op kwartpunten indicatief."}].iter().enumerate(){
 o.extend(label(line,22.,53.-i as f32*8.));
 }
    o.extend(fill_rect_ops(14., 13., 392., 13., DEEP_FORGE));
    o.extend(text_ops("Open Frame Studio    /    Controleblad HS    /    Rail, beslag en waterafvoer afstemmen op de order. Geen boormal of CNC-vrijgave.",10.,21.,18.,font_bold(),WHITE_C));
    doc.pages.push(PdfPage::new(Mm(A3_W), Mm(A3_H), o));
}

// 500436D has its own datums. Never emit the generic neut plan for an applied frame.
fn hautau_pages(doc: &mut PdfDocument, mark: &str, d: &Assembly) {
    let (Some(h), Some(t)) = (&d.hardware, &d.track) else {
        return;
    };
    let blue = (0., 0.42, 0.6);
    let orange = (0.79, 0.32, 0.);
    let page = |title: &str| {
        let mut o = fill_rect_ops(14., 260., 392., 23., DEEP_FORGE);
        o.extend(text_ops(
            &format!(
                "{mark}    /    HAUTAU ATRIUM HS330    /    {title}    /    {}",
                t.direction
            ),
            15.,
            20.,
            269.,
            font_bold(),
            WHITE_C,
        ));
        o.extend(fill_rect_ops(14., 13., 392., 13., DEEP_FORGE));
        o.extend(text_ops("Open Frame Studio    /    Hout 68-28   /   FS1   /   500436D schema A    /    Controle in mm. Geen boormal of productievrijgave.",10.,20.,18.,font_bold(),WHITE_C));
        o
    };
    let txt = |s: &str, x, y| text_ops(s, 10., x, y, font(), DEEP_FORGE);
    let head = |s: &str, x, y| text_ops(s, 12., x, y, font_bold(), DEEP_FORGE);
    let circle = |o: &mut Vec<Op>, x: f32, y: f32, r: f32| {
        let mut prev = (x + r, y);
        for j in 1..=48 {
            let u = j as f32 * std::f32::consts::TAU / 48.;
            let next = (x + r * u.cos(), y + r * u.sin());
            o.extend(line_ops(prev.0, prev.1, next.0, next.1, blue, 1.));
            prev = next;
        }
    };
    let mut o = page("Dorpel en loopwerk");
    o.extend(head("01    ThermoTop 2.1 / profielcontrole", 22., 245.));
    let map = |[v, z]: [f64; 2]| (32. + z as f32, 134. + v as f32);
    outline(&mut o, &d.section, map);
    for ring in d.chambers.iter().chain(&h.support) {
        outline(&mut o, ring, map);
    }
    for (p, q) in t.rail.iter().zip(t.rail.iter().cycle().skip(1)) {
        let (x, y) = map(*p);
        let (u, v) = map(*q);
        o.extend(line_ops(x, y, u, v, orange, 1.3));
    }
    for z in [116., 138.] {
        o.extend(line_ops(32. + z, 184., 32. + z, 241., DEEP_FORGE, 0.7));
    }
    o.extend(line_ops(148., 241., 170., 241., DEEP_FORGE, 0.7));
    o.extend(fill_rect_ops(154.5, 197., 9., 43.5, (0.77, 0.81, 0.83)));
    circle(&mut o, 159., 219., 3.);
    o.extend(txt(
        "H50 basis / H65 rail / H107 bovenzijde beslaggroef",
        22.,
        119.,
    ));
    o.extend(txt(
        "Vectorcontour uit blad 24, genormaliseerd. Alleen controle op doorsnede.",
        22.,
        109.,
    ));
    o.extend(head("02    Beslag en zaagmaten", 219., 245.));
    for (i, s) in h.items.iter().enumerate() {
        o.extend(txt(s, 219., 232. - i as f32 * 9.));
    }
    o.extend(txt(
        &format!(
            "Dorpel {} / vleugel {} x {} / GH {}",
            h.sill, h.fb, h.fh, h.gh
        ),
        219.,
        119.,
    ));
    o.extend(head("03    Loopwagens / principe, geen asmaat", 22., 95.));
    for x in [46., 108., 273., 335.] {
        circle(&mut o, x, 66., 11.);
        circle(&mut o, x, 66., 2.);
    }
    for x in [29., 256.] {
        o.extend(line_ops(x, 79., x + 96., 79., DEEP_FORGE, 3.));
    }
    o.extend(line_ops(125., 71., 256., 71., orange, 2.));
    o.extend(txt(&format!("Stang {} mm", h.rod), 170., 76.));
    o.extend(txt("Controleer beslagpositie, gewicht en rail. Greepwagen aan de sluitzijde. Koppeling volgens 500436D blad 17.",23.,38.));
    doc.pages.push(PdfPage::new(Mm(A3_W), Mm(A3_H), o));
    let mut o = page("Bediening en sluitpunten");
    o.extend(head("01    Greep en kast   1:1,5", 22., 244.));
    let anchor = if d.slide_left { 29. } else { 125. };
    let sign = if d.slide_left { 1. } else { -1. };
    let x = anchor + sign * 45.5 / 1.5;
    let y = 148.;
    for [v, diam] in &h.bore {
        circle(&mut o, x, y + (v - h.gh) as f32 / 1.5, *diam as f32 / 3.);
    }
    o.extend(line_ops(anchor, 36., anchor, 233., DEEP_FORGE, 1.));
    let mut prev = None;
    for i in 0..=97 {
        let a = (0.38_f32).acos() * ((if i > 48 { i - 1 } else { i }) as f32 / 48. - 1.);
        let pt = (
            anchor + sign * (100. * a.cos() - 38.) / 1.5,
            y + (100. * a.sin() + if i <= 48 { -70. } else { 30. }) / 1.5,
        );
        if pt.1 > 32. && pt.1 < 234. {
            if let Some((u, v)) = prev {
                o.extend(line_ops(u, v, pt.0, pt.1, orange, 0.8));
            }
            prev = Some(pt);
        }
    }
    for (delta, legend) in [(40., "D12   +40"), (0., "D20   GH"), (-40., "D12   -40")] {
        let at = y + delta / 1.5;
        let dest = if d.slide_left { 92. } else { 27. };
        o.extend(line_ops(
            x + sign * 7.,
            at,
            dest + if d.slide_left { -1. } else { 23. },
            at,
            blue,
            0.5,
        ));
        o.extend(txt(legend, dest, at - 1.));
    }
    o.extend(head("02    Kom buiten   1:1", 146., 244.));
    let ring = (0..=65)
        .map(|i| {
            let a = (if i > 32 { i - 1 } else { i }) as f64 * std::f64::consts::TAU / 64.;
            [
                173. + 13. * a.cos(),
                151. + 13. * a.sin() + if i <= 32 { 33. } else { -33. },
            ]
        })
        .collect::<Vec<_>>();
    outline(&mut o, &ring, |[u, v]| (u as f32, v as f32));
    o.extend(txt("26 x 92 / diepte 14", 148., 92.));
    o.extend(txt("Frees D20 / ring D27", 148., 83.));
    o.extend(head("03    Referenties", 223., 244.));
    let notes = vec![
        format!(
            "Vleugel {} x {} / gr. {} / binnenkruk 246227",
            h.fb, h.fh, h.size
        ),
        format!(
            "X {} vanaf links buiten / GH {} vanaf vleugelonderkant",
            h.handle_x, h.gh
        ),
        "Dornmaat vleugel 45,5 / kast 37,5. Controleer aanslag.".into(),
        "D12 op GH -40 en +40. D20 op GH. Controleer boordiepte.".into(),
        "Kastfrezing 22 breed, 62 diep. Frees minimaal D200.".into(),
        "Aanzet GH +30 tot GH -70. Oranje is het principe bij D200.".into(),
        "Binnenbediening zonder cilinder. Geen PZ-boring.".into(),
        format!("Sluitpennen D10 vanaf bovenkant LS23 op H {:?}", h.bolts),
        "Onderste pen voor kierstand. Overnemen met centerpunt.".into(),
        "Standaard met pennen, geen inviso-sluitplaat.".into(),
        "Controleer boring en vrijloop in stijl met werkelijke mal.".into(),
        "Bron 500436D, bladen 15-18, 22 en 25.".into(),
    ];
    for (i, s) in notes.iter().enumerate() {
        o.extend(txt(s, 223., 229. - i as f32 * 12.));
    }
    o.extend(txt(
        "Posities getekend in het buitenaanzicht. Controleer spiegeling op de werkbank.",
        221.,
        44.,
    ));
    doc.pages.push(PdfPage::new(Mm(A3_W), Mm(A3_H), o));
    let mut o = page("Afwatering / aparte referentie");
    o.extend(head("HAUTAU 500300 rev. 0    /    tweesporig opbouwprofiel    /    geen boringen in de basisdorpel",22.,244.));
    o.extend(txt(
        &format!(
            "Los proefstuk L {}. Verdeling over proeflengte, geen X-coordinaten voor de order.",
            h.build_up
        ),
        22.,
        230.,
    ));
    for (i, row) in h.drain_sample.iter().enumerate() {
        let y = 194. - i as f32 * 49.;
        o.extend(txt(
            if i == 0 {
                "1    Uitloop D8 / 20 vanaf einde"
            } else {
                "2    Goot D8 / 50 vanaf einde / Z24,5 vanaf buitenvlak"
            },
            22.,
            y + 17.,
        ));
        o.extend(line_ops(22., y, 393., y, DEEP_FORGE, 0.6));
        for v in row {
            let x = 22. + 371. * (*v / h.build_up) as f32;
            circle(&mut o, x, y, 2.);
            o.extend(txt(&format!("{v:.1}"), x - 5., y - 10.));
        }
    }
    for (i,s) in ["Hartafstand maximaal 400. Rij 3 uitsluitend in het buitengebied. D8 bij Z98,9 en eindafstand 10 volgens detail A-A.",
 "Controleer de markeergroeven en begrenzing van het buitengebied. Rij 3 heeft geen automatisch gatenpatroon.",
 "De proefrijen zijn niet gekoppeld aan een machinale bewerking. Verifieer de juiste opbouwvariant en het verval per order.",
 "500436D blad 5 toont per eindzijde zes bevestigingsgaten D7 volgens mal. Dit zijn geen afwateringsgaten."].iter().enumerate(){
 o.extend(txt(s,22.,111.-i as f32*12.));}
    o.extend(head(
        "STOP    /    Vrijgave vereist de originele orderdoorsnede en boormal.",
        22.,
        40.,
    ));
    doc.pages.push(PdfPage::new(Mm(A3_W), Mm(A3_H), o));
}
