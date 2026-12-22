//! An IFC mark owns one editable design and one or more immutable source references.
use crate::{
    import::ifc_import::IfcCandidate,
    kozijn::{Kozijn, Material, PanelType, Placement, Project, WoodType},
    profile::{ProfileRef, ProfileSnapshot},
    template::KozijnSjabloon,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Instance {
    pub id: Uuid,
    pub guid: String,
    pub tag: String,
    pub level: String,
    pub placement: Placement,
    pub origin: Placement,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub component_guids: Vec<String>,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Measure {
    pub width: f64,
    pub height: f64,
    pub depth: f64,
    pub layout: Option<crate::layout::VakNode>,
    pub orientation: Option<f64>,
    pub face: Option<f64>,
    pub offset: [f64; 3],
    pub columns: Vec<f64>,
    pub column_widths: Vec<f64>,
    pub component_ids: Vec<u32>,
    pub rows: Vec<f64>,
    pub panels: Vec<String>,
    pub signature: String,
    pub note: String,
    /// None: a rectangle.
    pub shape: Option<crate::kozijn::FrameShape>,
    /// The whole grid, instead of `columns` and `rows`.
    pub grid: Option<crate::kozijn::Grid>,
    /// One for each cell, or for each leaf of the layout.
    pub details: Vec<Option<CellDetail>>,
    pub colors: Option<FrameColours>,
    pub profiles: Option<FrameProfiles>,
}
/// The articles a frame is made of, as `openaec::frame::profiles` holds them.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FrameProfiles {
    pub frame: Option<ProfileRef>,
    pub top: Option<ProfileRef>,
    pub bottom: Option<ProfileRef>,
    pub left: Option<ProfileRef>,
    pub right: Option<ProfileRef>,
    pub sill: Option<ProfileRef>,
    /// Of members in another material than the frame.
    pub materials: std::collections::BTreeMap<String, String>,
    /// Of the mullions and the transoms, in their order.
    pub columns: Vec<Divider>,
    pub rows: Vec<Divider>,
    pub set: Option<ProfileRef>,
    pub dimensions: Option<ProfileSnapshot>,
    /// The section of the frame, which the file gives elsewhere.
    pub width: f64,
    pub depth: f64,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Divider {
    pub profile: Option<ProfileRef>,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Sash {
    pub profile: Option<ProfileRef>,
    pub top: Option<ProfileRef>,
    pub bottom: Option<ProfileRef>,
    pub width_mm: Option<f64>,
    pub depth_mm: Option<f64>,
    pub dimensions: Option<ProfileSnapshot>,
}
impl FrameProfiles {
    pub fn of(k: &Kozijn) -> Self {
        let f = &k.frame;
        let list = |lane: &[crate::kozijn::GridDivision]| if k.layout.is_some() { vec![] } else {
            lane.iter().skip(1).map(|d| Divider { profile: d.divider_profile.clone() }).collect()
        };
        Self {
            frame: Some(f.profile.clone()),
            top: f.top_profile.clone(),
            bottom: f.bottom_profile.clone(),
            left: f.left_profile.clone(),
            right: f.right_profile.clone(),
            sill: f.sill_profile.clone(),
            materials: [("top", f.top_material), ("bottom", f.bottom_material), ("left", f.left_material), ("right", f.right_material)]
                .into_iter().filter_map(|(side, m)| Some((side.to_string(), m?.label_nl().to_string()))).collect(),
            columns: list(&k.grid.columns),
            rows: list(&k.grid.rows),
            set: f.profile_set.as_ref().map(|s| ProfileRef { id: s.id.clone(), name: s.name.clone() }),
            dimensions: f.profile_snapshot.clone(),
            width: f.frame_width,
            depth: f.frame_depth,
        }
    }
}
/// Every article a frame refers to.
pub(crate) fn profile_ids(k: &Kozijn) -> std::collections::BTreeSet<String> {
    let f = &k.frame;
    let cells = k.cells.iter().flat_map(|c| [&c.sash_profile, &c.sash_top_profile, &c.sash_bottom_profile]);
    let dividers = k.grid.columns.iter().chain(&k.grid.rows).map(|d| &d.divider_profile);
    [&f.top_profile, &f.bottom_profile, &f.left_profile, &f.right_profile, &f.sill_profile].into_iter()
        .chain(cells).chain(dividers).flatten().chain([&f.profile]).map(|p| p.id.clone()).collect()
}
/// What a cell holds besides its kind: each part only where the source gives it.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CellDetail {
    pub glazing: Option<crate::kozijn::Glazing>,
    pub bead: Option<crate::glaslat::Glaslat>,
    pub bead_side: Option<String>,
    pub bars: Option<crate::roeden::Roeden>,
    pub hardware_set: Option<crate::hardware::HardwareSet>,
    pub hardware: Vec<crate::kozijn::Hardware>,
    pub hardware_shown: Option<bool>,
    pub colors: Option<Value>,
    pub is_escape: bool,
    /// None: the source does not say, the sash follows the frame.
    pub sash: Option<Sash>,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FrameColours {
    pub inside: Option<String>,
    pub outside: Option<String>,
    /// Of parts with a colour of their own.
    pub parts: Option<Value>,
}
pub fn instances(k: &Kozijn) -> Result<Vec<Instance>, String> {
    let Some(raw) = k.studio.get("ifcInstances") else {
        return Ok(vec![]);
    };
    let a: Vec<Instance> = serde_json::from_value(raw.clone()).map_err(|e| e.to_string())?;
    if a.is_empty()
        || a[0].id != k.id
        || a.iter()
            .any(|i| crate::ifc_guid::uuid_to_ifc_guid(&i.id) != i.guid)
    {
        return Err("Ongeldige IFC-merkkoppeling".into());
    }
    Ok(a)
}
pub fn count(k: &Kozijn) -> usize {
    k.studio["ifcInstances"]
        .as_array()
        .map_or(1, |a| a.len().max(1))
}
pub fn expand(frames: &[Kozijn]) -> Result<Vec<Kozijn>, String> {
    let mut out = vec![];
    for k in frames {
        let a = instances(k)?;
        if a.is_empty() {
            out.push(k.clone());
            continue;
        }
        for i in a {
            let mut copy = k.at_instance(i.id, i.placement.clone());
            copy.studio["ifcInstances"] = json!([i]);
            out.push(copy)
        }
    }
    Ok(out)
}
pub fn detach(p: &mut Project, id: Uuid, which: Uuid, mark: &str) -> Result<Uuid, String> {
    let mark = mark.trim();
    if mark.is_empty() || p.kozijnen.iter().any(|k| k.mark.eq_ignore_ascii_case(mark)) {
        return Err("Kies een nieuw, uniek merk".into());
    }
    let k = p
        .kozijnen
        .iter_mut()
        .find(|k| k.id == id)
        .ok_or("Merk ontbreekt")?;
    let mut list = instances(k)?;
    if list.len() < 2 {
        return Err("Laatste exemplaar kan niet worden losgekoppeld".into());
    }
    let i = list.remove(
        list.iter()
            .position(|v| v.id == which)
            .ok_or("Exemplaar ontbreekt")?,
    );
    let mut n = k.at_instance(i.id, i.placement.clone());
    n.mark = mark.to_owned();
    n.studio["ifcInstances"] = json!([i]);
    *k = k.at_instance(list[0].id, list[0].placement.clone());
    k.studio["ifcInstances"] = json!(list);
    p.kozijnen.push(n);
    Ok(which)
}
fn build(c: &IfcCandidate, order: i8, m: &Measure, sets: &[KozijnSjabloon]) -> Result<(Kozijn, Instance), String> {
    let mut source = c.clone();
    let measured = m.width > 0. && m.height > 0.;
    if measured {
        // a frame of our own fits its grid to a tenth of a millimetre
        let size = |v: f64| if m.profiles.is_some() { (v * 10.).round() / 10. } else { v.round() };
        source.width = Some(size(m.width));
        source.height = Some(size(m.height));
    }
    let mut k = source.to_kozijn(order)?;
    let origin = k.placement.clone();
    let mut note = m.note.clone();
    match &m.profiles {
        Some(p) => set_profiles(&mut k, &c.material, p, sets, &mut note),
        None => set_material(&mut k, &c.material, &mut note),
    }
    let exact = m.profiles.as_ref().map(|p| (p.width, p.depth));
    if measured {
        let [x, mut y, z] = m.offset;
        // the size given in whole millimetres may differ a little
        let depth = exact.map(|(_, d)| d).filter(|d| (d - m.depth).abs() <= 0.5).unwrap_or(m.depth.round());
        if exact.is_some() {
            y += depth - m.depth;
        }
        k.placement.orientation = m.orientation.unwrap_or(origin.orientation);
        if let Some(face) = exact.map(|(w, _)| w).or(m.face.filter(|v| (20.0..=140.).contains(v)).map(f64::round)) {
            k.frame.frame_width = face;
            k.fit_grid_to_frame();
        }
        let (s, co) = k.placement.orientation.to_radians().sin_cos();
        k.placement.x += co * x - s * y;
        k.placement.y += s * x + co * y;
        k.placement.z += z;
        if (30.0..=500.).contains(&m.depth) {
            k.frame.frame_depth = depth
        }
    }
    if let Some(shape) = &m.shape {
        k.frame.shape = shape.clone();
    }
    if m.rows.len() > 20 || m.columns.len() > 20 {
        return Err("Te veel vakken".into());
    }
    for (horizontal, bars) in [(false, &m.columns), (true, &m.rows)] {
        for &pos in bars {
            k.add_divider_in_elevation(horizontal, pos)
        }
    }
    if k.cells.len() != (m.rows.len() + 1) * (m.columns.len() + 1) {
        return Err(format!("{}: controleer vakmaten", c.tag));
    }
    if let Some(grid) = &m.grid {
        let count = grid.columns.len() * grid.rows.len();
        if !(1..=441).contains(&count) || grid.columns.iter().chain(&grid.rows).any(|d| !(d.size.is_finite() && d.size > 0.)) {
            return Err(format!("{}: controleer vakmaten", c.tag));
        }
        let first = k.cells[0].clone();
        k.grid = grid.clone();
        let given = m.profiles.as_ref();
        for (lane, given) in [(&mut k.grid.columns, given.map(|p| &p.columns)), (&mut k.grid.rows, given.map(|p| &p.rows))] {
            for (i, d) in lane.iter_mut().skip(1).enumerate() {
                d.divider_profile = given.and_then(|g| g.get(i)).map_or_else(|| Some(k.frame.profile.clone()), |g| g.profile.clone());
            }
        }
        k.cells = vec![first; count];
    }
    if !m.column_widths.is_empty() {
        if m.column_widths.len()!=m.columns.len() {
            return Err("Aantal stijlen klopt niet".into());
        }
        let mut start = k.frame.frame_width;
        for (index, (&center, &width)) in m.columns.iter().zip(&m.column_widths).enumerate() {
            let span = center - width / 2. - start;
            if !(20.0..=200.).contains(&width) || !span.is_finite() || span <= 0. {
                return Err("Ongeldige stijlbreedte of vakmaat".into());
            }
            k.grid.columns[index].size = span;
            k.grid.columns[index+1].divider_width = Some(width);
            start = center + width / 2.;
        }
        let span = k.frame.outer_width - k.frame.frame_width - start;
        if span <= 0. { return Err("Onvoldoende ruimte naast de stijl".into()); }
        k.grid.columns.last_mut().unwrap().size = span;
    }
    if !m.panels.is_empty() {
        if k.cells.len() != m.panels.len() {
            return Err("Vakverdeling is gewijzigd".into());
        }
        k.studio["cells"] = json!({});
        for (j, (cell, code)) in k.cells.iter_mut().zip(&m.panels).enumerate() {
            let t = match code.split(':').next().unwrap_or("") {
                "door" => PanelType::Door,
                "turn" => PanelType::Turn,
                "turn_tilt" => PanelType::TurnTilt,
                "tilt" => PanelType::Tilt,
                "sliding" => PanelType::Sliding,
                "panel" => PanelType::Panel,
                "ventilation" => PanelType::Ventilation,
                "top_hung" => PanelType::TopHung,
                "bottom_hung" => PanelType::BottomHung,
                "lift_slide" => PanelType::LiftSlide,
                "pivot" => PanelType::Pivot,
                _ => PanelType::FixedGlass,
            };
            let direction = if code.ends_with(":outward") {
                Some(crate::kozijn::OpeningDirection::Outward)
            } else if code.ends_with(":inward") {
                Some(crate::kozijn::OpeningDirection::Inward)
            } else { cell.opening_direction };
            cell.change_panel_opening(t, direction, &k.frame);
            if let Some(side) = code
                .split(':')
                .nth(1)
                .filter(|v| matches!(*v, "left" | "right"))
            {
                k.studio["cells"][j.to_string()] = json!({"hinge":side});
            }
        }
    }
    k.recovered_from_ifc = true;
    k.layout = m.layout.clone();
    set_details(&mut k, m).map_err(|e| format!("{}: {e}", if c.tag.is_empty() { &c.name } else { &c.tag }))?;
    k.studio["ifcReview"] = json!(note);
    let i = Instance {
        id: k.id,
        guid: c.guid.clone(),
        tag: c.tag.clone(),
        level: c.level.clone(),
        placement: k.placement.clone(),
        origin,
        component_guids: Vec::new(),
    };
    Ok((k, i))
}
fn material_named(name: &str) -> Option<Material> {
    [WoodType::Meranti, WoodType::Accoya, WoodType::Vuren, WoodType::Eiken].map(Material::Wood).into_iter()
        .chain([Material::Aluminum, Material::Pvc, Material::WoodAluminum]).find(|m| m.label_nl() == name)
}
fn remark(note: &mut String, text: &str) {
    if !note.is_empty() {
        *note += " · ";
    }
    *note += text;
}
/// The timber an OFS file names. Other materials need their profiles, which
/// older files lack.
fn set_material(k: &mut Kozijn, name: &str, note: &mut String) {
    match material_named(name) {
        Some(wood @ Material::Wood(_)) => k.frame.material = wood,
        Some(other) => remark(note, &format!("Materiaal in het bestand is {}: kies de profielset", other.label_nl())),
        None => {}
    }
}
fn set_profiles(k: &mut Kozijn, material: &str, p: &FrameProfiles, sets: &[KozijnSjabloon], note: &mut String) {
    let Some((material, frame)) = material_named(material).zip(p.frame.clone()) else {
        return remark(note, "Profielen niet overgenomen");
    };
    let f = &mut k.frame;
    if std::mem::replace(&mut f.material, material) != material && !matches!(material, Material::Wood(_)) {
        // the corners of the new material, as when it is chosen on the screen
        f.corner_joints = vec![Default::default(); 4];
        f.joints_configured = false;
    }
    f.profile = frame;
    f.profile_snapshot = p.dimensions.clone();
    (f.top_profile, f.bottom_profile, f.left_profile, f.right_profile, f.sill_profile) =
        (p.top.clone(), p.bottom.clone(), p.left.clone(), p.right.clone(), p.sill.clone());
    let of = |side: &str| p.materials.get(side).and_then(|name| material_named(name));
    (f.top_material, f.bottom_material, f.left_material, f.right_material) = (of("top"), of("bottom"), of("left"), of("right"));
    if let Some(set) = &p.set {
        f.profile_set = crate::template::builtin_sjablonen().into_iter().chain(sets.iter().cloned()).find(|s| s.id == set.id);
        if f.profile_set.is_none() {
            remark(note, &format!("Profielset {} staat niet in dit project; de profielen zelf zijn overgenomen", set.name));
        }
    }
}
/// The sections of the user's own that the added frames refer to. One the
/// project already has or uses in another form stays as it is.
pub(crate) fn adopt_profiles(p: &mut Project, added: std::ops::Range<usize>, library: &[crate::profile::ProfileDefinition]) {
    for own in library {
        let users: Vec<usize> = added.clone().filter(|i| profile_ids(&p.kozijnen[*i]).contains(&own.id)).collect();
        if users.is_empty() {
            continue;
        }
        let held = p.custom_profiles.iter().find(|q| q.id == own.id);
        if held.is_some_and(|q| json!(q) == json!(own)) {
            continue;
        }
        if held.is_none() && !p.kozijnen[..added.start].iter().any(|k| profile_ids(k).contains(&own.id)) {
            p.set_custom_profile(own.clone());
            continue;
        }
        for i in users {
            let k = &mut p.kozijnen[i];
            let mut note = k.studio["ifcReview"].as_str().unwrap_or_default().to_string();
            remark(&mut note, &format!("Profiel {} heeft in dit project een andere doorsnede dan in het bestand; die van het project geldt", own.name));
            k.studio["ifcReview"] = json!(note);
        }
    }
    p.refresh_member_profiles();
}
fn set_details(k: &mut Kozijn, m: &Measure) -> Result<(), String> {
    use crate::layout::Vakvulling as V;
    if let Some(c) = &m.colors {
        for (to, from) in [(&mut k.frame.color_inside, &c.inside), (&mut k.frame.color_outside, &c.outside)] {
            if let Some(colour) = from.as_ref().filter(|c| !c.is_empty() && c.len() <= 40) {
                *to = colour.clone();
            }
        }
        if let Some(parts) = &c.parts {
            k.studio["colors"] = parts.clone();
        }
    }
    if m.details.is_empty() {
        return Ok(());
    }
    if let Some(tree) = &mut k.layout {
        let mut leaves = tree.leaves_mut();
        if leaves.len() != m.details.len() {
            return Err("Vakverdeling is gewijzigd".into());
        }
        for (leaf, d) in leaves.iter_mut().zip(&m.details) {
            let Some(d) = d else { continue };
            match leaf {
                V::Glas { glaslat, roeden } => (*glaslat, *roeden) = (d.bead_side.clone(), d.bars.clone()),
                V::Raam { glaslat, roeden, hardware, .. } | V::Deur { glaslat, roeden, hardware, .. } =>
                    (*glaslat, *roeden, *hardware) = (d.bead_side.clone(), d.bars.clone(), d.hardware_shown),
                _ => {}
            }
        }
        k.cells = tree.leaves().iter().map(|v| v.to_cell(None, &k.frame)).collect();
    }
    if k.cells.len() != m.details.len() {
        return Err("Vakverdeling is gewijzigd".into());
    }
    for (j, (cell, d)) in k.cells.iter_mut().zip(&m.details).enumerate() {
        let Some(d) = d else { continue };
        if let Some(bars) = &d.bars {
            bars.check()?;
        }
        if let Some(glass) = &d.glazing {
            cell.glazing = glass.clone();
        }
        cell.glaslat = d.bead.clone();
        cell.roeden = d.bars.clone();
        cell.hardware_set = d.hardware_set.clone();
        cell.hardware = d.hardware.clone();
        cell.is_escape = d.is_escape;
        if let (Some(s), true) = (&d.sash, cell.panel_type.is_operable()) {
            (cell.sash_profile, cell.sash_top_profile, cell.sash_bottom_profile) = (s.profile.clone(), s.top.clone(), s.bottom.clone());
            (cell.sash_width, cell.sash_depth) = (s.width_mm, s.depth_mm);
            cell.sash_profile_snapshot = s.dimensions.clone();
        }
        if let Some(colours) = &d.colors {
            k.studio["cells"][j.to_string()]["colors"] = colours.clone();
        }
    }
    Ok(())
}
pub fn import(
    p: &mut Project,
    candidates: &[IfcCandidate],
    selection: &[(String, i8)],
    measures: &std::collections::HashMap<String, Measure>,
    path: &str,
) -> Result<Uuid, String> {
    let mut seen = std::collections::HashSet::new();
    for k in &p.kozijnen {
        seen.insert(k.id);
        for i in instances(k)? {
            seen.insert(i.id);
        }
    }
    let mut groups = Vec::<(Value, Kozijn, Vec<Instance>)>::new();
    // A selected assembly owns its nested windows and doors, even if a
    // client submitted the individual rows before the assembly.
    let selected: std::collections::HashSet<_> = selection.iter().map(|(g,_)| g).collect();
    let included: std::collections::HashSet<_> = candidates.iter()
        .filter(|c| selected.contains(&c.guid) && measures.contains_key(&c.guid))
        .flat_map(|c| c.children.iter().chain(&measures[&c.guid].component_ids).copied()).collect();
    for (guid, order) in selection {
        let c = candidates
            .iter()
            .find(|c| &c.guid == guid)
            .ok_or("Selectie ontbreekt in IFC")?;
        if included.contains(&c.express_id) { continue; }
        let m = measures.get(guid).cloned().unwrap_or_default();
        let (k, mut i) = build(c, *order, &m, &p.custom_sjablonen)?;
        // Persist stable identities for un-nested leaves, not file-specific line numbers.
        i.component_guids = candidates.iter()
            .filter(|child| m.component_ids.contains(&child.express_id) && !child.guid.is_empty())
            .map(|child| child.guid.clone())
            .collect();
        if !seen.insert(k.id) {
            return Err("Dubbel GlobalId in project".into());
        }
        let key = json!([
            c.kind,
            c.type_name,
            c.material,
            c.interior,
            c.operation,
            k.frame.outer_width,
            k.frame.outer_height,
            m.depth,
            m.columns,
            m.rows,
            m.panels,
            m.signature,
            if *order != 0 { Some(&c.layers) } else { None },
            order
        ]);
        if !m.signature.is_empty() {
            if let Some(g) = groups.iter_mut().find(|g| g.0 == key) {
                g.2.push(i);
                continue;
            }
        }
        groups.push((key, k, vec![i]))
    }
    let first = groups.first().ok_or("Geen selectie")?.1.id;
    for (_, mut k, list) in groups {
        if list.len() > 1 && !k.name.is_empty() {
            k.name = k.name.trim_end_matches(&format!(":{}", k.mark)).to_owned()
        }
        k.studio["ifcSource"] = json!(path);
        k.studio["ifcInstances"] = json!(list);
        p.add_new_kozijn(k);
    }
    Ok(first)
}

#[test]
fn import_edit_and_split_preserve_references() {
    let mut p = Project::new("Test", "P");
    let mut rows = vec![];
    let mut sel = vec![];
    let mut measures = std::collections::HashMap::new();
    for (index, side) in ["left", "left", "right"].iter().enumerate() {
        let guid = crate::ifc_guid::uuid_to_ifc_guid(&Uuid::from_u128(0x1234+index as u128));
        let c = IfcCandidate {
            express_id: index as u32 + 1,
            children: vec![],
            guid: guid.clone(),
            name: "Deur".into(),
            kind: "Deur".into(),
            tag: format!("D{index}"),
            type_name: "D".into(),
            operation: String::new(),
            material: String::new(),
            interior: true,
            level: String::new(),
            width: Some(1000.),
            height: Some(2510.),
            layers: vec![],
            placement: Some(Placement {
                x: 1300. * index as f64,
                z: -130.,
                ..Default::default()
            }),
        };
        rows.push(c);
        sel.push((guid.clone(), 0));
        measures.insert(
            guid,
            Measure {
                signature: "a".into(),
                width: 988.1,
                height: 2379.9,
                panels: vec![format!("door:{side}")],
                offset: [0., 0., 130.],
                ..Default::default()
            },
        );
    }
    let first = import(&mut p, &rows, &sel, &measures, "test.ifc").unwrap();
    assert_eq!(p.kozijnen.len(), 2);
    assert_eq!(count(&p.kozijnen[0]), 2);
    assert_eq!(p.kozijnen[0].frame.outer_height, 2380.);
    p.kozijnen[0].frame.color_outside = "RAL6009".into();
    assert!(detach(&mut p, first, first, "D2").is_err());
    detach(&mut p, first, first, "Solo").unwrap();
    let mut out = expand(&p.kozijnen).unwrap();
    out.sort_by_key(|k| k.placement.x as i32);
    assert_eq!(out.len(), 3);
    let mut parts = std::collections::HashSet::new();
    for k in &out {
        for i in 0..10 { assert!(parts.insert(k.legacy_part_id(i))); }
    }
    for (k, c) in out.iter().zip(&rows) {
        assert_eq!(crate::ifc_guid::uuid_to_ifc_guid(&k.id), c.guid);
        assert_eq!(k.placement.z, 0.);
    }
    assert_eq!(out[0].mark, "Solo");
    assert_eq!(out[1].frame.color_outside, "RAL6009");
    assert!(import(&mut p, &rows, &sel, &measures, "test.ifc").is_err());
}

#[cfg(test)]
mod quantities {
    use crate::kozijn::{Kozijn, Project};

    #[test]
    fn a_mark_with_more_positions_counts_for_all_of_them_in_every_project_list() {
        let project = |positions: usize, marks: usize| {
            let mut p = Project::new("Aantallen", "A1");
            for i in 0..marks {
                let mut k = Kozijn::new("Kozijn", &format!("K{i}"), 1200., 1500.);
                k.add_column(500.);
                if positions > 1 {
                    k.studio["ifcInstances"] = serde_json::Value::Array(vec![serde_json::json!({}); positions]);
                }
                p.kozijnen.push(k);
            }
            p
        };
        // one mark three times is the same building as three marks once
        let (one, three) = (project(3, 1), project(1, 3));
        let close = |a: f64, b: f64, what: &str| assert!((a - b).abs() < 0.05, "{what}: {a} / {b}");
        let bought = |p: &Project| crate::procurement::generate_purchase_proposals(p).iter().map(|c| c.total_excl_btw).sum::<f64>();
        close(bought(&one), bought(&three), "inkoop");
        let hours = |p: &Project| crate::planning::generate_production_plan(p, 8., 2).total_hours;
        close(hours(&one), hours(&three), "planning");
        let loss = |p: &Project| crate::energy::calculate_project_energy(p, &[], 1.65).total_transmission_loss;
        close(loss(&one), loss(&three), "warmteverlies");
        let mass = |p: &Project| crate::circularity::calculate_project_circularity(p).total_mass_kg;
        close(mass(&one), mass(&three), "massa");
        let bars = |p: &Project| crate::optimization::optimize_frame_cuts(&p.kozijnen, 6000.).total_bars_used;
        assert_eq!(bars(&one), bars(&three));
        let cost = |p: &Project| crate::calculation::estimate_project(p, &Default::default()).iter().map(|(e, n)| e.total_cost * *n as f64).sum::<f64>();
        close(cost(&one), cost(&three), "calculatie");
        let made = crate::production::compute_production_total(&one.kozijnen[0]);
        let single = crate::production::compute_production_data(&one.kozijnen[0]);
        assert_eq!((made.frame_count, single.frame_count), (3, 1));
        assert_eq!(made.cut_list[0].quantity, 3 * single.cut_list[0].quantity);
        assert_eq!(made.glass_list[0].quantity, 3 * single.glass_list[0].quantity);
    }
}
