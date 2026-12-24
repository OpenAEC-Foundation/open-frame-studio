//! Reuse the LOD300 writer in the coordinate system of an existing Revit map.
use super::{add_ring_solid, step_str, IfcWriter, Kozijn};

fn rgb(color: &str) -> Option<[f64; 3]> {
    let c = color.replace(' ', "").to_ascii_uppercase();
    let hex = match c.as_str() {
        "RAL6009" => "27352A",
        "RAL7016" => "383E42",
        "RAL3005" => "5E2028",
        "RAL9010" => "F1ECE1",
        other => other.strip_prefix('#')?,
    };
    if hex.len() != 6 {
        return None;
    }
    let n = u32::from_str_radix(hex, 16).ok()?;
    Some([16, 8, 0].map(|s| ((n >> s) & 255u32) as f64 / 255.))
}

pub(crate) fn return_body(
    k: &Kozijn,
    id: u32,
    next: &mut u32,
    origin: [f64; 3],
    records: &mut Vec<String>,
) -> Result<String, String> {
    let mut w = IfcWriter::new(&k.id);
    w.next_id = *next;
    let mut solids = Vec::new();
    let f = &k.frame;
    for p in crate::export::outline::carved_solids(k)? {
        let project = |path: &[[f64; 2]]| {
            path.iter()
                .map(|[x, y]| (origin[0] + x, origin[2] + f.outer_height - y))
                .collect::<Vec<_>>()
        };
        if !p.depth.is_finite()
            || p.depth <= 0.
            || !p.offset.is_finite()
            || p.path.len() < 3
            || p.path
                .iter()
                .chain(p.holes.iter().flatten())
                .flatten()
                .any(|v| !v.is_finite())
        {
            return Err("Ongeldige retourgeometrie".into());
        }
        let solid = add_ring_solid(
            &mut w,
            &project(&p.path),
            &p.holes.iter().map(|h| project(h)).collect::<Vec<_>>(),
            p.offset - origin[1],
            p.depth,
            p.role,
        );
        let glass = p.role == "Glazing";
        if let Some([r, g, b]) = if glass {
            Some([0.64, 0.82, 0.92])
        } else {
            rgb(&f.color_outside)
        } {
            let color = w.add_entity(&format!("IFCCOLOURRGB($,{r:.6},{g:.6},{b:.6})"));
            let shade = w.add_entity(&format!(
                "IFCSURFACESTYLESHADING({color},{})",
                if glass { "0.65" } else { "0." }
            ));
            let style = w.add_entity(&format!("IFCSURFACESTYLE($,.BOTH.,({shade}))"));
            w.add_entity(&format!("IFCSTYLEDITEM({solid},({style}),$)"));
        }
        solids.push(solid);
    }
    if solids.is_empty() {
        return Err("Geen retourgeometrie".into());
    }
    let mut props = Vec::new();
    for (name, value) in [
        ("Name", &k.name),
        ("ColorOutside", &f.color_outside),
        ("ColorInside", &f.color_inside),
        ("Profile", &f.profile.name),
    ] {
        props.push(w.add_entity(&format!(
            "IFCPROPERTYSINGLEVALUE('{name}',$,IFCTEXT('{}'),$)",
            step_str(value)
        )));
    }
    for (name, value) in [
        ("FrameWidth", f.frame_width),
        ("FrameDepth", f.frame_depth),
        ("OverallHeight", f.outer_height),
        ("OverallWidth", f.outer_width),
    ] {
        props.push(w.add_entity(&format!(
            "IFCPROPERTYSINGLEVALUE('{name}',$,IFCLENGTHMEASURE({value:.6}),$)"
        )));
    }
    let guid = || crate::ifc_guid::uuid_to_ifc_guid(&uuid::Uuid::new_v4());
    let ps = w.add_entity(&format!(
        "IFCPROPERTYSET('{}',$,'OFS_Retour',$,({}))",
        guid(),
        props.join(",")
    ));
    w.add_entity(&format!(
        "IFCRELDEFINESBYPROPERTIES('{}',$,$,$,(#{id}),{ps})",
        guid()
    ));
    *next = w.next_id;
    records.extend(w.entities);
    Ok(solids.join(","))
}
