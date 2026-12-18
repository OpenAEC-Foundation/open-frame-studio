// IFC4 editable references. Never infer a missing origin or a missing pane size.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IfcCandidate {
    #[serde(default)]
    pub express_id: u32,
    #[serde(default)]
    pub children: Vec<u32>,
    #[serde(default)]
    pub operation: String,
    #[serde(default)]
    pub interior: bool,
    pub guid: String,
    pub name: String,
    pub tag: String,
    pub kind: String,
    pub type_name: String,
    pub level: String,
    pub material: String,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub placement: Option<crate::kozijn::Placement>,
    pub layers: Vec<(String, f64)>,
}
#[derive(Default)]
struct Relations {
    children: HashMap<u32, Vec<u32>>,
    openings: HashMap<u32, u32>,
    walls: HashMap<u32, u32>,
    types: HashMap<u32, u32>,
    levels: HashMap<u32, u32>,
    materials: HashMap<u32, u32>,
}
fn link(e: &StepEntity, i: usize) -> Option<u32> {
    e.attrs.get(i).and_then(|s| entity_ref(s))
}
fn world(
    e: &StepEntity,
    map: &HashMap<u32, StepEntity>,
    scale: f64,
) -> Option<crate::kozijn::Placement> {
    let mut id = link(e, 5)?;
    let mut p = crate::kozijn::Placement::default();
    for _ in 0..64 {
        let local = map.get(&id).filter(|e| e.class == "IFCLOCALPLACEMENT")?;
        let a = axis_placement(local, map, scale).ok()?;
        let (s, c) = a.orientation.to_radians().sin_cos();
        (p.x, p.y) = (a.x + c * p.x - s * p.y, a.y + s * p.x + c * p.y);
        p.z += a.z;
        p.orientation += a.orientation;
        if local.attrs.first()?.as_str() == "$" {
            return [p.x, p.y, p.z, p.orientation]
                .iter()
                .all(|n| n.is_finite())
                .then_some(p);
        }
        id = link(local, 0)?;
    }
    None
}
impl Relations {
    // Revit may nest a sash assembly between the frame and the glazing.
    fn descendants(&self, root: u32) -> Vec<u32> {
        let mut seen = std::collections::HashSet::from([root]);
        let mut pending = vec![root];
        let mut result = Vec::new();
        while let Some(parent) = pending.pop() {
            if let Some(children) = self.children.get(&parent) {
                for &id in children {
                    if seen.insert(id) {
                        pending.push(id);
                        result.push(id);
                    }
                }
            }
        }
        result
    }

