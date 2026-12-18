//! Copy-on-write for uniquely mapped IFC4 doors/windows. Keep the existing
//! type relation, map, local placement, opening, context and presentation layer.
use super::*;
use std::io::Write;
type Map = HashMap<u32, StepEntity>;

fn get<'a>(m: &'a Map, id: u32, class: &str) -> Result<&'a StepEntity, String> {
    m.get(&id)
        .filter(|e| e.class == class)
        .ok_or_else(|| format!("Verwacht {class} bij #{id}"))
}
fn at(e: &StepEntity, index: usize) -> Result<&str, String> {
    e.attrs
        .get(index)
        .map(String::as_str)
        .ok_or_else(|| format!("Onvolledig record {}", e.class))
}
fn one(e: &StepEntity, i: usize) -> Result<u32, String> {
    let a = at(e, i)?;
    if let Some(id) = entity_ref(a) {
        return Ok(id);
    }
    match entity_refs(a).as_slice() {
        [id] => Ok(*id),
        _ => Err(format!("Eén verwijzing vereist in {}", e.class)),
    }
}
fn identity(m: &Map, e: &StepEntity, i: usize) -> Result<(), String> {
    if numeric_tuple(get(m, one(e, i)?, "IFCCARTESIANPOINT")?, 3)? != [0., 0., 0.] {
        return Err("Verschoven typegeometrie".into());
    }
    Ok(())
}
fn bounds(m: &Map, body: &StepEntity) -> Result<[[f64; 3]; 2], String> {
    let mut todo = entity_refs(at(body, 3)?);
    let mut visited = std::collections::HashSet::new();
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    while let Some(id) = todo.pop() {
        if !visited.insert(id) {
            continue;
        }
        let e = m.get(&id).ok_or("Onvolledige brongeometrie")?;
        match e.class.as_str() {
            "IFCFACETEDBREP" | "IFCFACEOUTERBOUND" | "IFCFACEBOUND" => todo.push(one(e, 0)?),
            "IFCCLOSEDSHELL" | "IFCFACE" | "IFCPOLYLOOP" => todo.extend(entity_refs(at(e, 0)?)),
            "IFCCARTESIANPOINT" => {
                for (j, v) in numeric_tuple(e, 3)?.into_iter().enumerate() {
                    lo[j] = lo[j].min(v);
                    hi[j] = hi[j].max(v)
                }
            }
            other => {
                return Err(format!(
                    "Onbekende geometrie {other}. Kies het originele Revit-Brep-bestand."
                ))
            }
        }
    }
    if (0..3).any(|i| lo[i] >= hi[i]) {
        return Err("Lege brongeometrie".into());
    }
    Ok([lo, hi])
}
fn patch(text: &str, frames: &[crate::kozijn::Kozijn]) -> Result<String, String> {
    check_header(text)?;
    if frames.is_empty() {
        return Err("Selecteer geïmporteerde kozijnen".into());
    }
    let map = parse_entities(text)?;
    if length_unit_to_mm(&map)? != 1. {
        return Err("Gebruik IFC in millimeters".into());
    }
    let rel = Relations::read(&map);
    let mut next = map
        .keys()
        .max()
        .copied()
        .filter(|v| *v < 1_000_000_000)
        .ok_or("STEP-bereik overschreden")?
        + 1;
    let mut records = vec![];
    let mut edits = HashMap::new();
    let mut uses = HashMap::<u32, usize>::new();
    let mut by_guid = HashMap::new();
    for (&id, e) in &map {
        if let Some(shape) = link(e, 6).filter(|r| {
            map.get(r)
                .is_some_and(|s| s.class == "IFCPRODUCTDEFINITIONSHAPE")
        }) {
            *uses.entry(shape).or_default() += 1;
        }
        match e.class.as_str() {
            "IFCSHAPEREPRESENTATION"
                if e.attrs
                    .get(2)
                    .is_some_and(|s| s == "'MappedRepresentation'") =>
            {
                for r in entity_refs(at(e, 3)?) {
                    *uses.entry(r).or_default() += 1
                }
            }
            "IFCDOOR" | "IFCWINDOW" => {
                if by_guid
                    .insert(attr_string(e, 0).ok_or("GlobalId ontbreekt")?, id)
                    .is_some()
                {
                    return Err("Dubbel GlobalId".into());
                }
            }
            "IFCMAPPEDITEM" | "IFCREPRESENTATIONMAP" => {
                let i = usize::from(e.class == "IFCREPRESENTATIONMAP");
                *uses.entry(one(e, i)?).or_default() += 1
            }
            "IFCPRODUCTDEFINITIONSHAPE" => {
                for r in entity_refs(at(e, 2)?) {
                    *uses.entry(r).or_default() += 1
                }
            }
            "IFCDOORTYPE" | "IFCWINDOWTYPE" => {
                for r in entity_refs(at(e, 6)?) {
                    *uses.entry(r).or_default() += 1
                }
            }
            _ => (),
        }
    }
    for k in frames {
        let guid = crate::ifc_guid::uuid_to_ifc_guid(&k.id);
        let id = by_guid.remove(&guid).ok_or_else(|| {
            format!(
                "{} ontbreekt in deze bron of is dubbel geselecteerd",
                k.mark
            )
        })?;
        let e = &map[&id];
        let src = world(e, &map, 1.).ok_or("Geen geldige bronplaatsing")?;
        let p = &k.placement;
        if [
            p.x - src.x,
            p.y - src.y,
            p.z - src.z,
            (p.orientation - src.orientation).to_radians().sin(),
            1. - (p.orientation - src.orientation).to_radians().cos(),
        ]
        .iter()
        .any(|d| !d.is_finite() || d.abs() > 0.0001)
        {
            return Err(format!("{} is verplaatst of gedraaid", k.mark));
        }
        let ty = *rel.types.get(&id).ok_or("Geen IFC-typekoppeling")?;
        let t = get(&map, ty, &format!("{}TYPE", e.class))?;
        let shape = get(&map, one(e, 6)?, "IFCPRODUCTDEFINITIONSHAPE")?;
        let rep = get(&map, one(shape, 2)?, "IFCSHAPEREPRESENTATION")?;
        let item = get(&map, one(rep, 3)?, "IFCMAPPEDITEM")?;
        let mid = one(item, 0)?;
        let mapping = get(&map, mid, "IFCREPRESENTATIONMAP")?;
        let bid = one(mapping, 1)?;
        let body = get(&map, bid, "IFCSHAPEREPRESENTATION")?;
        if one(t, 6)? != mid
            || uses.get(&mid) != Some(&2)
            || uses.get(&bid) != Some(&1)
            || uses.get(&one(e, 6)?) != Some(&1)
            || uses.get(&one(shape, 2)?) != Some(&1)
            || uses.get(&one(rep, 3)?) != Some(&1)
            || rel.types.values().filter(|&&v| v == ty).count() != 1
        {
            return Err(format!("{} heeft gedeelde of afwijkende typegeometrie. Maak in Revit eerst een uniek type.",k.mark));
        }
        let origin = get(&map, one(mapping, 0)?, "IFCAXIS2PLACEMENT3D")?;
        let tr = get(&map, one(item, 1)?, "IFCCARTESIANTRANSFORMATIONOPERATOR3D")?;
        identity(&map, origin, 0)?;
        identity(&map, tr, 2)?;
        if at(origin, 1)? != "$"
            || at(origin, 2)? != "$"
            || at(tr, 0)? != "$"
            || at(tr, 1)? != "$"
            || at(tr, 4)? != "$"
            || !(at(tr, 3)? == "$" || at(tr, 3)?.parse::<f64>() == Ok(1.))
        {
            return Err("Gedraaide of geschaalde geometrie".into());
        }
        if at(body, 1)? != "'Body'" || at(body, 2)? != "'Brep'" {
            return Err("Kies het oorspronkelijke IFC met Brep-typegeometrie".into());
        }
        if e.class == "IFCDOOR" {
            let hand =
                attr_string(t, 10).unwrap_or_else(|| t.attrs.get(10).cloned().unwrap_or_default());
            let leaf = k
                .cells
                .iter()
                .position(|c| c.panel_type == crate::kozijn::PanelType::Door)
                .ok_or("Deur ontbreekt")?;
            if hand.starts_with(".SINGLE_SWING_")
                && k.studio["cells"][leaf.to_string()]["hinge"].as_str()
                    != Some(if hand.ends_with("RIGHT.") {
                        "right"
                    } else {
                        "left"
                    })
            {
                return Err(format!("{} heeft een afwijkende draairichting", k.mark));
            }
        }
        let [lo, hi] = bounds(&map, body)?;
        let (w, h, d) = (
            k.frame.outer_width,
            k.frame.outer_height,
            k.frame.frame_depth,
        );
        if [w, h, d, k.frame.frame_width]
            .iter()
            .any(|v| !v.is_finite() || *v <= 0.)
            || w > hi[0] - lo[0] + 0.01
            || h > hi[2] - lo[2] + 0.01
        {
            return Err(format!(
                "{} past niet binnen het oorspronkelijke buitenwerk",
                k.mark
            ));
        }
        let start = [(lo[0] + hi[0] - w) / 2., (lo[1] + hi[1] + d) / 2., lo[2]];
        let items = crate::export::ifc::return_body(k, id, &mut next, start, &mut records)?;
        edits.insert(
            bid,
            format!(
                "#{bid}=IFCSHAPEREPRESENTATION({},'Body','SweptSolid',({items}));",
                at(body, 0)?
            ),
        );
        let mut attrs = e.attrs.clone();
        at(e, 9)?;
        attrs[8] = format!("{h:.6}");
        attrs[9] = format!("{w:.6}");
        edits.insert(id, format!("#{id}={}({});", e.class, attrs.join(",")));
    }
    let (data, end) = text.rsplit_once("ENDSEC;").ok_or("Geen einde IFC")?;
    if !end.trim().eq_ignore_ascii_case("END-ISO-10303-21;") {
        return Err("Ongeldig IFC-einde".into());
    }
    let mut output = String::with_capacity(text.len());
    for line in data.split_inclusive('\n') {
        if let Some(new) = line
            .trim_start()
            .strip_prefix('#')
            .and_then(|s| s.split_once('=')?.0.trim().parse::<u32>().ok())
            .and_then(|id| edits.remove(&id))
        {
            if !line.trim_end().ends_with(';') || line.matches(';').count() != 1 {
                return Err("Gebruik één STEP-record per regel".into());
            }
            output.push_str(&new);
            output.push('\n')
        } else {
            output.push_str(line)
        }
    }
    if !edits.is_empty() {
        return Err("Niet alle STEP-records gevonden".into());
    }
    output.push_str(&records.join("\n"));
    output.push_str("\nENDSEC;");
    output.push_str(end);
    Ok(output)
}
pub fn return_ifc_model(
    source: &str,
    dest: &str,
    frames: &[crate::kozijn::Kozijn],
) -> Result<(), String> {
    let text = std::fs::read_to_string(source).map_err(|e| e.to_string())?;
    let result = patch(&text, frames)?;
    let mut file = std::fs::File::create_new(dest)
        .map_err(|e| format!("Kies een nieuwe bestandsnaam. {e}"))?;
    if let Err(e) = file
        .write_all(result.as_bytes())
        .and_then(|_| file.sync_all())
    {
        drop(file);
        let _ = std::fs::remove_file(dest);
        return Err(e.to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kozijn::Kozijn;
    fn fixture() -> (String, Kozijn) {
        let k = Kozijn::new("Retour", "R01", 900., 1100.);
        let guid = crate::ifc_guid::uuid_to_ifc_guid(&k.id);
        let source = format!(
            "ISO-10303-21;
HEADER;
FILE_SCHEMA(('IFC4'));
ENDSEC;
DATA;
#1=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);
#2=IFCCARTESIANPOINT((0.,0.,0.));
#3=IFCAXIS2PLACEMENT3D(#2,$,$);
#4=IFCLOCALPLACEMENT($,#3);
#5=IFCWINDOW('{guid}',$,'Raam',$,$,#4,#6,'42',1200.,1000.,$,$,$);
#6=IFCPRODUCTDEFINITIONSHAPE($,$,(#7));
#7=IFCSHAPEREPRESENTATION(#30,'Body','MappedRepresentation',(#8));
#8=IFCMAPPEDITEM(#9,#10);
#9=IFCREPRESENTATIONMAP(#3,#11);
#10=IFCCARTESIANTRANSFORMATIONOPERATOR3D($,$,#2,1.,$);
#11=IFCSHAPEREPRESENTATION(#30,'Body','Brep',(#12));
#12=IFCFACETEDBREP(#13);
#13=IFCCLOSEDSHELL((#14));
#14=IFCFACE((#15));
#15=IFCFACEOUTERBOUND(#16,.T.);
#16=IFCPOLYLOOP((#2,#17,#18));
#17=IFCCARTESIANPOINT((1000.,114.,1200.));
#18=IFCCARTESIANPOINT((1000.,0.,0.));
#19=IFCWINDOWTYPE('type',$,'Familie',$,$,$,(#9),'77',$,$,$,$,$);
#20=IFCRELDEFINESBYTYPE('rel',$,$,$,(#5),#19);
ENDSEC;
END-ISO-10303-21;"
        );
        (source, k)
    }
    #[test]
    fn keeps_family_and_refuses_shared_geometry() {
        let (s, k) = fixture();
        let result = patch(&s, std::slice::from_ref(&k)).unwrap();
        for line in s
            .lines()
            .filter(|l| l.starts_with('#') && !l.starts_with("#5=") && !l.starts_with("#11="))
        {
            assert!(result.contains(line))
        }
        assert!(result.contains("1100.000000,900.000000"));
        assert!(result.contains("OFS_Retour"));
        let shared = s.replace("#8=IFC", "#21=IFCMAPPEDITEM(#9,#10);\n#8=IFC");
        assert!(patch(&shared, &[k]).unwrap_err().contains("gedeelde"));
    }
    #[test]
    fn rejects_moved_oversize_or_duplicate_selection() {
        let (s, mut k) = fixture();
        assert!(patch(&s, &[k.clone(), k.clone()]).is_err());
        k.placement.x = 10.;
        assert!(patch(&s, std::slice::from_ref(&k))
            .unwrap_err()
            .contains("verplaatst"));
        k.placement.x = 0.;
        k.frame.outer_width = 1050.;
        assert!(patch(&s, &[k]).unwrap_err().contains("past niet"));
    }
}