    fn read(map: &HashMap<u32, StepEntity>) -> Self {
        let mut r = Self::default();
        let mut ids = map.keys().copied().collect::<Vec<_>>();
        ids.sort_unstable();
        for id in ids {
            let e = &map[&id];
            if e.attrs.len() < 6 {
                continue;
            }
            let dest = match e.class.as_str() {
                "IFCRELAGGREGATES" | "IFCRELNESTS" => {
                    if let Some(parent) = link(e, 4) {
                        r.children
                            .entry(parent)
                            .or_default()
                            .extend(entity_refs(&e.attrs[5]));
                    }
                    continue;
                }
                "IFCRELFILLSELEMENT" | "IFCRELVOIDSELEMENT" => {
                    if let (Some(a), Some(b)) = (link(e, 4), link(e, 5)) {
                        if e.class == "IFCRELFILLSELEMENT" {
                            r.openings.insert(b, a);
                        } else {
                            r.walls.insert(b, a);
                        }
                    }
                    continue;
                }
                "IFCRELDEFINESBYTYPE" => &mut r.types,
                "IFCRELCONTAINEDINSPATIALSTRUCTURE" => &mut r.levels,
                "IFCRELASSOCIATESMATERIAL" => &mut r.materials,
                _ => continue,
            };
            if let Some(target) = link(e, 5) {
                for obj in entity_refs(&e.attrs[4]) {
                    dest.insert(obj, target);
                }
            }
        }
        r
    }
    fn candidate(
        &self,
        id: u32,
        map: &HashMap<u32, StepEntity>,
        scale: f64,
        door: bool,
    ) -> IfcCandidate {
        let e = &map[&id];
        let typ = self.types.get(&id);
        let wall = self.openings.get(&id).and_then(|o| self.walls.get(o));
        let material = |key: &u32| {
            self.materials
                .get(key)
                .or_else(|| self.types.get(key).and_then(|i| self.materials.get(i)))
                .and_then(|i| map.get(i))
        };
        let mut pos = world(e, map, scale);
        if let Some(p) = &mut pos {
            p.wall_id = wall
                .and_then(|i| map.get(i))
                .and_then(|w| attr_string(w, 0));
        }
        let mut layers = Vec::new();
        if let Some(m) = wall.and_then(material) {
            let set = if m.class == "IFCMATERIALLAYERSETUSAGE" {
                link(m, 0).and_then(|i| map.get(&i))
            } else {
                Some(m)
            };
            if let Some(list) = set
                .filter(|s| s.class == "IFCMATERIALLAYERSET")
                .and_then(|s| s.attrs.first())
            {
                for i in entity_refs(list) {
                    let Some(layer) = map.get(&i).filter(|l| l.class == "IFCMATERIALLAYER") else {
                        layers.clear();
                        break;
                    };
                    let Some(d) = attr_length(layer, 1, scale) else {
                        layers.clear();
                        break;
                    };
                    let name = link(layer, 0)
                        .and_then(|j| map.get(&j))
                        .and_then(|m| attr_string(m, 0))
                        .or_else(|| attr_string(layer, 3))
                        .unwrap_or_default();
                    layers.push((name, d));
                }
            }
        }
        IfcCandidate {
            express_id: id,
            children: self.descendants(id),
            operation: e
                .attrs
                .get(11)
                .filter(|s| s.starts_with('.'))
                .or_else(|| {
                    typ.and_then(|id| map.get(id))
                        .and_then(|ty| ty.attrs.get(10))
                })
                .map(|s| s.trim_matches('.').to_string())
                .unwrap_or_default(),
            interior: false,
            guid: attr_string(e, 0).unwrap_or_default(),
            name: attr_string(e, 2).unwrap_or_default(),
            tag: attr_string(e, 7).unwrap_or_default(),
            kind: if door { "Deur" } else { "Raam" }.into(),
            type_name: typ
                .and_then(|i| map.get(i))
                .and_then(|t| attr_string(t, 2))
                .or_else(|| attr_string(e, 4))
                .unwrap_or_default(),
            level: self
                .levels
                .get(&id)
                .or_else(|| wall.and_then(|w| self.levels.get(w)))
                .and_then(|i| map.get(i))
                .and_then(|l| attr_string(l, 2))
                .unwrap_or_default(),
            material: material(&id)
                .filter(|m| m.class == "IFCMATERIAL")
                .and_then(|m| attr_string(m, 0))
                .unwrap_or_default(),
            width: attr_length(e, 9, scale).map(f64::round),
            height: attr_length(e, 8, scale).map(f64::round),
            placement: pos,
            layers,
        }
    }
}
impl IfcCandidate {
    pub fn to_kozijn(&self, wall_order: i8) -> Result<crate::kozijn::Kozijn, String> {
        let id = crate::ifc_guid::ifc_guid_to_uuid(&self.guid).ok_or("Ongeldig GlobalId")?;
        if crate::ifc_guid::uuid_to_ifc_guid(&id) != self.guid {
            return Err("Niet-canoniek IFC GlobalId".into());
        }
        let (w, h) = (
            self.width.ok_or("Breedte ontbreekt")?,
            self.height.ok_or("Hoogte ontbreekt")?,
        );
        if !(200.0..=12000.).contains(&w) || !(200.0..=12000.).contains(&h) {
            return Err("Buiten maatbereik 200–12000 mm".into());
        }
        let mut k = crate::kozijn::Kozijn::new(
            if self.name.is_empty() {
                &self.kind
            } else {
                &self.name
            },
            if self.tag.is_empty() {
                "K01"
            } else {
                &self.tag
            },
            w,
            h,
        );
        k.id = id;
        k.placement = self
            .placement
            .clone()
            .ok_or("Geen rechtopstaande IFC-plaatsing")?;
        k.interior = self.interior;
        k.studio = serde_json::json!({"ifcLevel":self.level,"ifcOperation":self.operation});
        if self.kind == "Deur" {
            if let Some(side) = match self.operation.as_str() {
                "SINGLE_SWING_LEFT" => Some("left"),
                "SINGLE_SWING_RIGHT" => Some("right"),
                _ => None,
            } {
                k.studio["cells"] = serde_json::json!({"0":{"hinge":side}});
            }
            k.cells[0].change_panel_type(crate::kozijn::PanelType::Door, &k.frame);
        }
        if wall_order != 0 && self.layers.len() >= 3 {
            let mut layers = self.layers.clone();
            if wall_order < 0 {
                layers.reverse()
            }
            let wall = &mut k.frame.aansluiting.wall;
            wall.outer_leaf_mm = Some(layers.remove(0).1);
            wall.inner_leaf_mm = Some(layers.pop().unwrap().1);
            wall.cavity_mm = Some(layers.iter().map(|(_, d)| d).sum());
            let ins: f64 = layers
                .iter()
                .filter(|(s, _)| {
                    ["isol", "insul", "wol", "wool", "pir", "pur", "eps", "xps"]
                        .iter()
                        .any(|name| s.to_lowercase().contains(name))
                })
                .map(|(_, d)| d)
                .sum();
            if ins > 0. {
                wall.insulation_mm = Some(ins);
            }
        }
        Ok(k)
    }
}

#[test]
fn editable_nested_wall() {
    let step = "ISO-10303-21;HEADER;FILE_SCHEMA(('IFC4'));ENDSEC;DATA;
 #1=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);
 #2=IFCWINDOW('0123456789012345678901',$,'K',$,$,#11,$,'M',1200.,900.,$,$,$);
 #3=IFCCARTESIANPOINT((100.,200.,300.));
 #4=IFCDIRECTION((0.,1.,0.));
 #5=IFCAXIS2PLACEMENT3D(#3,$,#4);
 #6=IFCLOCALPLACEMENT($,#5);
 #9=IFCCARTESIANPOINT((50.,10.,20.));
 #10=IFCAXIS2PLACEMENT3D(#9,$,$);
 #11=IFCLOCALPLACEMENT(#6,#10);
 #12=IFCWALL('1123456789012345678901',$,'W',$,$,#6,$,$,$);
 #13=IFCRELFILLSELEMENT('F',$,$,$,#14,#2);
 #14=IFCOPENINGELEMENT('O',$,$,$,$,#6,$,$,$);
 #15=IFCRELVOIDSELEMENT('V',$,$,$,#12,#14);
 #16=IFCMATERIALLAYER($,90.,$);
 #17=IFCMATERIALLAYER($,150.,$);
 #18=IFCMATERIALLAYER($,100.,$);
 #19=IFCMATERIALLAYERSET((#16,#17,#18),$,$);
 #20=IFCRELASSOCIATESMATERIAL('A',$,$,$,(#12),#19);
 ENDSEC;END-ISO-10303-21;";
    let c = parse_ifc_text(step).unwrap().candidates.remove(0);
    let k = c.to_kozijn(1).unwrap();
    let p = k.placement;
    assert_eq!((p.x, p.y, p.z, p.orientation), (90., 250., 320., 90.));
    assert_eq!(k.frame.aansluiting.wall.cavity_mm, Some(150.));
    assert_eq!(
        c.to_kozijn(-1)
            .unwrap()
            .frame
            .aansluiting
            .wall
            .inner_leaf_mm,
        Some(90.)
    );
    let broken = parse_ifc_text(&step.replace("#6,#10", "#11,#10")).unwrap();
    assert!(broken.candidates[0].to_kozijn(0).is_err());
}

#[test]
fn nested_sash_includes_glass_once_even_with_a_cyclic_reference() {
    let mut relations = Relations::default();
    relations.children.insert(1, vec![2, 4]);
    relations.children.insert(2, vec![3, 4]);
    relations.children.insert(3, vec![1]);
    assert_eq!(relations.descendants(1), vec![2, 4, 3]);
}
