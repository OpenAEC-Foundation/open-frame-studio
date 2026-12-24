use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::glaslat::Glaslat;
use crate::hardware::HardwareSet;
use crate::panel_filling::PanelFilling;
use crate::profile::ProfileRef;

/// Order-specific lower bound, valid only for the corresponding cut revision.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StockMinimum {
    pub profile_name: String,
    pub material: String,
    pub net_length_mm: f64,
    pub gross_length_mm: f64,
}

/// Order inputs for one hinge jamb. Centres are measured from the frame head.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HingeRouting {
    pub profile_id: String,
    pub side: String,
    pub jig: String,
    pub centres: Vec<f64>,
    pub width: f64,
    pub depth: f64,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub leaf_pocket: Option<LeafPocket>,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub ivana: Option<PilotBore>,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub nemef: Option<LockPocket>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PilotBore {
    #[serde(default, rename="receiverDepth", skip_serializing_if="Option::is_none")]
    pub receiver_depth: Option<f64>,
    pub diameter: f64,
    pub depth: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct LockPocket {
    pub model: String,
    pub case_top: f64,
    pub plate_top: f64,
    pub axis: f64,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub spindle: Option<Spindle>,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub screws: Option<FaceScrews>,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub strike: Option<Strike>,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub template: Option<String>,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub revision: Option<String>,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub bolts: Option<[BoltCheck; 2]>,
    #[serde(default, skip_serializing_if="Vec::is_empty")]
    pub cad: Vec<LockCadRecord>,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub order: Option<LockOrder>,
    #[serde(default, skip_serializing_if="std::ops::Not::not")]
    pub drawing: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LockOrder {
    pub ean: String,
    pub lot: String,
    pub revision: String,
}

/// Measurement trace only. File identity is not a supplier approval.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LockCadRecord {
    pub kind: String,
    pub source: String,
    pub sha256: String,
    pub article: String,
    pub revision: String,
    pub variant: String,
    pub values: Vec<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct BoltCheck {
    pub centre: f64, pub height: f64, pub width: f64, pub throw_mm: f64,
    pub window: f64, pub clear_height: f64, pub clear_width: f64,
    pub clear_depth: f64, pub lateral: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Spindle { pub y:f64, pub tail:f64 }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FaceScrews { pub upper:f64, pub lower:f64, pub diameter:f64, pub depth:f64 }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Strike {
    pub start:f64, pub lip:f64, pub offset:f64, pub width:f64, pub length:f64,
    // Legacy orders have one trial pocket. Never infer the undimensioned Y/Z boundary.
    #[serde(default, rename="zEnd", skip_serializing_if="Option::is_none")]
    pub z_end: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeafPocket {
    pub width: f64,
    pub depth: f64,
}

impl Kozijn {
    /// Detail 6 specifies the jamb only. Do not derive a glazed sash order.
    pub fn provix_door_study(&self) -> bool {
        !self.interior && self.frame.profile.id == "provix-bu-6"
            && self.frame.frame_width == 67. && self.frame.frame_depth == 114.
            && self.layout.is_none() && self.cells.len() == 1
            && self.cells[0].panel_type == PanelType::Door
            && matches!(self.frame.shape.shape_type, ShapeType::Rectangular)
    }

    pub fn studio_door(&self)->bool{
        self.interior && self.frame.shape.shape_type==ShapeType::Rectangular &&
        self.layout.is_none() && self.cells.len()==1 && self.cells[0].panel_type==PanelType::Door &&
        matches!(self.studio["doorFit"].as_str(),Some("stomp"|"opdek"))
    }
    pub fn interior_threshold(&self)->Option<f64>{
        if !self.interior || self.cells.len()!=1 || self.cells[0].panel_type!=PanelType::Door ||
            self.layout.is_some() || self.frame.shape.shape_type!=ShapeType::Rectangular {return None}
        match self.studio["base"].as_str()? {
            "open"=>Some(0.),
            "dust"|"wet"=>Some(self.studio["threshold"].as_f64().unwrap_or(22.).clamp(1.,80.)),
            _=>None
        }
    }

    pub fn berdu_open_base(&self) -> bool {
        self.studio["base"].is_null() && self.studio["doorFit"].is_null() && self.interior && self.frame.profile.id.starts_with("berdu-rz200-")
            && self.frame.sill.is_none() && self.frame.sill_profile.is_none()
            && self.frame.bottom_profile.is_none() && self.layout.is_none()
            && self.cells.len()==1 && self.cells[0].panel_type==PanelType::Door
            && matches!(self.frame.shape.shape_type, ShapeType::Rectangular)
            && !self.frame.joints_configured
            && crate::joint::effective_corner_joints(&self.frame.corner_joints,false).is_none()
    }

    /// Berdu RZ 200, single door, nominal tables on sheets 1–4.
    pub fn berdu_leaf(&self) -> Option<(f64, f64, f64, f64)> {
        if !self.berdu_open_base() { return None; }
        let (w,h) = (self.frame.outer_width,self.frame.outer_height);
        if !(0..=8).any(|i| w==732.+50.*i as f64) {return None;}
        let gap = [35.,22.,10.].into_iter().find(|g| [2015.,2115.,2315.].contains(&(h-53.-g)))?;
        let thickness=match self.frame.profile.id.as_str() {
            "berdu-rz200-45"|"berdu-rz200-50"=>40.,
            "berdu-rz200-59"|"berdu-rz200-64"=>54.,
            _=>return None,
        };
        Some((w-106.,h-53.-gap,thickness,gap))
    }

    pub fn set_hinge_routing(&mut self, json: &str) -> Result<(), String> {
        let job: Option<HingeRouting> = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if let Some(j) = &job {
            let f = &self.frame;
            let reference = match j.side.as_str() {
                "left" => &f.left_profile,
                "right" => &f.right_profile,
                _ => return Err("Selecteer een stijl.".into()),
            }.as_ref().unwrap_or(&f.profile);
            let length = match j.jig.as_str() {
                "5146000" => 89.,
                "5141010" => 76.,
                _ => return Err("Onbekende mal.".into()),
            };
            let rebate = match reference.id.as_str() {
                "berdu-rz200-45" => 45., "berdu-rz200-50" => 50.,
                "berdu-rz200-59" => 59., "berdu-rz200-64" => 64.,
                "provix-bu-6" => 67.,
                _ => return Err("Kies eerst een leveranciersstijl voor een deur.".into()),
            };
            let inside=reference.id.starts_with("berdu-");
            if self.interior!=inside || self.layout.is_some() || f.sill.is_some() || f.joints_configured
                || !matches!(f.shape.shape_type, ShapeType::Rectangular) || !matches!(f.material, Material::Wood(_))
                || f.frame_width!=67. || f.frame_depth!=if inside {102.} else {114.}
                || self.cells.len()!=1 || self.cells[0].panel_type!=PanelType::Door
                || self.berdu_leaf().map_or(f.outer_height-100., |(_,h,_,_)| h)>2600.
                || reference.id != j.profile_id || j.centres.is_empty() || j.centres.len()>4
                || j.centres.iter().any(|&v| v < f.frame_width+length/2. || v > f.outer_height-f.frame_width-length/2.)
                || j.centres.windows(2).any(|w| w[1]-w[0] <= length)
                || j.width < 10. || j.width > rebate-1. || j.depth<=0. || j.depth>=17. {
                return Err("Controleer profiel, freesmaat, volgorde en vrije ruimte bij de verbindingen.".into());
            }
            if j.leaf_pocket.is_some() || j.ivana.is_some() || j.nemef.is_some() {
                let (top,height,thickness) = if self.provix_door_study() {
                    (70.,f.outer_height-140.,64.)
                } else if let Some((_,h,t,_))=self.berdu_leaf() {
                    (53.,h,t)
                } else { return Err("Controleer het deurtype en de dorpel.".into()); };
                if f.outer_width <= 306. || reference.id != f.profile.id || height<=0. {
                    return Err("Controleer de bladmaat en het profiel.".into());
                }
                if let Some(pocket) = &j.leaf_pocket {
                if pocket.width < 10.
                    || pocket.width > thickness-1. || pocket.depth <= 0. || pocket.depth >= 17.
                    || j.centres.iter().any(|&v| v-top-length/2. <= 0. || v-top+length/2. >= height) {
                    return Err("Controleer de bladfrezing en de vrije ruimte op de deur.".into());
                }
                }
                if let Some(b)=&j.ivana {
                    if b.receiver_depth.is_some_and(|depth|depth<=11.7 || depth>=42. ||
                        (j.width-j.leaf_pocket.as_ref().map_or(0.,|p|p.width)+0.95).abs()>=4.)
                        || j.jig!="5146000" || j.width<25. || j.depth!=3.
                        || !j.leaf_pocket.as_ref().is_some_and(|p|p.width>=25. && p.depth==3.)
                        || b.diameter<=0. || b.diameter>=4.5 || b.depth<=0. || b.depth>=42. {
                        return Err("Controleer de Ivana-mal en voorboormaten.".into());
                    }
                }
                if let Some(l)=&j.nemef {
                    let (a,d)=match l.model.as_str() {
                        "4139"=>(150.,238.), "4119"=>(if l.drawing {122.} else {116.5},174.), "4109"=>(122.,174.),
                        "4219"=>(170.,260.), _=>return Err("Onbekend Nemef-slot.".into()),
                    };
                    if l.drawing && !matches!(l.model.as_str(),"4119"|"4139"){
                        return Err("Geen artikeltekening voor dit model.".into());
                    }
                    let set_a=l.revision.as_deref()==Some("9413917531_A");
                    let kit=set_a || l.revision.as_deref()==Some("4139-17-12");
                    if l.revision.is_some() && (!kit || l.model!="4139") {
                        return Err("Montageblad hoort niet bij dit slot.".into());
                    }
                    if let Some(order)=&l.order {
                        let article=match order.ean.as_str() {
                            "8713515021102"=>"9411917501",
                            "8713515021119"=>"9411917502",
                            "8713515021126"=>"9411917531",
                            "8713515136981"=>"9413917501",
                            "8713515136998"=>"9413917502",
                            "8713515123400"=>"9413917531",
                            _=>return Err("Onbekende Nemef EAN voor deze uitvoering.".into()),
                        };
                        if &article[1..5]!=l.model || (set_a && article!="9413917531")
                            || l.cad.iter().any(|c|c.article!=article)
                            || [&order.lot,&order.revision].iter().any(|v|v.trim().is_empty() || v.chars().count()>32 || v.chars().any(char::is_control)) {
                            return Err("Controleer lot, productierevisie, EAN en CAD-artikelen.".into());
                        }
                    }
                    if l.cad.len()>6 { return Err("Te veel CAD-meetregels.".into()); }
                    for (i,c) in l.cad.iter().enumerate() {
                        let actual = match c.kind.as_str() {
                            "case"=>match c.values.as_slice() {
                                [x,h,w,z] if *x>0. && *h>0. && x+h<d && *w>0. && *w<25. && *z>4. && *z<200. =>Some(c.values.clone()),
                                _=>None,
                            },
                            "outline"=>l.bolts.as_ref().and_then(|pair|{
                                // Two convex front projections in plate coordinates.
                                let mut rest=c.values.as_slice();
                                for b in pair {
                                    let n=*rest.first()? as usize;
                                    if !(3..=64).contains(&n) || rest[0]!=n as f64 || rest.len()<1+2*n {return None;}
                                    let pts=&rest[1..1+2*n];
                                    rest=&rest[1+2*n..];
                                    let mut bounds=[f64::INFINITY,f64::NEG_INFINITY,f64::INFINITY,f64::NEG_INFINITY];
                                    let mut sign=0.;
                                    for i in 0..n {
                                        let (x,y)=(pts[2*i],pts[2*i+1]);
                                        bounds=[bounds[0].min(x),bounds[1].max(x),bounds[2].min(y),bounds[3].max(y)];
                                        let j=2*((i+1)%n);
                                        for k in 0..n {
                                            if k==i || 2*k==j {continue;}
                                            let cross=(pts[j]-x)*(pts[2*k+1]-y)-(pts[j+1]-y)*(pts[2*k]-x);
                                            if !cross.is_finite() || cross.abs()<1e-7 || sign*cross<0. {return None;}
                                            sign=cross.signum();
                                        }
                                    }
                                    let expected=[b.centre-b.height/2.,b.centre+b.height/2.,-b.width/2.,b.width/2.];
                                    if bounds.iter().zip(expected).any(|(x,y)|(x-y).abs()>=0.00001){return None;}
                                }
                                rest.is_empty().then(||c.values.clone())
                            }),
                            "plate"=>l.screws.as_ref().map(|b|vec![b.upper,b.lower]),
                            "pilot"=>l.screws.as_ref().map(|b|vec![b.upper,b.lower,b.diameter,b.depth]),
                            "pc"=>l.spindle.as_ref().map(|s|vec![s.y-l.plate_top,s.tail]),
                            "bolts"=>l.bolts.as_ref().map(|pair|pair.iter().flat_map(|b|[b.centre,b.height,b.width,b.throw_mm]).collect()),
                            _=>None,
                        };
                        if c.sha256.len()!=64 || !c.sha256.bytes().all(|v|v.is_ascii_hexdigit())
                            || [&c.source,&c.article,&c.revision].iter().any(|t|t.trim().is_empty() || t.len()>256 || t.chars().any(char::is_control))
                            || c.variant!=format!("{}/{}{}",l.model,l.revision.as_deref().unwrap_or("matrix"),if l.drawing {"/TEK"} else {""})
                            || !["01","02","31"].iter().any(|end| c.article==format!("9{}175{}",l.model,end))
                            || (set_a && c.article!="9413917531")
                            || l.cad[..i].iter().any(|a|a.kind==c.kind || a.article!=c.article)
                            || !actual.is_some_and(|a|a.len()==c.values.len() && a.iter().zip(&c.values).all(|(x,y)|(x-y).abs()<0.00001)) {
                            return Err("CAD-bron en beslagmaten komen niet overeen.".into());
                        }
                    }
                    if l.plate_top<=0. || l.plate_top+d>=height || l.case_top<=l.plate_top
                        || l.case_top+a>=l.plate_top+d || l.axis<=12.5 || l.axis>=thickness-12.5 {
                        return Err("Controleer de slotkast, voorplaat en asmaat.".into());
                    }
                    if l.template.as_ref().is_some_and(|s|s.trim().is_empty() || s.chars().count()>40 || s.chars().any(char::is_control)) {
                        return Err("Controleer het ordermalnummer.".into());
                    }
                    if let Some(s)=&l.spindle {
                        let pc=match l.model.as_str() {
                            "4119"=>55., "4139"=>72., _=>return Err("Geen geverifieerde PC-mal.".into())
                        };
                        if s.y-9.<=l.case_top || s.tail<9. || s.y+pc+s.tail+(if set_a {9.} else {6.})>=l.case_top+a {
                            return Err("Kruk of cilinder buiten de slotkast.".into());
                        }
                    }
                    if let Some(s)=&l.screws {
                        let r=s.diameter/2.;
                        if r<=0. || r>=2. || s.depth<=0. || s.depth>46. || s.upper<=r
                            || s.lower>=d-r || l.plate_top+s.upper+r>=l.case_top
                            || l.plate_top+s.lower-r<=l.case_top+a {
                            return Err("Controleer de voorplaatboringen.".into());
                        }
                    }
                    if let Some(s)=&l.strike {
                        if kit {
                            if s.z_end!=Some(19.5) || s.width!=22. || s.lip!=1.5 || s.length<=61. {
                                return Err("4139/17 vereist zone C 19,5 en twee gemeten schroefharten.".into());
                            }
                        } else if s.z_end.is_some_and(|z|s.offset!=21. || s.width!=22. || s.length!=150.
                            || s.lip>=10. || z<11. || z>=64.) {
                            return Err("VS4000-II D000088056/4 vereist Ø22, lengte 150, start 21 en geldige boorzones.".into());
                        }
                        let opposite=if j.side=="left" {&f.right_profile} else {&f.left_profile};
                        if !matches!(l.model.as_str(),"4119"|"4139")
                            || opposite.as_ref().unwrap_or(&f.profile).id!=reference.id
                            || l.axis+12.5>=rebate || s.start<=0. || s.start+192.>=height
                            || (!kit && (s.start>=l.case_top || s.start+192.<=l.case_top+a))
                            || s.lip<=0. || s.lip>=24. || s.width<=0. || s.width>=25.
                            || s.offset<12.5 || s.length<=s.width || s.offset+s.length>179.5 {
                            return Err("Controleer de kom en de sluitstijl.".into());
                        }
                    }
                    if let Some(pair)=&l.bolts {
                        if l.strike.is_none() {return Err("Schootmeting vereist een sluitkom.".into());}
                        for b in pair {
                            if b.height<=0. || b.width<=0. || b.width>=25. || b.throw_mm<=0. || b.throw_mm>60.
                                || b.centre<=b.height/2. || b.centre+b.height/2.>=d || b.clear_width<=0.
                                || b.clear_width>25. || b.clear_height<=0. || b.clear_depth<=0. || b.clear_depth>26.
                                || b.window<=b.clear_height/2. || b.window+b.clear_height/2.>=192.
                                || b.lateral.abs()+b.clear_width/2.>12.5 {
                                return Err("Controleer de schoot- en kommetingen.".into());
                            }
                        }
                        if pair[1].centre-pair[0].centre<=(pair[0].height+pair[1].height)/2.
                            || pair[1].window-pair[0].window<=(pair[0].clear_height+pair[1].clear_height)/2. {
                            return Err("Dag- en nachtschoot of komopeningen overlappen.".into());
                        }
                    }
                }
            }
        }
        self.hinge_routing=job;
        Ok(())
    }
}

/// Complete kozijn (window frame) definition
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Kozijn {
    /// Optional per-component finishes, handing and interior installation choices.
    #[serde(default,skip_serializing_if="serde_json::Value::is_null")]
    pub studio: serde_json::Value,
    pub id: Uuid,
    pub name: String,
    pub mark: String,
    /// Existing designs are exterior frames unless explicitly designated interior.
    #[serde(default)]
    pub interior: bool,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub hinge_routing: Option<HingeRouting>,
    pub frame: Frame,
    pub grid: Grid,
    pub cells: Vec<Cell>,
    #[serde(default)]
    pub placement: Placement,
    /// Series/batch reference (e.g., "Begane grond", "Verdieping 1")
    #[serde(default)]
    pub series_id: Option<String>,
    /// Free-form extensions beyond the grid (e.g., extended dorpel, extra stijl)
    #[serde(default)]
    pub extensions: Vec<FrameExtension>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub stock_minima: std::collections::BTreeMap<String, StockMinimum>,
    /// Decorative motifs placed in the front elevation. They are annotations
    /// for design and restoration drawings, not machining instructions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ornaments: Vec<FrameOrnament>,
    /// Ornamental parts fixed to the frame outside the daylight opening: a
    /// cap, a cornice, consoles, rosettes, mouldings (#17). Unlike `ornaments`
    /// these are parts of their own, with a size and a material, and they are
    /// made: they come in the production lists and the IFC export.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trim_parts: Vec<TrimPart>,
    /// Motifs carved into the members of the frame or its ornamental parts,
    /// as relief or cut through (#17).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub carvings: Vec<crate::carving::Carving>,
    /// Free subdivision tree (additive). When present, supersedes the rectangular
    /// grid for layout/geometry; old projects (grid only) keep working.
    #[serde(default)]
    pub layout: Option<crate::layout::VakNode>,
    /// Persisted identity of rectangular-grid parts for IFC revisions.
    /// Empty on older projects; their former ordinal IDs remain the fallback.
    #[serde(default, skip_serializing_if = "PartIds::is_empty")]
    part_ids: PartIds,
    /// Basic reconstruction from an IFC exchange model lacks verified joints,
    /// glazing build-up and profile snapshots; machine output must stay blocked.
    #[serde(default, skip_serializing_if = "is_false")]
    pub recovered_from_ifc: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PartIds {
    /// One slot per column/row. Slot zero has no preceding divider.
    columns: Vec<Uuid>,
    rows: Vec<Uuid>,
    cells: Vec<Uuid>,
}

fn is_false(value: &bool) -> bool {
    !*value
}

impl PartIds {
    fn new(columns: usize, rows: usize) -> Self {
        Self {
            columns: (0..columns).map(|_| Uuid::new_v4()).collect(),
            rows: (0..rows).map(|_| Uuid::new_v4()).collect(),
            cells: (0..columns * rows).map(|_| Uuid::new_v4()).collect(),
        }
    }

    fn is_empty(&self) -> bool {
        self.columns.is_empty() && self.rows.is_empty() && self.cells.is_empty()
    }
}

/// A free-form member extension beyond the rectangular grid
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameExtension {
    /// Extension type
    pub extension_type: ExtensionType,
    /// Profile used for this extension
    pub profile: ProfileRef,
    /// Start point (absolute coordinates in mm)
    pub start_x: f64,
    pub start_y: f64,
    /// End point (absolute coordinates in mm)
    pub end_x: f64,
    pub end_y: f64,
    /// Width of the member (face width in mm)
    #[serde(default = "default_ext_width")]
    pub member_width: f64,
    /// Which grid member(s) this connects to
    #[serde(default)]
    pub connects_to: Vec<String>,
}

fn default_ext_width() -> f64 {
    67.0
}

/// Extension member type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtensionType {
    /// Extended dorpel (wider than frame)
    Dorpel,
    /// Extra stijl (outside the grid)
    Stijl,
    /// Balk (structural beam)
    Balk,
    /// Neut (corner block at sill)
    Neut,
    /// Spouwlat (cavity batten)
    Spouwlat,
}

impl Kozijn {
    pub(crate) fn legacy_part_id(&self, ordinal: u128) -> Uuid {
        // Revit instances may have consecutive GlobalIds. Adding part numbers would
        // then assign the same identity to parts of different assemblies.
        if self.studio.get("ifcInstances").is_some() || self.studio["scopedPartIds"] == true {
            return Uuid::new_v5(&self.id, &ordinal.to_be_bytes());
        }
        Uuid::from_u128(
            (self.id.as_u128() ^ 0x4f46535f50415254535f474c4f42414c_u128).wrapping_add(ordinal),
        )
    }

    pub(crate) fn frame_part_id(&self, index: usize) -> Uuid {
        self.legacy_part_id(index as u128 + 1)
    }

    pub(crate) fn vertical_part_id(&self, index: usize) -> Uuid {
        self.part_ids
            .columns
            .get(index + 1)
            .copied()
            .unwrap_or_else(|| self.legacy_part_id(index as u128 + 5))
    }

    pub(crate) fn horizontal_part_id(&self, index: usize) -> Uuid {
        self.part_ids
            .rows
            .get(index + 1)
            .copied()
            .unwrap_or_else(|| {
                self.legacy_part_id(self.grid.columns.len() as u128 + index as u128 + 4)
            })
    }

    pub(crate) fn glass_part_id(&self, cell_index: usize) -> Uuid {
        self.part_ids
            .cells
            .get(cell_index)
            .copied()
            .unwrap_or_else(|| {
                self.legacy_part_id(
                    self.grid.columns.len() as u128
                        + self.grid.rows.len() as u128
                        + cell_index as u128
                        + 3,
                )
            })
    }

    pub(crate) fn restore_grid_part_ids(
        &mut self,
        vertical: Vec<Uuid>,
        horizontal: Vec<Uuid>,
        glass: Vec<Uuid>,
    ) -> Result<(), String> {
        if vertical.len() + 1 != self.grid.columns.len()
            || horizontal.len() + 1 != self.grid.rows.len()
            || glass.len() != self.cells.len()
        {
            return Err("IFC-herstel: aantal onderdeel-ID's past niet bij de vakindeling".into());
        }
        let mut columns = vec![Uuid::new_v4()];
        columns.extend(vertical);
        let mut rows = vec![Uuid::new_v4()];
        rows.extend(horizontal);
        self.part_ids = PartIds {
            columns,
            rows,
            cells: glass,
        };
        Ok(())
    }

    /// Capture the IDs used by legacy files before the grid order changes.
    fn materialize_part_ids(&mut self) {
        let cols = self.grid.columns.len();
        let rows = self.grid.rows.len();
        while self.part_ids.columns.len() < cols {
            let index = self.part_ids.columns.len();
            self.part_ids
                .columns
                .push(self.legacy_part_id(index as u128 + 4));
        }
        while self.part_ids.rows.len() < rows {
            let index = self.part_ids.rows.len();
            self.part_ids
                .rows
                .push(self.legacy_part_id(cols as u128 + index as u128 + 3));
        }
        while self.part_ids.cells.len() < cols * rows {
            let index = self.part_ids.cells.len();
            self.part_ids
                .cells
                .push(self.legacy_part_id(cols as u128 + rows as u128 + index as u128 + 3));
        }
        self.part_ids.columns.truncate(cols);
        self.part_ids.rows.truncate(rows);
        self.part_ids.cells.truncate(cols * rows);
        self.cells.resize_with(cols * rows, Cell::default);
    }

    pub fn new(name: &str, mark: &str, width: f64, height: f64) -> Self {
        let id = Uuid::new_v4();
        Self {
            id,
            name: name.to_string(),
            mark: mark.to_string(),
            frame: Frame {
                member_profiles: Default::default(),
                outer_width: width,
                outer_height: height,
                material: Material::Wood(WoodType::Meranti),
                profile: ProfileRef::default_frame(),
                sill_profile: Some(ProfileRef::default_sill()),
                color_inside: "RAL9010".into(),
                color_outside: "RAL9010".into(),
                frame_width: 67.0,
                frame_depth: 114.0,
                profile_snapshot: None,
                sill: None,
                perimeter_stop: None,
                top_profile: None,
                bottom_profile: None,
                left_profile: None,
                right_profile: None,
                profile_set: None,
                top_material: None,
                bottom_material: None,
                left_material: None,
                right_material: None,
                shape: FrameShape::default(),
                corner_joints: vec![
                    crate::joint::Joint::default(),
                    crate::joint::Joint::default(),
                    crate::joint::Joint::default(),
                    crate::joint::Joint::default(),
                ],
                joints_configured: false,
                sash_joint: None,
                edges: vec![],
                aansluiting: Default::default(),
            },
            grid: Grid {
                rows_from_day: false,
                inner_arch_offset: None,
                inner_arch_legs: false,
                sub_arches: false,
                whiplash: None,
                columns: vec![GridDivision { path: Vec::new(),
                    size: width - 2.0 * 67.0,
                    divider_profile: None,
                    divider_width: None,
                    divider_depth: None,
                }],
                rows: vec![GridDivision { path: Vec::new(),
                    size: height - 2.0 * 67.0,
                    divider_profile: None,
                    divider_width: None,
                    divider_depth: None,
                }],
            },
            cells: vec![Cell::default()],
            studio: Default::default(), placement: Placement::default(),
            series_id: None,
            extensions: vec![],
            ornaments: vec![],
            trim_parts: vec![],
            carvings: vec![],
            layout: None,
            interior: false,
            hinge_routing: None,
            stock_minima: Default::default(),
            part_ids: PartIds::new(1, 1),
            recovered_from_ifc: false,
        }
    }

    /// Create a new kozijn using a sjabloon (template) for automatic profile assignment
    pub fn new_with_sjabloon(
        name: &str,
        mark: &str,
        width: f64,
        height: f64,
        sj: &crate::template::KozijnSjabloon,
    ) -> Self {
        let fw = sj.frame_width;
        let id = Uuid::new_v4();
        Self {
            id,
            name: name.to_string(),
            mark: mark.to_string(),
            frame: Frame {
                member_profiles: Default::default(),
                outer_width: width,
                outer_height: height,
                material: sj.material.clone(),
                profile: sj.stijl_profile.clone(),
                sill_profile: Some(sj.onderdorpel_profile.clone()),
                color_inside: sj.color_inside.clone(),
                color_outside: sj.color_outside.clone(),
                frame_width: fw,
                frame_depth: sj.frame_depth,
                profile_snapshot: None,
                sill: None,
                perimeter_stop: None,
                top_profile: Some(sj.bovendorpel_profile.clone()),
                bottom_profile: Some(sj.onderdorpel_profile.clone()),
                left_profile: Some(sj.stijl_profile.clone()),
                right_profile: Some(sj.stijl_profile.clone()),
                // A kozijn keeps its set only where profile sets are switched
                // on (the caller sets it); the sjabloon alone stays a one-off.
                profile_set: None,
                top_material: None,
                bottom_material: None,
                left_material: None,
                right_material: None,
                shape: FrameShape::default(),
                corner_joints: vec![
                    crate::joint::Joint::default(),
                    crate::joint::Joint::default(),
                    crate::joint::Joint::default(),
                    crate::joint::Joint::default(),
                ],
                joints_configured: false,
                sash_joint: None,
                edges: vec![],
                aansluiting: Default::default(),
            },
            grid: Grid {
                rows_from_day: false,
                inner_arch_offset: None,
                inner_arch_legs: false,
                sub_arches: false,
                whiplash: None,
                columns: vec![GridDivision { path: Vec::new(),
                    size: width - 2.0 * fw,
                    divider_profile: None,
                    divider_width: None,
                    divider_depth: None,
                }],
                rows: vec![GridDivision { path: Vec::new(),
                    size: height - 2.0 * fw,
                    divider_profile: None,
                    divider_width: None,
                    divider_depth: None,
                }],
            },
            cells: vec![Cell::default_with_glazing(&sj.default_glazing)],
            studio: Default::default(), placement: Placement::default(),
            series_id: None,
            extensions: vec![],
            ornaments: vec![],
            trim_parts: vec![],
            carvings: vec![],
            layout: None,
            interior: false,
            hinge_routing: None,
            stock_minima: Default::default(),
            part_ids: PartIds::new(1, 1),
            recovered_from_ifc: false,
        }
    }

    /// Duplicate this kozijn with a new mark and UUID
    pub(crate) fn at_instance(&self,id:Uuid,placement:Placement)->Self {
        let mut k=self.clone();
        if id!=k.id { k.id=id; k.part_ids=PartIds::default(); }
        k.placement=placement;
        k
    }
    pub fn duplicate(&self, new_mark: &str) -> Self {
        let mut clone = self.clone();
        clone.id = Uuid::new_v4();
        if let Some(obj)=clone.studio.as_object_mut(){obj.remove("ifcInstances");obj.remove("ifcSource");}
        clone.mark = new_mark.to_string();
        clone.name = format!("{} (kopie)", self.name);
        clone.part_ids = PartIds::new(clone.grid.columns.len(), clone.grid.rows.len());
        clone
    }

    /// Recalculate cells after grid changes
    pub fn rebuild_cells(&mut self) {
        let num_cells = self.grid.columns.len() * self.grid.rows.len();
        self.cells.resize_with(num_cells, Cell::default);
        self.part_ids
            .columns
            .resize_with(self.grid.columns.len(), Uuid::new_v4);
        self.part_ids
            .rows
            .resize_with(self.grid.rows.len(), Uuid::new_v4);
        self.part_ids.cells.resize_with(num_cells, Uuid::new_v4);
    }

    /// Inner width (excluding frame members)
    pub fn inner_width(&self) -> f64 {
        self.frame.outer_width - 2.0 * self.frame.frame_width
    }

    /// Inner height (excluding frame members)
    pub fn inner_height(&self) -> f64 {
        self.frame.outer_height - 2.0 * self.frame.frame_width
    }

    /// Apply one profile selection from the native or browser command.
    /// Decode both optional payloads before changing any part of the model.
    pub fn apply_frame_profile(
        &mut self,
        profile: ProfileRef,
        width: Option<f64>,
        depth: Option<f64>,
        snapshot_json: Option<&str>,
        material_json: Option<&str>,
    ) -> Result<(), String> {
        // Older clients omit the snapshot; an explicit null/empty clears it.
        let snapshot = snapshot_json
            .map(|s| {
                if s.trim().is_empty() {
                    Ok(None)
                } else {
                    serde_json::from_str(s)
                }
            })
            .transpose()
            .map_err(|e| format!("Ongeldig profielsnapshot JSON: {e}"))?;
        let material = material_json
            .filter(|s| !s.trim().is_empty())
            .map(serde_json::from_str::<Option<Material>>)
            .transpose()
            .map_err(|e| format!("Ongeldig profielmateriaal: {e}"))?
            .flatten();

        let set = profile.id.as_str();
        let berdu = set.starts_with("berdu-rz200-");
        let provix = matches!(set, "provix-bu-4" | "provix-bu-6");
        if berdu || provix {
            if self.interior != berdu || self.layout.is_some() || self.frame.sill.is_some()
                || !matches!(self.frame.shape.shape_type, ShapeType::Rectangular)
                || self.frame.joints_configured || self.cells.len()!=1
                || self.cells[0].panel_type != (if set=="provix-bu-4" {PanelType::FixedGlass} else {PanelType::Door})
                || width!=Some(67.) || depth!=Some(if berdu {102.} else {114.}) {
                return Err("Kies het juiste kozijntype en één rechthoekig vak met deur of vast glas, standaardhoeken en zonder systeemdorpel.".into());
            }
            if self.frame.member_profiles.contains_key(set) {
                return Err("Een eigen profiel gebruikt dit artikelnummer.".into());
            }
            self.frame.top_profile=match set {
                "provix-bu-4" => Some(ProfileRef{id:"provix-bu-1".into(), name:"Provix bu · bovendorpel · 67×114".into()}),
                "provix-bu-6" => Some(ProfileRef::default_frame()),
                _ => None,
            };
            self.frame.left_profile=None;
            self.frame.right_profile=None;
            self.frame.bottom_profile=None;
            if berdu { self.frame.sill_profile=None; }
            self.hinge_routing=None;
        } else if matches!(set, "ofs-vast-stijl" | "ofs-binnen-56") {
            if self.interior != (set == "ofs-binnen-56") {
                return Err("Kies eerst het bijpassende kozijntype.".into());
            }
            if self.frame.sill.is_some() || !matches!(self.frame.shape.shape_type, ShapeType::Rectangular) {
                return Err("Deze set is voor rechte kozijnen zonder leveranciersdorpel.".into());
            }
            let reference = |id: &str, name: &str| ProfileRef { id: id.into(), name: name.into() };
            self.frame.top_profile = (!self.interior).then(|| reference("ofs-vast-kop", "Bovendorpel met waterhol · vast glas 67×114 (principe 14.01)"));
            self.frame.sill_profile = if self.interior { None } else {
                Some(reference("ofs-vast-voet", "Onderregel met afschot · vast glas 67×114 (principe 14.01)"))
            };
            self.frame.left_profile = None;
            self.frame.right_profile = None;
            self.frame.bottom_profile = None;
        } else if matches!(self.frame.profile.id.as_str(), "ofs-vast-stijl" | "ofs-binnen-56") {
            if self.frame.top_profile.as_ref().is_some_and(|p| p.id == "ofs-vast-kop") {
                self.frame.top_profile = None;
            }
            if self.frame.sill_profile.as_ref().is_some_and(|p| p.id == "ofs-vast-voet") {
                self.frame.sill_profile = Some(ProfileRef::default_sill());
            }
        }
        if !berdu && !provix && self.frame.top_profile.as_ref().is_some_and(|p| p.id=="provix-bu-1") {
            self.frame.top_profile=None;
        }
        let previous = std::mem::replace(&mut self.frame.profile, profile);
        let previous_material = self.frame.material;
        if let Some(value) = material {
            self.frame.material = value;
        }
        let material_changed = previous_material != self.frame.material;
        if material_changed {
            // Another material is another system: the set no longer applies.
            self.frame.profile_set = None;
            self.frame.corner_joints = vec![
                crate::joint::Joint::default(),
                crate::joint::Joint::default(),
                crate::joint::Joint::default(),
                crate::joint::Joint::default(),
            ];
            self.frame.joints_configured = false;
        }
        if let Some(value) = snapshot {
            self.frame.profile_snapshot = value;
        } else if previous.id != self.frame.profile.id {
            self.frame.profile_snapshot = None;
        }
        if let Some(value) = depth {
            self.frame.frame_depth = value;
        }
        if let Some(value) = width {
            self.frame.frame_width = value;
        }
        let system_profile_changed = (self.frame.material.is_profile_system()
            || previous_material.is_profile_system())
            && (previous.id != self.frame.profile.id || previous_material != self.frame.material);
        if system_profile_changed {
            self.update_inherited_profiles(&previous, &previous_material);
        }
        // Update inherited divider articles first, then re-fit the cells using
        // their new face widths. Otherwise the first material/profile switch
        // leaves the grid sized for the previous article.
        if width.is_some() || system_profile_changed {
            self.fit_grid_to_frame();
        }
        Ok(())
    }

    pub fn update_member_profile(
        &mut self,
        member_type: &str,
        member_index: Option<usize>,
        profile: ProfileRef,
        profile_width: Option<f64>,
        profile_depth: Option<f64>,
    ) -> Result<(), String> {
        let mut width = profile_width.filter(|v| v.is_finite() && *v > 0.0);
        let mut depth = profile_depth.filter(|v| v.is_finite() && *v > 0.0);
        if let Some(article) = crate::profile::DividerArticle::CATALOG.iter()
            .find(|a| a.id == profile.id && !self.frame.member_profiles.contains_key(a.id)) {
            if !matches!(member_type, "divider_v" | "divider_h") || article.frame != self.frame.profile.id ||
                article.material != self.frame.material {
                return Err(format!("{} past als tussenprofiel bij kader {}", article.name, article.frame));
            }
            if width.is_some_and(|w| (w - article.width).abs() > 1e-6) ||
                depth.is_some_and(|d| (d - article.depth).abs() > 1e-6) {
                return Err(format!("De catalogusmaat van {} is {} × {} mm", article.name, article.width, article.depth));
            }
            width = Some(article.width);
            depth = Some(article.depth);
        }
        match member_type {
            "frame_top" => self.frame.top_profile = Some(profile),
            "frame_bottom" => self.frame.bottom_profile = Some(profile),
            "frame_left" => self.frame.left_profile = Some(profile),
            "frame_right" => self.frame.right_profile = Some(profile),
            "divider_v" | "divider_h" => {
                let index = member_index.ok_or("Tussenstijl of tussendorpel mist een index")? + 1;
                let divisions = if member_type == "divider_v" {
                    &mut self.grid.columns
                } else {
                    &mut self.grid.rows
                };
                let divider = divisions
                    .get_mut(index)
                    .ok_or("Tussenprofiel niet gevonden")?;
                divider.divider_profile = Some(profile);
                // An explicitly chosen system article can have the frame's
                // width while the standard T-section has another face width.
                divider.divider_width = width.filter(|v| {
                    self.frame.material.is_profile_system() || (*v - self.frame.frame_width).abs() > 1e-6
                });
                divider.divider_depth = depth;
                self.fit_grid_to_frame();
            }
            _ => return Err(format!("Onbekend member type: {member_type}")),
        }
        Ok(())
    }

    /// Apply a profile set (profielset): every member gets the set's profile
    /// for its role — frame head, stiles and sill, mullions and transoms,
    /// and the sashes of the operable cells (stiles, head and bottom rail).
    /// The kozijn keeps the set, so dividers and sashes added later follow
    /// it too. Nothing changes when a role cannot take the set's profile.
    pub fn apply_profile_set(&mut self, set: &crate::template::KozijnSjabloon) -> Result<(), String> {
        let mut next = self.clone();
        let material = serde_json::to_string(&Some(set.material))
            .map_err(|e| format!("Ongeldig profielmateriaal: {e}"))?;
        let positive = |v: f64| Some(v).filter(|v| v.is_finite() && *v > 0.0);
        next.apply_frame_profile(
            set.stijl_profile.clone(),
            positive(set.frame_width),
            positive(set.frame_depth),
            None,
            Some(&material),
        )?;
        next.frame.top_profile = Some(set.bovendorpel_profile.clone());
        next.frame.left_profile = Some(set.stijl_profile.clone());
        next.frame.right_profile = Some(set.stijl_profile.clone());
        next.frame.bottom_profile = Some(set.onderdorpel_profile.clone());
        next.frame.sill_profile = Some(set.onderdorpel_profile.clone());
        next.frame.profile_set = Some(set.clone());
        for index in 1..next.grid.columns.len() {
            next.update_member_profile("divider_v", Some(index - 1), set.tussenstijl_profile.clone(), None, None)?;
        }
        for index in 1..next.grid.rows.len() {
            next.update_member_profile("divider_h", Some(index - 1), set.tussendorpel_profile.clone(), None, None)?;
        }
        let frame = next.frame.clone();
        for cell in next.cells.iter_mut().filter(|c| c.panel_type.is_operable()) {
            cell.assign_default_sash(&frame, Some(set));
        }
        next.fit_grid_to_frame();
        *self = next;
        Ok(())
    }

    /// Choose the profile of a sash's head (`"top"`) or bottom (`"bottom"`)
    /// rail; `None` makes the rail use the sash's own profile again.
    pub fn update_cell_sash_rail_profile(
        &mut self,
        cell_index: usize,
        rail: &str,
        profile: Option<ProfileRef>,
    ) -> Result<(), String> {
        let cell = self.cells.get_mut(cell_index).ok_or("Cel niet gevonden")?;
        if !cell.panel_type.is_operable() {
            return Err("Een vast vak heeft geen vleugel".into());
        }
        let profile = profile.filter(|p| !p.id.is_empty());
        match rail {
            "top" => cell.sash_top_profile = profile,
            "bottom" => cell.sash_bottom_profile = profile,
            _ => return Err(format!("Onbekende regel: {rail}")),
        }
        Ok(())
    }

    /// Members whose profile differs from the kozijn's profile set, as
    /// `(member, profile used, profile of the set)`. Empty without a set.
    pub fn profile_set_deviations(&self) -> Vec<(String, String, String)> {
        let Some(set) = self.frame.active_profile_set() else { return Vec::new() };
        let mut out = Vec::new();
        let mut check = |member: String, used: Option<&ProfileRef>, wanted: &ProfileRef| {
            let used = used.unwrap_or(&self.frame.profile);
            if !wanted.id.is_empty() && used.id != wanted.id {
                out.push((member, used.name.clone(), wanted.name.clone()));
            }
        };
        check("Kozijn bovendorpel".into(), self.frame.top_profile.as_ref(), &set.bovendorpel_profile);
        check("Kozijn stijl links".into(), self.frame.left_profile.as_ref(), &set.stijl_profile);
        check("Kozijn stijl rechts".into(), self.frame.right_profile.as_ref(), &set.stijl_profile);
        check("Kozijn onderdorpel".into(), self.frame.bottom_profile.as_ref(), &set.onderdorpel_profile);
        let catalog = |p: &ProfileRef| crate::profile::DividerArticle::CATALOG.iter().any(|a| a.id == p.id);
        for (i, d) in self.grid.columns.iter().enumerate().skip(1) {
            if let Some(p) = d.divider_profile.as_ref().filter(|p| !catalog(p) || catalog(&set.tussenstijl_profile)) {
                check(format!("Tussenstijl {i}"), Some(p), &set.tussenstijl_profile);
            }
        }
        for (i, d) in self.grid.rows.iter().enumerate().skip(1) {
            if let Some(p) = d.divider_profile.as_ref().filter(|p| !catalog(p) || catalog(&set.tussendorpel_profile)) {
                check(format!("Tussendorpel {i}"), Some(p), &set.tussendorpel_profile);
            }
        }
        for (i, cell) in self.cells.iter().enumerate().filter(|(_, c)| c.panel_type.is_operable()) {
            let Some(sash) = &cell.sash_profile else { continue };
            let wanted = cell.template_sash(set);
            if sash.id != wanted.id {
                check(format!("Vak {} vleugel", i + 1), Some(sash), wanted);
                continue;
            }
            let (top, bottom) = set.sash_rail_profiles(cell.panel_type == PanelType::Door);
            for (name, used, wanted) in [
                ("bovenregel", &cell.sash_top_profile, top),
                ("onderregel", &cell.sash_bottom_profile, bottom),
            ] {
                let used = used.as_ref().unwrap_or(sash);
                check(format!("Vak {} {name}", i + 1), Some(used), wanted.unwrap_or(sash));
            }
        }
        out
    }

    pub fn update_cell_sash_profile(
        &mut self,
        cell_index: usize,
        profile: ProfileRef,
        sash_width: f64,
        sash_depth: f64,
        snapshot: Option<crate::profile::ProfileSnapshot>,
    ) -> Result<(), String> {
        let cell = self.cells.get(cell_index).ok_or("Cel niet gevonden")?;
        let inward_article = crate::glazing_fit::inward_window_frame(&profile.id).is_some();
        if inward_article && !cell.accepts_inward_window_sash() {
            return Err(format!("Vleugelprofiel '{}' is voor een binnendraaiend raam", profile.name));
        }
        let frame_snapshot = self.frame.profile_snapshot.as_ref().or_else(|| {
            crate::glazing_fit::catalog_snapshot(&self.frame.profile.id, &self.frame.material)
        });
        if !crate::glazing_fit::system_profile_pair_compatible(
            &self.frame.material,
            &self.frame.profile.id,
            frame_snapshot,
            &profile.id,
            snapshot.as_ref(),
        ) {
            return Err(format!(
                "Vleugelprofiel '{}' hoort niet bij profielsysteem '{}'",
                profile.name, self.frame.profile.name,
            ));
        }
        // A supplier article has one cross section, including when an older
        // client sends the system frame dimensions along with its selection.
        let article = inward_article.then(|| crate::glazing_fit::catalog_snapshot(&profile.id, &self.frame.material)).flatten();
        let sash_width = article.and_then(|p| p.sash_face_width).unwrap_or(sash_width);
        let sash_depth = article.and_then(|p| p.sash_build_depth).unwrap_or(sash_depth);
        let cell = &mut self.cells[cell_index];
        if self.frame.material.is_profile_system()
            && cell.sash_profile.as_ref().unwrap_or(&self.frame.profile).id != profile.id
        {
            cell.glaslat = None;
        }
        cell.sash_profile = Some(profile);
        cell.sash_profile_snapshot = snapshot;
        // Another sash article drops rails chosen for the previous one; the
        // set's own sash gets the set's rails back.
        cell.assign_sash_rails(self.frame.active_profile_set());
        if sash_width.is_finite() && sash_width > 0.0 {
            cell.sash_width = Some(sash_width);
        }
        if sash_depth.is_finite() && sash_depth > 0.0 {
            cell.sash_depth = Some(sash_depth);
        }
        Ok(())
    }

    pub fn divider_face_width(&self, vertical: bool, index: usize) -> f64 {
        let divisions = if vertical {
            &self.grid.columns
        } else {
            &self.grid.rows
        };
        divisions
            .get(index + 1)
            .and_then(|d| d.divider_width)
            .unwrap_or(self.frame.frame_width)
    }

    /// Face width of the frame system's standard mullion/transom.
    pub fn default_divider_width(&self) -> f64 {
        let frame = &self.frame;
        if frame.material.is_profile_system() {
            let valid = |p: &crate::profile::ProfileSnapshot| {
                p.divider_face_width.filter(|w| w.is_finite() && *w > 0.)
            };
            frame.profile_snapshot.as_ref().and_then(valid)
                .or_else(|| crate::glazing_fit::catalog_snapshot(&frame.profile.id, &frame.material).and_then(valid))
                .unwrap_or(frame.frame_width)
        } else {
            frame.frame_width
        }
    }

    /// The vakken as they are made, with their index: the cells of the grid, or
    /// the leaves of the free layout. An area outside the frame is no vak.
    pub fn vakken(&self) -> Vec<(usize, Cell)> {
        let Some(tree) = &self.layout else {
            return self.cells.iter().cloned().enumerate().collect();
        };
        let leaves = tree.leaves();
        let aligned = leaves.len() == self.cells.len();
        leaves.into_iter().enumerate().filter(|(_, v)| !v.is_buiten())
            .map(|(i, v)| (i, v.to_cell(self.cells.get(i).filter(|_| aligned), &self.frame)))
            .collect()
    }

    pub fn layout_divider_width(&self) -> f64 {
        match self.frame.shape.shape_type {
            ShapeType::Round | ShapeType::Arched | ShapeType::ArchedTrapezoid => self.default_divider_width(),
            _ => self.frame.frame_width,
        }
    }

    /// A family name alone cannot identify stock of a different section or a project-specific article.
    pub(crate) fn system_divider_article(&self, division: Option<&GridDivision>, width: f64) -> Option<&'static crate::profile::DividerArticle> {
        let frame = &self.frame;
        let stock = division.and_then(|d| d.divider_profile.as_ref());
        let depth = division.and_then(|d| d.divider_depth).unwrap_or(frame.frame_depth);
        crate::profile::DividerArticle::CATALOG.iter().find(|a| {
            a.frame == frame.profile.id && a.material == frame.material
                && (width - a.width).abs() < 1e-6 && (depth - a.depth).abs() < 1e-6
                && !frame.member_profiles.contains_key(a.id) && !frame.member_profiles.contains_key(&frame.profile.id)
                && stock.is_none_or(|p| p.id == a.id || p.id == a.frame || p.id == "wood-meranti-67x114")
        })
    }

    fn new_grid_divider(&self, size: f64, width: f64, vertical: bool) -> GridDivision {
        // The kozijn's profile set names the mullion / transom; a catalogue
        // T-article is still resolved from the frame system below.
        let from_set = self.frame.active_profile_set()
            .map(|set| if vertical { &set.tussenstijl_profile } else { &set.tussendorpel_profile })
            .filter(|p| !p.id.is_empty()
                && !crate::profile::DividerArticle::CATALOG.iter().any(|a| a.id == p.id));
        GridDivision { path: Vec::new(),
            size,
            divider_profile: Some(if let Some(article) = self.system_divider_article(None, width) {
                article.reference()
            } else if let Some(profile) = from_set {
                profile.clone()
            } else if self.frame.material.is_profile_system() {
                self.frame.profile.clone()
            } else {
                ProfileRef::default_divider()
            }),
            divider_width: (width != self.frame.frame_width).then_some(width),
            divider_depth: None,
        }
    }

    /// Old grid splits stored a Meranti placeholder on system frames and
    /// reserved the frame width in the bay sizes. Restore the corresponding
    /// system section and refit the bays once on opening that project.
    fn restore_system_dividers(&mut self) {
        if !self.frame.material.is_profile_system() || self.recovered_from_ifc {
            return;
        }
        let standard = self.default_divider_width();
        let article = self.system_divider_article(None, standard);
        let placeholder = ProfileRef::default_divider();
        let mut resized = false;
        for d in self.grid.columns.iter_mut().skip(1).chain(self.grid.rows.iter_mut().skip(1)) {
            let inherited = d.divider_profile.as_ref().is_none_or(|p| {
                p.id == self.frame.profile.id || p.id == placeholder.id
            });
            if !inherited {
                continue;
            }
            if let Some(a) = article.filter(|a|
                (d.divider_width.unwrap_or(standard) - a.width).abs() < 1e-6 &&
                (d.divider_depth.unwrap_or(self.frame.frame_depth) - a.depth).abs() < 1e-6
            ) {
                d.divider_profile = Some(a.reference());
            } else if d.divider_profile.as_ref().is_none_or(|p| p.id == placeholder.id) {
                d.divider_profile = Some(self.frame.profile.clone());
            }
            if d.divider_width.is_none() && standard != self.frame.frame_width {
                d.divider_width = Some(standard);
                resized = true;
            }
        }
        if resized {
            self.fit_grid_to_frame();
        }
    }

    fn update_inherited_profiles(&mut self, previous: &ProfileRef, previous_material: &Material) {
        let presets = crate::template::builtin_sjablonen();
        let old = presets
            .iter()
            .find(|s| s.stijl_profile.id == previous.id && s.material == *previous_material);
        let new = presets.iter().find(|s| {
            s.stijl_profile.id == self.frame.profile.id && s.material == self.frame.material
        });
        let frame = &self.frame.profile;
        let replace = |slot: &mut Option<ProfileRef>,
                       before: Option<&ProfileRef>,
                       after: Option<&ProfileRef>| {
            if slot
                .as_ref()
                .is_some_and(|p| p.id == previous.id || before.is_some_and(|b| p.id == b.id))
            {
                *slot = Some(after.unwrap_or(frame).clone());
            }
        };
        if self.frame.top_material.is_none() {
            replace(
                &mut self.frame.top_profile,
                old.map(|s| &s.bovendorpel_profile),
                new.map(|s| &s.bovendorpel_profile),
            );
        }
        if self.frame.bottom_material.is_none() {
            replace(
                &mut self.frame.sill_profile,
                old.map(|s| &s.onderdorpel_profile),
                new.map(|s| &s.onderdorpel_profile),
            );
            replace(
                &mut self.frame.bottom_profile,
                old.map(|s| &s.onderdorpel_profile),
                new.map(|s| &s.onderdorpel_profile),
            );
        }
        if self.frame.left_material.is_none() {
            replace(&mut self.frame.left_profile, None, None);
        }
        if self.frame.right_material.is_none() {
            replace(&mut self.frame.right_profile, None, None);
        }
        for column in &mut self.grid.columns {
            let was_inherited = column.divider_profile.as_ref().is_some_and(|p| {
                p.id == previous.id || old.is_some_and(|s| p.id == s.tussenstijl_profile.id)
            });
            replace(
                &mut column.divider_profile,
                old.map(|s| &s.tussenstijl_profile),
                new.map(|s| &s.tussenstijl_profile),
            );
            if was_inherited {
                if old.is_some_and(|s| column.divider_depth == Some(s.frame_depth)) {
                    column.divider_depth = None;
                }
                let width = new
                    .and_then(|s| {
                        crate::glazing_fit::catalog_snapshot(&s.tussenstijl_profile.id, &s.material)
                    })
                    .and_then(|p| p.divider_face_width)
                    .unwrap_or(self.frame.frame_width);
                column.divider_width =
                    ((width - self.frame.frame_width).abs() > 1e-6).then_some(width);
            }
        }
        for row in &mut self.grid.rows {
            let was_inherited = row.divider_profile.as_ref().is_some_and(|p| {
                p.id == previous.id || old.is_some_and(|s| p.id == s.tussendorpel_profile.id)
            });
            replace(
                &mut row.divider_profile,
                old.map(|s| &s.tussendorpel_profile),
                new.map(|s| &s.tussendorpel_profile),
            );
            if was_inherited {
                if old.is_some_and(|s| row.divider_depth == Some(s.frame_depth)) {
                    row.divider_depth = None;
                }
                let width = new
                    .and_then(|s| {
                        crate::glazing_fit::catalog_snapshot(
                            &s.tussendorpel_profile.id,
                            &s.material,
                        )
                    })
                    .and_then(|p| p.divider_face_width)
                    .unwrap_or(self.frame.frame_width);
                row.divider_width =
                    ((width - self.frame.frame_width).abs() > 1e-6).then_some(width);
            }
        }
        for cell in &mut self.cells {
            let inherited_carrier = cell.sash_profile.as_ref().is_none_or(|p| p.id == previous.id);
            if *previous_material != self.frame.material
                || !cell.panel_type.is_operable()
                || inherited_carrier
            {
                cell.glaslat = None;
            }
            if !cell.panel_type.is_operable() {
                continue;
            }
            let old_sash = old.map(|s| {
                if cell.panel_type == PanelType::Door {
                    &s.deurhout_profile
                } else {
                    &s.raamhout_profile
                }
            });
            let selected = cell.sash_profile.as_ref();
            let belongs_to_old_frame = selected
                .and_then(|p| crate::glazing_fit::inward_window_frame(&p.id))
                .is_some_and(|id| id == previous.id && id != self.frame.profile.id);
            let inherited = cell.sash_profile_snapshot.is_none()
                && selected.is_none_or(|p| p.id == previous.id || old_sash.is_some_and(|s| s.id == p.id));
            if belongs_to_old_frame || inherited {
                cell.glaslat = None;
                cell.assign_default_sash(&self.frame, new);
            }
        }
    }

    /// Quick edits carry no stock until resolved against the actual frame template.
    pub fn resolve_missing_sashes(&mut self) {
        for c in &mut self.cells {
            if c.panel_type.is_operable() && c.sash_profile.is_none() && c.sash_profile_snapshot.is_none() && c.sash_width.is_none() && c.sash_depth.is_none(){
                c.change_panel_type(c.panel_type,&self.frame);
            }
        }
    }

    /// Re-fit the grid to the current frame (outer size + frame width) while
    /// keeping the invariant Σ(vakken) + (n−1)·frame_width = binnenmaat — the
    /// same one `add_column`/`add_row` establish. Callers change
    /// `outer_*`/`frame_width` first, then call this. Scaling the vakken by
    /// new_inner/old_inner alone ignores the tussenstijlen and drifts (1200 →
    /// 1210 mm is already 0,63 mm off), which the IFC preflight rejects.
    pub fn fit_grid_to_frame(&mut self) {
        let fw = self.frame.frame_width;
        let cols_target = self.inner_width()
            - self
                .grid
                .columns
                .iter()
                .skip(1)
                .map(|c| c.divider_width.unwrap_or(fw))
                .sum::<f64>();
        let rows_target = self.inner_height()
            - self
                .grid
                .rows
                .iter()
                .skip(1)
                .map(|r| r.divider_width.unwrap_or(fw))
                .sum::<f64>();
        let mut cols: Vec<f64> = self.grid.columns.iter().map(|c| c.size).collect();
        let mut rows: Vec<f64> = self.grid.rows.iter().map(|r| r.size).collect();
        fit_sizes(&mut cols, cols_target, &[]);
        fit_sizes(&mut rows, rows_target, &[]);
        for (c, s) in self.grid.columns.iter_mut().zip(cols) {
            c.size = s;
        }
        for (r, s) in self.grid.rows.iter_mut().zip(rows) {
            r.size = s;
        }
    }

    /// Apply explicit vak sizes (typed by the user) and restore the grid
    /// invariant by letting the vakken the user did NOT touch absorb the
    /// difference, so a typed value stays exactly as typed.
    pub fn set_grid_sizes_fitted(&mut self, column_sizes: &[f64], row_sizes: &[f64]) {
        let fw = self.frame.frame_width;
        let cols_target = self.inner_width()
            - self
                .grid
                .columns
                .iter()
                .skip(1)
                .map(|d| d.divider_width.unwrap_or(fw))
                .sum::<f64>();
        let rows_target = self.inner_height()
            - self
                .grid
                .rows
                .iter()
                .skip(1)
                .map(|d| d.divider_width.unwrap_or(fw))
                .sum::<f64>();
        let apply = |current: Vec<f64>, wanted: &[f64], target: f64| -> Vec<f64> {
            let mut sizes = current.clone();
            let mut pinned = vec![false; sizes.len()];
            for (i, s) in sizes.iter_mut().enumerate() {
                if let Some(&w) = wanted.get(i) {
                    let w = w.max(100.0); // minimum 100mm
                    if (w - current[i]).abs() > 1e-6 {
                        pinned[i] = true;
                    }
                    *s = w;
                }
            }
            fit_sizes(&mut sizes, target, &pinned);
            sizes
        };
        let cols = apply(
            self.grid.columns.iter().map(|c| c.size).collect(),
            column_sizes,
            cols_target,
        );
        let rows = apply(
            self.grid.rows.iter().map(|r| r.size).collect(),
            row_sizes,
            rows_target,
        );
        for (c, s) in self.grid.columns.iter_mut().zip(cols) {
            c.size = s;
        }
        for (r, s) in self.grid.rows.iter_mut().zip(rows) {
            r.size = s;
        }
    }

    /// Place a full-width divider with its centre on an elevation coordinate.
    /// Retain the displayed edges of every existing bay, including old grids
    /// whose row weights were distributed below the spring line.
    pub fn add_divider_in_elevation(&mut self, horizontal: bool, position: f64) {
        if !position.is_finite() || self.layout.is_some() {
            return;
        }
        let geometry = crate::geometry::compute_2d_geometry(self);
        let width = self.frame.frame_width;
        let half_divider = self.default_divider_width() / 2.;
        let (bars, sizes, end) = if horizontal {
            (
                &geometry.h_dividers,
                &self.grid.rows,
                self.frame.outer_height - width,
            )
        } else {
            (
                &geometry.v_dividers,
                &self.grid.columns,
                self.frame.outer_width - width,
            )
        };
        if sizes.len() != bars.len() + 1
            || sizes.iter().any(|s| !s.size.is_finite() || s.size <= 0.0)
        {
            return;
        }
        let mut cursor = width;
        let mut split = None;
        let mut spans = Vec::with_capacity(sizes.len() + 1);
        for i in 0..=bars.len() {
            let (next, thickness) = bars.get(i).map_or((end, 0.0), |r| {
                if horizontal {
                    (r.y, r.height)
                } else {
                    (r.x, r.width)
                }
            });
            let before = position - half_divider - cursor;
            let after = next - position - half_divider;
            if before > 0.0 && after > 0.0 {
                split = Some(i);
                spans.extend([before, after]);
            } else {
                spans.push(next - cursor);
            }
            cursor = next + thickness;
        }
        let Some(i) = split else {
            return;
        };
        // Let the existing split preserve cell data, part IDs and profile references.
        let split_at = sizes[..i].iter().map(|s| s.size).sum::<f64>() + sizes[i].size / 2.0;
        let divisions = if horizontal {
            self.add_row(split_at);
            self.grid.rows_from_day = true;
            &mut self.grid.rows
        } else {
            self.add_column(split_at);
            &mut self.grid.columns
        };
        for (division, span) in divisions.iter_mut().zip(spans) {
            division.size = span;
        }
    }

    /// Add a vertical divider (creates a new column). Its article face width
    /// is subtracted proportionally from the
    /// two new column sizes so that Σ(kolommen) + Σ(tussenstijlen) stays
    /// exactly the binnenmaat — the level-1 dimension chain keeps adding up
    /// to the buitenwerkse maat and the last vak no longer runs underneath
    /// the stijl.
    pub fn add_column(&mut self, position: f64) {
        let divider_w = self.default_divider_width();
        let total_existing: f64 = self.grid.columns.iter().map(|c| c.size).sum();

        if position > 0.0 && position < total_existing {
            let mut accumulated = 0.0;
            for i in 0..self.grid.columns.len() {
                let col_end = accumulated + self.grid.columns[i].size;
                if position > accumulated && position < col_end {
                    if self.frame.material.is_profile_system() && self.grid.columns[i].size <= divider_w {
                        return;
                    }
                    self.materialize_part_ids();
                    let old_cols = self.grid.columns.len();
                    let rows = self.grid.rows.len();
                    let mut left = position - accumulated;
                    let mut right = col_end - position;
                    // Reserve room for the divider itself: shrink both halves
                    // proportionally.
                    let span = left + right;
                    if span > divider_w {
                        let scale = (span - divider_w) / span;
                        left *= scale;
                        right *= scale;
                    }
                    self.grid.columns[i].size = left;
                    self.grid.columns.insert(i + 1, self.new_grid_divider(right, divider_w, true));
                    self.part_ids.columns.insert(i + 1, Uuid::new_v4());
                    let old_cells = std::mem::take(&mut self.cells);
                    let old_ids = std::mem::take(&mut self.part_ids.cells);
                    for row in 0..rows {
                        for col in 0..old_cols {
                            self.cells.push(old_cells[row * old_cols + col].clone());
                            self.part_ids.cells.push(old_ids[row * old_cols + col]);
                            if col == i {
                                self.cells.push(Cell::default());
                                self.part_ids.cells.push(Uuid::new_v4());
                            }
                        }
                    }
                    break;
                }
                accumulated = col_end;
            }
        }
    }

    /// Add a horizontal divider (creates a new row). The new tussendorpel
    /// occupies its article face width, subtracted proportionally from the two new
    /// row sizes — see `add_column` for the invariant.
    pub fn add_row(&mut self, position: f64) {
        let divider_w = self.default_divider_width();
        let total_existing: f64 = self.grid.rows.iter().map(|r| r.size).sum();

        if position > 0.0 && position < total_existing {
            let mut accumulated = 0.0;
            for i in 0..self.grid.rows.len() {
                let row_end = accumulated + self.grid.rows[i].size;
                if position > accumulated && position < row_end {
                    if self.frame.material.is_profile_system() && self.grid.rows[i].size <= divider_w {
                        return;
                    }
                    self.materialize_part_ids();
                    let cols = self.grid.columns.len();
                    let old_rows = self.grid.rows.len();
                    let mut top = position - accumulated;
                    let mut bottom = row_end - position;
                    // Reserve room for the divider itself (see add_column).
                    let span = top + bottom;
                    if span > divider_w {
                        let scale = (span - divider_w) / span;
                        top *= scale;
                        bottom *= scale;
                    }
                    self.grid.rows[i].size = top;
                    self.grid.rows.insert(i + 1, self.new_grid_divider(bottom, divider_w, false));
                    self.part_ids.rows.insert(i + 1, Uuid::new_v4());
                    let old_cells = std::mem::take(&mut self.cells);
                    let old_ids = std::mem::take(&mut self.part_ids.cells);
                    for row in 0..old_rows {
                        for col in 0..cols {
                            self.cells.push(old_cells[row * cols + col].clone());
                            self.part_ids.cells.push(old_ids[row * cols + col]);
                        }
                        if row == i {
                            for _ in 0..cols {
                                self.cells.push(Cell::default());
                                self.part_ids.cells.push(Uuid::new_v4());
                            }
                        }
                    }
                    break;
                }
                accumulated = row_end;
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameOrnament {
    pub kind: FrameOrnamentKind,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub strokes: Vec<Vec<[f64; 2]>>,
    /// Center point in the front elevation, measured from the top-left (mm).
    pub x: f64,
    pub y: f64,
    /// Motif size in mm.
    #[serde(default = "default_ornament_size")]
    pub size: f64,
    #[serde(default)]
    pub rotation: f64,
}

fn default_ornament_size() -> f64 { 80.0 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FrameOrnamentKind {
    Rosette,
    Foliate,
    Quatrefoil,
    Scrollwork,
    Iris,
    Drawn,
}

/// An ornamental part of a frame (#17): a piece of timber of its own, fixed
/// to the frame outside the daylight opening.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrimPart {
    #[serde(default = "Uuid::new_v4")]
    pub id: Uuid,
    pub kind: TrimKind,
    /// What the user calls it; empty: the name of its kind.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// The timber it is made of, as the user names it (`meranti`, `eiken`).
    pub material: String,
    /// The blank it is cut from: its size in the elevation and its thickness
    /// from the face of the frame outward, in mm.
    pub width_mm: f64,
    pub height_mm: f64,
    pub thickness_mm: f64,
    /// Its top-left corner in the front elevation, in mm from the top-left of
    /// the frame. A cap above the frame has a negative `y`.
    pub x: f64,
    pub y: f64,
    /// How many equal ones there are (two consoles); the place is the first's.
    #[serde(default = "one")]
    pub quantity: u32,
    /// The outline it is sawn to, in shares of the blank (0..1, y down);
    /// empty: the whole blank.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outline: Vec<[f64; 2]>,
}

fn one() -> u32 { 1 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrimKind {
    /// Kap: the carved head above the frame.
    Cap,
    /// Kroonlijst: the moulded cornice on top.
    Cornice,
    /// Console: a bracket under the sill or the cornice.
    Console,
    /// Rozet: a turned or carved boss.
    Rosette,
    /// Sierlijst: a moulding along a member.
    Moulding,
    /// Onderstuk: the carved apron under the sill.
    Apron,
}

impl TrimKind {
    pub fn label_nl(self) -> &'static str {
        match self {
            Self::Cap => "Kap",
            Self::Cornice => "Kroonlijst",
            Self::Console => "Console",
            Self::Rosette => "Rozet",
            Self::Moulding => "Sierlijst",
            Self::Apron => "Onderstuk",
        }
    }
}

impl Kozijn {
    /// Sets or takes away the binnenboog (#17): the first transom of an
    /// arched frame parallel to the head, `offset_mm` under its day line.
    /// Nothing changes when the frame cannot carry one.
    pub fn set_inner_arch(&mut self, offset_mm: Option<f64>) -> Result<(), String> {
        self.set_inner_arch_as(offset_mm, false)
    }

    /// Choose the joint of one corner of a free contour, a trapezium or a
    /// triangle; `None` gives the corner the joint that suits it.
    pub fn set_free_corner(&mut self, corner: usize, kind: Option<crate::curved_timber::FreeJointKind>) -> Result<(), String> {
        use crate::curved_timber::{free_corners, FreeCornerChoice, FreeJointKind};
        let corners = free_corners(&self.frame);
        let found = corners.get(corner).ok_or("Deze hoek bestaat niet in het kozijn")?;
        if kind == Some(FreeJointKind::PenSlis) && !found.tenon_possible {
            return Err("Pen-en-gat kan alleen waar twee rechte delen onder 45 tot 135 graden samenkomen".into());
        }
        self.frame.shape.free_corners.retain(|c| c.corner != corner);
        if let Some(kind) = kind.filter(|k| *k != found.usual) {
            self.frame.shape.free_corners.push(FreeCornerChoice { corner, kind });
        }
        Ok(())
    }

    /// As [`Kozijn::set_inner_arch`]; with `legs` a hoefijzer: the binnenboog
    /// comes down as two stiles of its own onto the sill, and the light round
    /// it is one U. A hoefijzer asks for one column and two rows.
    /// Sets how the verticaal schuifraam of a cell is divided: the height of
    /// the middle of its wisseldorpel above the sill (None = halfway up) and
    /// whether the upper sash is fixed. Refused where the cell is no
    /// verticaal schuifraam or a sash would have no day left.
    pub fn set_cell_sash_window(&mut self, cell_index: usize, meeting_rail_mm: Option<f64>, upper_fixed: bool) -> Result<(), String> {
        let width = self.cells.get(cell_index).and_then(|c| c.sash_window.as_ref()).and_then(|s| s.meeting_rail_width_mm);
        self.set_cell_sash_window_with(cell_index, meeting_rail_mm, upper_fixed, width)
    }

    /// As [`Kozijn::set_cell_sash_window`], with the face width of the
    /// wisseldorpels (None = the usual 40 mm).
    pub fn set_cell_sash_window_with(&mut self, cell_index: usize, meeting_rail_mm: Option<f64>, upper_fixed: bool, meeting_rail_width_mm: Option<f64>) -> Result<(), String> {
        if let Some(width) = meeting_rail_width_mm {
            if !width.is_finite() || !(20.0..=120.0).contains(&width) {
                return Err("Wisseldorpel: de breedte ligt tussen 20 en 120 mm".into());
            }
        }
        let cell = self.cells.get(cell_index).ok_or("Vak niet gevonden")?;
        if cell.panel_type != PanelType::SashWindow {
            return Err("Wisseldorpel: dit vak is geen verticaal schuifraam".into());
        }
        if let Some(height) = meeting_rail_mm {
            if !height.is_finite() || height <= 0.0 {
                return Err("Wisseldorpel: geef de hoogte boven de onderdorpel in mm".into());
            }
            // the geometry keeps a day in both sashes; say so where it had to move the rail
            let before = self.cells[cell_index].sash_window.replace(SashWindow { meeting_rail_mm: Some(height), upper_fixed, meeting_rail_width_mm });
            let geometry = crate::geometry::compute_2d_geometry(self);
            let placed = geometry.cell_rects.iter().find(|c| c.cell_index == cell_index).and_then(|c| {
                let (upper, lower) = (c.fit.as_ref()?.sash_outer.as_ref()?, c.second_fit.as_ref()?.sash_outer.as_ref()?);
                let middle = (upper.y + upper.height + lower.y) / 2.0;
                Some((lower.y + lower.height - middle, lower.height.min(upper.height)))
            });
            match placed {
                Some((at, _)) if (at - height).abs() < 0.5 => {}
                Some((at, _)) => {
                    self.cells[cell_index].sash_window = before;
                    return Err(format!("Wisseldorpel: op {height:.0} mm blijft er in een van de ramen geen glas over. De dichtstbijzijnde hoogte is {at:.0} mm"));
                }
                None => {
                    self.cells[cell_index].sash_window = before;
                    return Err("Wisseldorpel: dit vak is te klein voor twee ramen".into());
                }
            }
            return Ok(());
        }
        self.cells[cell_index].sash_window = (upper_fixed || meeting_rail_width_mm.is_some()).then(|| SashWindow { meeting_rail_mm: None, upper_fixed, meeting_rail_width_mm });
        Ok(())
    }

    /// Gives the mullions of an arched kozijn an S-bend (zweepslag) that
    /// swings `amplitude_mm` off the straight line both ways, or makes them
    /// straight again. Refused where it cannot be made; the kozijn is then
    /// left as it was.
    pub fn set_whiplash(&mut self, amplitude_mm: Option<f64>) -> Result<(), String> {
        let least = crate::curved_timber::WHIPLASH_MIN_AMPLITUDE_MM;
        if amplitude_mm.is_some_and(|a| !a.is_finite() || a < least) {
            return Err(format!("Zweepslag: de uitslag is ten minste {least} mm"));
        }
        let was = self.clone();
        self.grid.whiplash = amplitude_mm;
        self.bend_mullions("Zweepslag").inspect_err(|_| *self = was)
    }

    /// Gives mullion `index` the centre line through `points`, or makes it
    /// straight again without points. Each point is how far it lies to the
    /// right of the straight mullion (mm) and its share of the height, 0 at
    /// the head and 1 at the sill. Refused where it cannot be made; the
    /// kozijn is then left as it was.
    pub fn set_mullion_path(&mut self, index: usize, points: &[[f64; 2]]) -> Result<(), String> {
        if points.iter().flatten().any(|v| !v.is_finite()) {
            return Err("Tussenstijl: ongeldig punt".into());
        }
        if index + 1 >= self.grid.columns.len() {
            return Err("Tussenstijl: deze stijl bestaat niet".into());
        }
        let was = self.clone();
        let straight = points.iter().all(|p| p[0].abs() < 0.5);
        self.grid.columns[index + 1].path = if straight { Vec::new() } else { points.to_vec() };
        self.bend_mullions("Tussenstijl").inspect_err(|_| *self = was)
    }

    /// Settles the outline of the frame for its mullions and checks that they
    /// can be made. A rectangular frame with a bent mullion is worked out as a
    /// free contour of four sides, and becomes a rectangle again without one.
    fn bend_mullions(&mut self, what: &str) -> Result<(), String> {
        let (w, h) = (self.frame.outer_width, self.frame.outer_height);
        let corners = vec![[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]];
        let shape = &mut self.frame.shape;
        if self.grid.whiplash.is_none() && self.grid.columns.iter().all(|c| c.path.is_empty()) {
            if shape.shape_type == ShapeType::Polygon && shape.polygon_points.as_ref() == Some(&corners) {
                shape.shape_type = ShapeType::Rectangular;
                shape.polygon_points = None;
                shape.free_corners.clear();
            }
            return Ok(());
        }
        if shape.shape_type == ShapeType::Rectangular {
            shape.shape_type = ShapeType::Polygon;
            shape.polygon_points = Some(corners);
        }
        match crate::geometry::compute_2d_geometry(self).mullion_issue {
            Some(why) => Err(format!("{what} past niet: {why}")),
            None => Ok(()),
        }
    }

    /// New outside dimensions: a free contour grows along, and the vakken are
    /// fitted to the new day.
    pub fn resize(&mut self, width: f64, height: f64) {
        let (dx, dy) = (width / self.frame.outer_width, height / self.frame.outer_height);
        if self.frame.shape.shape_type == ShapeType::Polygon && dx.is_finite() && dy.is_finite() && dx > 0.0 && dy > 0.0 {
            for p in self.frame.shape.polygon_points.iter_mut().flatten() {
                *p = [p[0] * dx, p[1] * dy];
            }
        }
        self.frame.outer_width = width;
        self.frame.outer_height = height;
        self.fit_grid_to_frame();
    }

    /// Turns the first transom of an arched kozijn into a row of small round
    /// arches, one over each column (vorktracering), or back into a straight
    /// transom. Refused where the arches cannot be made; the kozijn is then
    /// left as it was.
    pub fn set_sub_arches(&mut self, on: bool) -> Result<(), String> {
        if !on {
            self.grid.sub_arches = false;
            return Ok(());
        }
        if self.grid.whiplash.is_some() {
            return Err("Vorktracering: niet samen met een zweepslag; zet die eerst uit".into());
        }
        if self.frame.shape.shape_type != ShapeType::Arched {
            return Err("Vorktracering: alleen in een getoogd kozijn".into());
        }
        if self.frame.material.is_profile_system() {
            return Err("Vorktracering: alleen in een houten kozijn".into());
        }
        if self.layout.is_some() {
            return Err("Vorktracering: niet in de vrije indeling".into());
        }
        if self.grid.rows.len() < 2 {
            return Err("Vorktracering: zet eerst een tussendorpel in het kozijn; die wordt de rij boogjes".into());
        }
        let before = (self.grid.sub_arches, self.grid.inner_arch_offset.take(), std::mem::take(&mut self.grid.inner_arch_legs));
        self.grid.sub_arches = true;
        if !crate::geometry::compute_2d_geometry(self).inner_arch.is_some_and(|a| a.sub_arches) {
            (self.grid.sub_arches, self.grid.inner_arch_offset, self.grid.inner_arch_legs) = before;
            return Err("Vorktracering: de boogjes passen niet onder de boog. Zet de tussendorpel lager, of maak de kolommen smaller: boven elk boogje moet hout overblijven, en eronder een vak".into());
        }
        Ok(())
    }

    pub fn set_inner_arch_as(&mut self, offset_mm: Option<f64>, legs: bool) -> Result<(), String> {
        let Some(offset) = offset_mm else {
            self.grid.inner_arch_offset = None;
            self.grid.inner_arch_legs = false;
            return Ok(());
        };
        if !offset.is_finite() || offset < crate::curved_timber::INNER_ARCH_MIN_OFFSET_MM {
            return Err(format!(
                "Binnenboog: de afstand tot de boog is ten minste {} mm",
                crate::curved_timber::INNER_ARCH_MIN_OFFSET_MM
            ));
        }
        if self.frame.shape.shape_type != ShapeType::Arched {
            return Err("Binnenboog: alleen in een getoogd kozijn".into());
        }
        if self.frame.material.is_profile_system() {
            return Err("Binnenboog: alleen in een houten kozijn".into());
        }
        if self.layout.is_some() {
            return Err("Binnenboog: niet in de vrije indeling".into());
        }
        if self.grid.rows.len() < 2 {
            return Err("Binnenboog: zet eerst een tussendorpel in het kozijn; die wordt de binnenboog".into());
        }
        let arches_before = std::mem::take(&mut self.grid.sub_arches);
        let before = (self.grid.inner_arch_offset.replace(offset), std::mem::replace(&mut self.grid.inner_arch_legs, legs));
        let geometry = crate::geometry::compute_2d_geometry(self);
        if geometry.inner_arch.is_none() {
            (self.grid.inner_arch_offset, self.grid.inner_arch_legs) = before;
            self.grid.sub_arches = arches_before;
            if legs {
                return Err("Hoefijzer: op deze afstand blijft er binnen het hoefijzer geen vak over, of een tussenstijl of tussendorpel zit te dicht bij het hoefijzer; kies een kleinere afstand".into());
            }
            // the binnenboog shares the centre of the head: the flatter the head, the more room
            let most = crate::curved_contour::FrameCurve::new(&self.frame)
                .and_then(|curve| crate::curved_timber::InnerArch::max_offset(self, &curve, geometry.h_dividers.first().map_or(0.0, |h| h.height)))
                .unwrap_or(0.0)
                .floor();
            return Err(if most >= crate::curved_timber::INNER_ARCH_MIN_OFFSET_MM {
                format!("Binnenboog: op deze afstand bereikt hij de stijlen niet, of hij raakt de volgende tussendorpel. De afstand tot de boog is hier ten hoogste {most:.0} mm")
            } else {
                "Binnenboog: deze boog is te hoog voor een binnenboog die de stijlen bereikt; dat kan bij een vlakkere (getoogde) boog".into()
            });
        }
        Ok(())
    }

    /// Sets the glazing bars of cell `cell_index` from `json` (a
    /// [`crate::roeden::Roeden`], or `null` to take them away). Nothing
    /// changes when the pattern cannot be made or the cell does not exist.
    pub fn set_cell_roeden(&mut self, cell_index: usize, json: &str) -> Result<(), String> {
        let roeden: Option<crate::roeden::Roeden> =
            serde_json::from_str(json).map_err(|e| format!("Ongeldige roeden: {e}"))?;
        if let Some(pattern) = &roeden {
            pattern.check()?;
        }
        let cell = self.cells.get_mut(cell_index).ok_or("Cel niet gevonden")?;
        cell.roeden = roeden;
        Ok(())
    }

    /// Replaces the ornamental parts by those in `json` (a list of
    /// [`TrimPart`]). Nothing changes when one of them cannot be made: the
    /// error says which and why.
    pub fn set_trim_parts(&mut self, json: &str) -> Result<(), String> {
        let parts: Vec<TrimPart> =
            serde_json::from_str(json).map_err(|e| format!("Ongeldige sierdelen: {e}"))?;
        if parts.len() > 200 {
            return Err("Te veel sierdelen: ten hoogste 200 per kozijn".into());
        }
        if let Some((i, part)) = parts.iter().enumerate().find(|(_, p)| !p.is_valid()) {
            return Err(format!(
                "Sierdeel {} ({}) kan niet gemaakt worden: geef een breedte, hoogte en dikte groter dan nul, een materiaal en een aantal",
                i + 1,
                part.label()
            ));
        }
        if let Some((i, part, why)) = parts.iter().enumerate().find_map(|(i, p)| p.outline_problem().map(|why| (i, p, why))) {
            return Err(format!("Sierdeel {} ({}): {why}", i + 1, part.label()));
        }
        self.trim_parts = parts;
        Ok(())
    }
}

impl Kozijn {
    /// The parts that can be made, numbered as the production list numbers
    /// them (`S1`, `S2`, ...).
    pub fn made_trim_parts(&self) -> impl Iterator<Item = (usize, &TrimPart)> {
        self.trim_parts.iter().filter(|p| p.is_valid()).enumerate().map(|(i, p)| (i + 1, p))
    }

    /// The box of the frame with its ornamental parts, in the elevation:
    /// left, top, right and bottom in mm from the top-left of the frame.
    pub fn trim_extents(&self) -> [f64; 4] {
        let mut box_ = [0.0, 0.0, self.frame.outer_width, self.frame.outer_height];
        for (_, part) in self.made_trim_parts() {
            for x in part.places(self.frame.outer_width) {
                box_[0] = box_[0].min(x);
                box_[1] = box_[1].min(part.y);
                box_[2] = box_[2].max(x + part.width_mm);
                box_[3] = box_[3].max(part.y + part.height_mm);
            }
        }
        box_
    }
}

impl TrimPart {
    /// Its name on a list: the user's, else its kind's.
    pub fn label(&self) -> &str {
        match self.name.trim() {
            "" => self.kind.label_nl(),
            name => name,
        }
    }

    /// A part that can be made: every size a positive number, a place, a
    /// material and at least one of it.
    pub fn is_valid(&self) -> bool {
        [self.width_mm, self.height_mm, self.thickness_mm].iter().all(|v| v.is_finite() && *v > 0.0)
            && self.x.is_finite()
            && self.y.is_finite()
            && self.quantity >= 1
            && !self.material.trim().is_empty()
    }

    /// Where it is drawn: the x of its own place and, with two or more of it,
    /// of a second one mirrored about the centre line of a frame
    /// `frame_width` wide. A part on the centre line is drawn once; further
    /// copies are counted, not drawn.
    pub fn places(&self, frame_width: f64) -> Vec<f64> {
        let mirrored = frame_width - self.x - self.width_mm;
        if self.quantity >= 2 && (mirrored - self.x).abs() > 0.5 {
            vec![self.x, mirrored]
        } else {
            vec![self.x]
        }
    }

    /// The volume of the blanks, in dm3.
    pub fn volume_dm3(&self) -> f64 {
        self.width_mm * self.height_mm * self.thickness_mm * f64::from(self.quantity) / 1e6
    }
}

/// Scale `sizes` so they sum to `target`. Entries flagged in `pinned` keep
/// their value; only the others absorb the difference (proportionally). When
/// everything is pinned (or the free entries would go non-positive) all
/// entries are scaled instead, so the result is always positive and exact.
fn fit_sizes(sizes: &mut [f64], target: f64, pinned: &[bool]) {
    if sizes.is_empty() || target <= 0.0 {
        return;
    }
    let is_pinned = |i: usize| pinned.get(i).copied().unwrap_or(false);
    let pinned_sum: f64 = sizes
        .iter()
        .enumerate()
        .filter(|(i, _)| is_pinned(*i))
        .map(|(_, s)| *s)
        .sum();
    let free_sum: f64 = sizes
        .iter()
        .enumerate()
        .filter(|(i, _)| !is_pinned(*i))
        .map(|(_, s)| *s)
        .sum();
    let free_target = target - pinned_sum;
    if free_sum > 0.0 && free_target > 0.0 {
        let scale = free_target / free_sum;
        for (i, s) in sizes.iter_mut().enumerate() {
            if !is_pinned(i) {
                *s *= scale;
            }
        }
    } else {
        let sum: f64 = sizes.iter().sum();
        if sum > 0.0 {
            let scale = target / sum;
            for s in sizes.iter_mut() {
                *s *= scale;
            }
        }
    }
}

impl Frame {
    /// The kozijn's profile set while it still fits the frame: same material
    /// and, for a profile system, the same frame article.
    pub fn active_profile_set(&self) -> Option<&crate::template::KozijnSjabloon> {
        self.profile_set.as_ref().filter(|set| {
            set.material == self.material
                && (!self.material.is_profile_system() || set.stijl_profile.id == self.profile.id)
        })
    }
}

/// Frame definition (the outer border of the kozijn)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Frame {
    /// Project-defined sections, shared by all frames and rebuilt on load.
    /// Their single persisted source is Project::custom_profiles.
    #[serde(skip)]
    pub member_profiles:
        std::sync::Arc<std::collections::BTreeMap<String, crate::profile::ProfileDefinition>>,
    /// Overall outer width in mm
    pub outer_width: f64,
    /// Overall outer height in mm
    pub outer_height: f64,
    pub material: Material,
    pub profile: ProfileRef,
    pub sill_profile: Option<ProfileRef>,
    pub color_inside: String,
    pub color_outside: String,
    /// Frame member width (face width) in mm
    pub frame_width: f64,
    /// Frame member depth in mm
    pub frame_depth: f64,
    /// Resolved dimensions of the selected frame profile (sponning, glaslat,
    /// aanzichtbreedte), captured when the profile is chosen. `None` on
    /// pre-snapshot projects — drawing and checks fall back to the classic
    /// defaults. Skipped when absent so old payloads stay byte-identical.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_snapshot: Option<crate::profile::ProfileSnapshot>,
    /// Structured sill configuration (v1.3+)
    #[serde(default)]
    pub sill: Option<crate::sill::Sill>,
    /// Optional separate exterior lip. Frame dimensions exclude its projection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub perimeter_stop: Option<crate::perimeter_stop::StopProfile>,
    /// Per-member profile overrides (None = use default frame profile)
    #[serde(default)]
    pub top_profile: Option<ProfileRef>,
    #[serde(default)]
    pub bottom_profile: Option<ProfileRef>,
    #[serde(default)]
    pub left_profile: Option<ProfileRef>,
    #[serde(default)]
    pub right_profile: Option<ProfileRef>,
    /// The profile set (profielset) the kozijn's profiles come from. New
    /// dividers and sashes take the set's profile for their role; a member
    /// whose profile differs from the set is reported by the validation.
    /// `None` on older projects and on kozijnen built without a set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_set: Option<crate::template::KozijnSjabloon>,
    /// Frame shape (rectangular, arched, round)
    #[serde(default)]
    pub shape: FrameShape,
    /// Per-member material overrides (None = use default frame material)
    #[serde(default)]
    pub top_material: Option<Material>,
    #[serde(default)]
    pub bottom_material: Option<Material>,
    #[serde(default)]
    pub left_material: Option<Material>,
    #[serde(default)]
    pub right_material: Option<Material>,
    /// Corner joint configurations [top-left, top-right, bottom-left, bottom-right]
    #[serde(default)]
    pub corner_joints: Vec<crate::joint::Joint>,
    /// `true` once the user has explicitly saved corner joints (set by the
    /// update_corner_joints commands). `Kozijn::new` auto-populates
    /// `corner_joints` with four defaults, so the values alone cannot tell a
    /// deliberate "pen/slis, stijl doorlopend" apart from "never touched";
    /// this flag can. `false` on old .ofs files, which keeps the historic
    /// sentinel fallback (`crate::joint::effective_corner_joints`).
    #[serde(default)]
    pub joints_configured: bool,
    /// Corner joint of every timber sash in this frame (all four corners).
    /// `None` keeps the historic rule: stiles run through, rails between.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sash_joint: Option<crate::joint::Joint>,
    /// Edge configurations [left, right, top, bottom] — wall connection details
    #[serde(default)]
    pub edges: Vec<crate::edge::EdgeConfig>,
    /// The wall the frame stands in and who delivers which part of the connection
    #[serde(default)]
    pub aansluiting: crate::edge::Aansluiting,
}

/// Frame shape definition for arched/round kozijnen
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct FrameShape {
    pub shape_type: ShapeType,
    /// Arch radius in mm (for arched shape)
    #[serde(default)]
    pub arch_radius: Option<f64>,
    /// Arch rise height above the rectangular top in mm
    #[serde(default)]
    pub arch_height: Option<f64>,
    /// Trapezoid: top width (can differ from outer_width)
    #[serde(default)]
    pub top_width: Option<f64>,
    /// Trapezoid: left stile angle in degrees (90 = vertical)
    #[serde(default)]
    pub left_angle: Option<f64>,
    /// Trapezoid: right stile angle in degrees (90 = vertical)
    #[serde(default)]
    pub right_angle: Option<f64>,
    /// Elliptical: horizontal radius in mm (the shape itself always fills the outer size)
    #[serde(default)]
    pub ellipse_rx: Option<f64>,
    /// Elliptical: vertical radius in mm (the shape itself always fills the outer size)
    #[serde(default)]
    pub ellipse_ry: Option<f64>,
    /// Polygon: custom polygon points [[x,y], ...] in mm (for Polygon shape)
    #[serde(default)]
    pub polygon_points: Option<Vec<[f64; 2]>>,
    /// Triangle: apex horizontal offset from center in mm (for Triangle shape)
    #[serde(default)]
    pub apex_offset: Option<f64>,
    /// The joint chosen for a corner of a free contour, a trapezium or a
    /// triangle; a corner not named here gets the joint that suits it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub free_corners: Vec<crate::curved_timber::FreeCornerChoice>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ShapeType {
    #[default]
    Rectangular,
    Arched, // getoogde bovendorpel (segmentboog)
    Round,  // volledig rond (cirkel)
    Elliptical,
    Trapezoid,       // schuine stijl(en) of dorpel
    ArchedTrapezoid, // boog + schuine stijlen gecombineerd (CNCware-stijl)
    Triangle,        // driehoekig kozijn
    Polygon,         // vrije veelhoek
}

/// Grid subdivision — columns (vertical) and rows (horizontal)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Grid {
    /// Absolute row sizes from the top of the day. Older arched grids use
    /// relative sizes below the spring until a divider is placed or dragged.
    #[serde(default, skip_serializing_if = "is_false")]
    pub rows_from_day: bool,
    /// Binnenboog (#17): the first transom of an arched frame runs parallel
    /// to the head, this far under its day line (mm), instead of straight
    /// across. `None`: a straight transom.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inner_arch_offset: Option<f64>,
    /// Hoefijzer (#17): the binnenboog comes down as two stiles of its own
    /// instead of ending on the jambs.
    #[serde(default, skip_serializing_if = "is_false")]
    pub inner_arch_legs: bool,
    /// Vorktracering (#17): the first transom of an arched frame becomes a
    /// small round arch over each column; the mullions run on to the head.
    #[serde(default, skip_serializing_if = "is_false")]
    pub sub_arches: bool,
    /// Zweepslag (#17): the mullions of an arched frame without a transom
    /// run as an S, this far (mm) off the straight line both ways.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub whiplash: Option<f64>,
    pub columns: Vec<GridDivision>,
    pub rows: Vec<GridDivision>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GridDivision {
    /// Size in mm
    pub size: f64,
    /// Divider profile (None for first column/row since there's no divider before it)
    pub divider_profile: Option<ProfileRef>,
    /// Face width of the selected divider article, in mm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub divider_width: Option<f64>,
    /// Build depth of the selected divider article, in mm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub divider_depth: Option<f64>,
    /// The centre line of a bent divider before this column: points from the
    /// top of the day to the sill, each as how far it lies to the right of the
    /// straight divider (mm) and its share of the height (0 at the top, 1 at
    /// the sill). Empty: straight.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub path: Vec<[f64; 2]>,
}

/// A single cell (vak) in the kozijn grid
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cell {
    pub panel_type: PanelType,
    pub opening_direction: Option<OpeningDirection>,
    pub glazing: Glazing,
    /// Legacy hardware list — kept for backward compatibility with format_version "1.0"
    #[serde(default)]
    pub hardware: Vec<Hardware>,
    /// Structured hardware set (format_version "1.1"+)
    #[serde(default)]
    pub hardware_set: Option<HardwareSet>,
    /// Sash/door profile for operable cells (raamhout/deurhout)
    #[serde(default)]
    pub sash_profile: Option<ProfileRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sash_profile_snapshot: Option<crate::profile::ProfileSnapshot>,
    /// Profile of the sash head rail (bovenregel). `None` = `sash_profile`.
    /// The rail keeps the sash's face width; only the article changes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sash_top_profile: Option<ProfileRef>,
    /// Profile of the sash bottom rail (onderregel, e.g. with a water nose).
    /// `None` = `sash_profile`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sash_bottom_profile: Option<ProfileRef>,
    /// Sash wood width in mm (54/67mm typical)
    #[serde(default)]
    pub sash_width: Option<f64>,
    /// Sash wood depth in mm (67/78/90mm typical)
    #[serde(default)]
    pub sash_depth: Option<f64>,
    /// Infill panel spec for Panel/Ventilation cells (vakvulling). None = use defaults.
    #[serde(default)]
    pub panel_filling: Option<PanelFilling>,
    /// Glazing bead spec for glazed cells (glaslat). None = no explicit bead.
    #[serde(default)]
    pub glaslat: Option<Glaslat>,
    /// Glazing bars over the glass of the cell (roeden, #17). None = none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roeden: Option<crate::roeden::Roeden>,
    /// The two sashes of a verticaal schuifraam. None = the wisseldorpel
    /// halfway up, both sashes sliding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sash_window: Option<SashWindow>,
    /// Designated as an escape window (vluchtraam) — triggers Bouwbesluit checks.
    #[serde(default)]
    pub is_escape: bool,
}

/// How a verticaal schuifraam is divided (PanelType::SashWindow).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SashWindow {
    /// The middle of the wisseldorpel above the day line of the sill, in mm.
    /// None = halfway up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meeting_rail_mm: Option<f64>,
    /// The upper sash is fixed; only the lower one slides.
    #[serde(default, skip_serializing_if = "is_false")]
    pub upper_fixed: bool,
    /// The face width of the wisseldorpels, in mm. None = the usual 40.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meeting_rail_width_mm: Option<f64>,
}

/// The usual face width of a wisseldorpel, in mm.
pub const SASH_WINDOW_MEETING_RAIL_MM: f64 = 40.0;
/// What the jamb of a verticaal schuifraam holds beside its two sashes, along
/// its depth: the outside stop, the scheidingslat and the inside stop.
pub const SASH_WINDOW_OUTER_STOP_MM: f64 = 15.0;
pub const SASH_WINDOW_PARTING_MM: f64 = 10.0;
pub const SASH_WINDOW_INNER_STOP_MM: f64 = 15.0;
pub const SASH_WINDOW_STOPS_MM: f64 = SASH_WINDOW_OUTER_STOP_MM + SASH_WINDOW_PARTING_MM + SASH_WINDOW_INNER_STOP_MM;
/// The thinnest and the usual thickness of the sashes of a verticaal schuifraam.
pub const SASH_WINDOW_MIN_DEPTH_MM: f64 = 38.0;
/// The sluitnaad between the two wisseldorpels is schuin: it runs across the
/// room of the scheidingslat, from this far behind the upper sash at the top
/// of the rails to this far before the lower sash at their bottom, so that
/// the rails draw tight as the sashes close.
pub const SASH_WINDOW_JOINT_INSET_MM: f64 = 2.0;

/// How thick a wisseldorpel is at its thick edge: the sash and what it has
/// of the room of the scheidingslat.
pub fn sash_window_meeting_rail_depth(sash_depth: f64) -> f64 {
    sash_depth + SASH_WINDOW_PARTING_MM - SASH_WINDOW_JOINT_INSET_MM
}
pub const SASH_WINDOW_DEPTH_MM: f64 = 56.0;

/// The thickness the two sashes of a verticaal schuifraam can have in a
/// frame of this depth: the usual one, or thinner where the frame asks it.
pub fn sash_window_depth(frame_depth: f64) -> f64 {
    ((frame_depth - SASH_WINDOW_STOPS_MM) / 2.0).floor().clamp(SASH_WINDOW_MIN_DEPTH_MM, SASH_WINDOW_DEPTH_MM)
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            panel_type: PanelType::FixedGlass,
            opening_direction: None,
            glazing: Glazing::default(),
            hardware: vec![],
            hardware_set: None,
            sash_profile: None,
            sash_profile_snapshot: None,
            sash_top_profile: None,
            sash_bottom_profile: None,
            sash_width: None,
            sash_depth: None,
            panel_filling: None,
            glaslat: None,
            roeden: None,
            sash_window: None,
            is_escape: false,
        }
    }
}

impl Cell {
    /// The panel a door leaf holds instead of glass (#14); `None` for a glazed
    /// door and for every other cell.
    pub fn door_panel(&self) -> Option<&PanelFilling> {
        self.panel_filling.as_ref().filter(|_| self.panel_type == PanelType::Door)
    }

    /// The thermal transmittance of what fills the cell: a door's panel, else
    /// its glazing.
    pub fn infill_u_value(&self) -> f64 {
        self.door_panel()
            .map(|f| f.u_value)
            .filter(|u| u.is_finite() && *u > 0.0)
            .unwrap_or(self.glazing.ug_value)
    }

    fn accepts_inward_window_sash(&self) -> bool {
        matches!(self.panel_type, PanelType::TurnTilt | PanelType::Turn | PanelType::Tilt)
            && self.opening_direction != Some(OpeningDirection::Outward)
    }

    fn template_sash<'a>(&self, sj: &'a crate::template::KozijnSjabloon) -> &'a ProfileRef {
        if self.panel_type == PanelType::Door {
            &sj.deurhout_profile
        } else if crate::glazing_fit::inward_window_frame(&sj.raamhout_profile.id).is_some()
            && !self.accepts_inward_window_sash()
        {
            &sj.stijl_profile
        } else {
            &sj.raamhout_profile
        }
    }

    fn template_sash_dimensions(&self, sj: &crate::template::KozijnSjabloon) -> (f64, f64) {
        if self.panel_type == PanelType::Door && !sj.material.is_profile_system() {
            let stock = crate::glazing_fit::catalog_snapshot(&sj.deurhout_profile.id, &sj.material);
            return (
                stock.and_then(|s| s.sash_face_width).unwrap_or(sj.frame_width),
                stock.and_then(|s| s.sash_build_depth).unwrap_or(sj.frame_depth),
            );
        }
        if crate::glazing_fit::inward_window_frame(&sj.raamhout_profile.id).is_some() {
            let selected = self.template_sash(sj);
            let spec = crate::glazing_fit::catalog_snapshot(&selected.id, &sj.material);
            // A door, slider or outward sash cannot inherit the physical face
            // of the template's dedicated inward-opening article.
            let width = if selected.id == sj.stijl_profile.id { sj.frame_width } else { sj.sash_width };
            return (
                spec.and_then(|p| p.sash_face_width).unwrap_or(width),
                spec.and_then(|p| p.sash_build_depth).unwrap_or(sj.sash_depth),
            );
        }
        (sj.sash_width, sj.sash_depth)
    }

    /// Create a cell with glazing preset from a sjabloon
    pub fn default_with_glazing(preset: &crate::template::GlazingPreset) -> Self {
        Self {
            glazing: Glazing {
                glass_type: preset.glass_type.clone(),
                thickness_mm: preset.thickness_mm,
                ug_value: preset.ug_value,
                panes: vec![],
                spacer_type: preset.spacer_type.clone(),
                psi_value: None,
            },
            ..Self::default()
        }
    }

    /// Resolve the same sash stock when changing a cell in the desktop or web editor.
    pub fn change_panel_type(&mut self, panel_type: PanelType, frame: &Frame) {
        self.change_panel_opening(panel_type, self.opening_direction, frame);
    }

    pub(crate) fn change_panel_opening(&mut self, panel_type: PanelType, direction: Option<OpeningDirection>, frame: &Frame) {
        let was_inward_window = self.accepts_inward_window_sash();
        let change_stock = (self.panel_type == PanelType::Door) != (panel_type == PanelType::Door);
        let has_stock = self.sash_profile.is_some()
            || self.sash_profile_snapshot.is_some()
            || self.sash_width.is_some()
            || self.sash_depth.is_some();
        self.panel_type = panel_type;
        self.opening_direction = direction;
        if !panel_type.is_operable() {
            self.sash_profile = None;
            self.sash_profile_snapshot = None;
            self.sash_top_profile = None;
            self.sash_bottom_profile = None;
            self.sash_width = None;
            self.sash_depth = None;
        } else if change_stock || !has_stock || self.sash_profile.as_ref().is_some_and(|profile| {
            (!self.accepts_inward_window_sash() && crate::glazing_fit::inward_window_frame(&profile.id).is_some())
                || (!was_inward_window && self.accepts_inward_window_sash() && frame.material.is_profile_system()
                    && profile.id == frame.profile.id && self.sash_profile_snapshot.is_none())
        }) {
            let templates = crate::template::builtin_sjablonen();
            let stock = frame.active_profile_set().or_else(|| templates
                .iter()
                .find(|s| s.stijl_profile.id == frame.profile.id && s.material == frame.material));
            self.assign_default_sash(frame, stock);
        }
    }

    fn assign_default_sash(
        &mut self,
        frame: &Frame,
        preset: Option<&crate::template::KozijnSjabloon>,
    ) {
        if frame.material.is_profile_system() {
            let stored = frame.profile_snapshot.as_ref();
            let catalog = crate::glazing_fit::catalog_snapshot(&frame.profile.id, &frame.material);
            let selected = preset.map_or(&frame.profile, |sj| self.template_sash(sj));
            let article = (selected.id != frame.profile.id)
                .then(|| crate::glazing_fit::catalog_snapshot(&selected.id, &frame.material)).flatten();
            let (width, depth) = preset.map(|s| self.template_sash_dimensions(s))
                .unwrap_or((frame.frame_width, frame.frame_depth));
            self.sash_profile = Some(selected.clone());
            self.sash_profile_snapshot = None;
            self.sash_width = Some(
                article.and_then(|p| p.sash_face_width)
                    .or_else(|| stored.and_then(|s| s.sash_face_width))
                    .or_else(|| catalog.and_then(|s| s.sash_face_width))
                    .filter(|v| *v > 0.)
                    .unwrap_or(width),
            );
            self.sash_depth = Some(
                article.and_then(|p| p.sash_build_depth)
                    .or_else(|| stored.and_then(|s| s.sash_build_depth))
                    .or_else(|| catalog.and_then(|s| s.sash_build_depth))
                    .filter(|v| *v > 0.)
                    .unwrap_or(depth),
            );
            self.assign_sash_rails(preset);
        } else if let Some(preset) = preset {
            self.assign_sash_from_sjabloon(preset);
        } else {
            let stock = crate::template::builtin_sjablonen()
                .into_iter()
                .find(|s| s.material == frame.material)
                .unwrap_or_else(crate::template::default_sjabloon);
            self.assign_sash_from_sjabloon(&stock);
        }
    }

    /// Assign sash profile for operable cells (raamhout/deurhout)
    pub fn assign_sash_from_sjabloon(&mut self, sj: &crate::template::KozijnSjabloon) {
        self.sash_profile_snapshot = None;
        if self.panel_type.is_operable() {
            let (width, depth) = self.template_sash_dimensions(sj);
            self.sash_profile = Some(self.template_sash(sj).clone());
            self.sash_width = Some(width);
            self.sash_depth = Some(depth);
        } else {
            self.sash_profile = None;
            self.sash_width = None;
            self.sash_depth = None;
        }
        self.assign_sash_rails(Some(sj));
    }

    /// The set's head and bottom rail profiles, when the sash is the set's
    /// sash; otherwise the rails use the sash profile.
    pub(crate) fn assign_sash_rails(&mut self, set: Option<&crate::template::KozijnSjabloon>) {
        let rails = set
            .filter(|sj| self.panel_type.is_operable()
                && self.sash_profile.as_ref().is_some_and(|p| p.id == self.template_sash(sj).id))
            .map(|sj| sj.sash_rail_profiles(self.panel_type == PanelType::Door));
        self.sash_top_profile = rails.and_then(|r| r.0.cloned());
        self.sash_bottom_profile = rails.and_then(|r| r.1.cloned());
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PanelType {
    FixedGlass,
    TurnTilt,    // draaikiepraam
    Turn,        // draairaam
    Tilt,        // kiepraam
    Sliding,     // schuifraam
    Door,        // deur
    Panel,       // dicht paneel
    Ventilation, // ventilatierooster
    TopHung,     // klapraam / klep
    BottomHung,  // tuimelraam
    LiftSlide,   // hefschuifpui
    Pivot,       // taatsraam: turns about an upright axis, pivots mid top and bottom
    /// Verticaal schuifraam: an upper and a lower sash that slide past each
    /// other, the lower one on the inside, meeting at the wisseldorpel.
    SashWindow,
}

impl PanelType {
    pub fn label_nl(&self) -> &'static str {
        match self {
            Self::FixedGlass => "Vast glas",
            Self::TurnTilt => "Draaikiepraam",
            Self::Turn => "Draairaam",
            Self::Tilt => "Kiepraam",
            Self::Sliding => "Schuifraam",
            Self::Door => "Deur",
            Self::Panel => "Paneel",
            Self::Ventilation => "Ventilatie",
            Self::TopHung => "Klapraam",
            Self::BottomHung => "Tuimelraam",
            Self::LiftSlide => "Hefschuifpui",
            Self::Pivot => "Taatsraam",
            Self::SashWindow => "Verticaal schuifraam",
        }
    }

    pub fn is_operable(&self) -> bool {
        matches!(
            self,
            Self::TurnTilt
                | Self::Turn
                | Self::Tilt
                | Self::Sliding
                | Self::Door
                | Self::TopHung
                | Self::BottomHung
                | Self::LiftSlide
                | Self::Pivot
                | Self::SashWindow
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpeningDirection {
    Left,
    Right,
    Inward,
    Outward,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Glazing {
    pub glass_type: String,
    pub thickness_mm: f64,
    pub ug_value: f64,
    /// Individual pane layers (glass + spacer + glass + ...)
    #[serde(default)]
    pub panes: Vec<Pane>,
    /// Spacer type between panes
    #[serde(default = "default_spacer_type")]
    pub spacer_type: String,
    /// Ψg of this unit in its frame (W/mK) as the supplier states it. None =
    /// a usual value for the kind of spacer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub psi_value: Option<f64>,
}

impl Glazing {
    /// The supplier's Ψg, where it is one that can be.
    pub fn stated_psi(&self) -> Option<f64> {
        self.psi_value.filter(|p| (0.0..=0.5).contains(p))
    }
}

fn default_spacer_type() -> String {
    "warm-edge".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pane {
    /// Pane thickness in mm (4, 5, 6, 8, 10)
    pub thickness_mm: f64,
    /// Pane type: "float", "gehard", "gelamineerd", "low-e"
    pub pane_type: String,
}

impl Default for Glazing {
    fn default() -> Self {
        Self {
            glass_type: "HR++".into(),
            thickness_mm: 24.0,
            ug_value: 1.0,
            panes: vec![
                Pane {
                    thickness_mm: 4.0,
                    pane_type: "float".into(),
                },
                Pane {
                    thickness_mm: 4.0,
                    pane_type: "low-e".into(),
                },
            ],
            spacer_type: "warm-edge".into(),
            psi_value: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hardware {
    pub hardware_type: HardwareType,
    pub position: String,
    pub brand: Option<String>,
    pub model: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HardwareType {
    Hinge,
    Handle,
    Lock,
    Ventilation,
    Closer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Material {
    Wood(WoodType),
    Aluminum,
    Pvc,
    WoodAluminum,
}

impl Material {
    pub fn is_profile_system(&self) -> bool {
        matches!(self, Self::Pvc | Self::Aluminum)
    }

    pub fn label_nl(&self) -> &'static str {
        match self {
            Self::Wood(WoodType::Meranti) => "Meranti",
            Self::Wood(WoodType::Accoya) => "Accoya",
            Self::Wood(WoodType::Vuren) => "Vuren",
            Self::Wood(WoodType::Eiken) => "Eiken",
            Self::Aluminum => "Aluminium",
            Self::Pvc => "Kunststof",
            Self::WoodAluminum => "Hout-aluminium",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WoodType {
    Meranti,
    Accoya,
    Vuren,
    Eiken,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Placement {
    pub wall_id: Option<String>,
    /// Origin of the lower-left corner in project coordinates, millimetres.
    pub x: f64,
    pub y: f64,
    pub z: f64,
    /// Rotation of the width axis about project Z, in degrees.
    /// At zero degrees the window width points along +X and its depth
    /// points along -Y; its height always points along +Z.
    pub orientation: f64,
}

/// A complete project file
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(remote = "Self", rename_all = "camelCase")]
pub struct Project {
    #[serde(skip)]
    pub source_ifcx: Option<std::sync::Arc<crate::project_file::Source>>,
    /// Persistent identity for project-level IFC GlobalIds. Older .ofs files
    /// receive one on load and retain it after the next save.
    #[serde(default = "Uuid::new_v4")]
    pub id: Uuid,
    pub format_version: String,
    pub project_info: ProjectInfo,
    pub kozijnen: Vec<Kozijn>,
    #[serde(default)]
    pub vliesgevels: Vec<crate::vliesgevel::Vliesgevel>,
    #[serde(default)]
    pub custom_profiles: Vec<crate::profile::ProfileDefinition>,
    #[serde(default)]
    pub custom_sjablonen: Vec<crate::template::KozijnSjabloon>,
    /// Stable IFC GUIDs: maps element path (e.g. "kozijn:{id}") to a persistent UUID
    #[serde(default)]
    pub ifc_guid_map: std::collections::HashMap<String, uuid::Uuid>,
    /// Pricing / quotation configuration
    #[serde(default)]
    pub pricing_config: Option<crate::pricing::PricingConfig>,
    /// BCF topics for issue tracking
    #[serde(default)]
    pub bcf_topics: Vec<crate::bcf::BcfTopic>,
    /// Quotation versions
    #[serde(default)]
    pub quotations: Vec<crate::quotation::Quotation>,
    #[serde(default)]
    pub combinations: Vec<crate::combination::CombinationKozijn>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workshop: Option<crate::workshop::Workshop>,
    /// Rates of the project's own for the cost estimate. Absent as long as
    /// the project follows the rates of the computer it is opened on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_table: Option<crate::calculation::PriceTable>,
    /// What the maker declares: tested classes and who stands for them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declaration: Option<crate::dop::Declaration>,
}

impl Serialize for Project {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Project::serialize(self, serializer)
    }
}

impl<'de> Deserialize<'de> for Project {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut project = Project::deserialize(deserializer)?;
        project.refresh_member_profiles();
        for kozijn in &mut project.kozijnen {
            kozijn.restore_system_dividers();
        }
        Ok(project)
    }
}

impl Project {
    pub(crate) fn refresh_member_profiles(&mut self) {
        if self.kozijnen.is_empty() {
            return;
        }
        let library = std::sync::Arc::new(
            self.custom_profiles
                .iter()
                .map(|p| (p.id.clone(), p.clone()))
                .collect(),
        );
        for k in &mut self.kozijnen {
            k.frame.member_profiles = std::sync::Arc::clone(&library);
        }
    }

    pub fn set_custom_profile(&mut self, profile: crate::profile::ProfileDefinition) {
        self.custom_profiles.retain(|old| old.id != profile.id);
        self.custom_profiles.push(profile);
        self.refresh_member_profiles();
    }

    /// A mark no kozijn of the project has yet: `wanted` when it is free, else
    /// the next number after the highest with the same letters (`K01`, `K07`
    /// -> `K08`). Marks that differ only by case count as the same.
    pub fn free_mark(&self, wanted: &str) -> String {
        fn split(mark: &str) -> (&str, &str) {
            let digits = mark.chars().rev().take_while(char::is_ascii_digit).count();
            mark.split_at(mark.len() - digits)
        }
        let wanted = match wanted.trim() {
            "" => "K01",
            mark => mark,
        };
        if !self.kozijnen.iter().any(|k| k.mark.trim().eq_ignore_ascii_case(wanted)) {
            return wanted.to_string();
        }
        let (letters, number) = split(wanted);
        let mut prefix = letters;
        let mut highest = 0u64;
        for k in &self.kozijnen {
            let (theirs, n) = split(k.mark.trim());
            if theirs.eq_ignore_ascii_case(letters) {
                // as the project already writes it, and a mark without a number is the first
                prefix = theirs;
                highest = highest.max(n.parse().unwrap_or(1));
            }
        }
        let width = if number.is_empty() { 2 } else { number.len() };
        format!("{prefix}{:0width$}", highest + 1)
    }

    /// Adds a kozijn the user just made, under a mark of its own (#15), and
    /// returns it as the project keeps it.
    pub fn add_new_kozijn(&mut self, mut kozijn: Kozijn) -> Kozijn {
        if matches!(kozijn.frame.material, Material::Wood(_)) && !kozijn.frame.joints_configured
            && matches!(kozijn.frame.shape.shape_type, ShapeType::Rectangular)
            && crate::joint::effective_corner_joints(&kozijn.frame.corner_joints,false).is_none() {
            kozijn.frame.corner_joints=vec![crate::joint::Joint{
                joint_type:crate::joint::JointType::Contramal,through_member:crate::joint::ThroughMember::Dorpel,
                pen_length:0.,angle:90.,..Default::default()
            };4];
        }
        kozijn.mark = self.free_mark(&kozijn.mark);
        self.add_kozijn(kozijn);
        self.kozijnen.last().cloned().expect("a kozijn was just added")
    }

    pub fn add_kozijn(&mut self, mut kozijn: Kozijn) {
        if let Some(existing) = self.kozijnen.first() {
            kozijn.frame.member_profiles = existing.frame.member_profiles.clone();
            self.kozijnen.push(kozijn);
        } else {
            self.kozijnen.push(kozijn);
            self.refresh_member_profiles();
        }
    }

    pub fn set_frame_identity(&mut self, id: Uuid, name: &str, mark: &str, interior: bool) -> Result<Kozijn, String> {
        let name = name.trim();
        let mark = mark.trim();
        if mark.is_empty() || name.chars().chain(mark.chars()).any(char::is_control) {
            return Err("Vul een merk in en vermijd stuurtekens in naam en merk.".into());
        }
        if mark.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) || mark.ends_with('.') {
            return Err("Gebruik een merk dat ook als bestandsnaam kan dienen.".into());
        }
        if self.kozijnen.iter().any(|k| k.id != id && k.mark.trim().to_lowercase() == mark.to_lowercase()) {
            return Err(format!("Merk {mark} bestaat al in dit project."));
        }
        let k = self.kozijnen.iter_mut().find(|k| k.id == id).ok_or("Kozijn niet gevonden")?;
        k.mark = mark.into();
        k.name = name.into();
        k.interior = interior;
        Ok(k.clone())
    }

    pub fn new(name: &str, number: &str) -> Self {
        Self {
            id: Uuid::new_v4(),
            format_version: "1.3".into(),
            source_ifcx: None,
            project_info: ProjectInfo {
                name: name.to_string(),
                number: number.to_string(),
                client: String::new(),
                address: String::new(),
                series: vec![],
            },
            kozijnen: vec![],
            vliesgevels: vec![],
            custom_profiles: vec![],
            custom_sjablonen: vec![],
            ifc_guid_map: std::collections::HashMap::new(),
            pricing_config: None,
            bcf_topics: vec![],
            quotations: vec![],
            combinations: vec![],
            workshop: None,
            price_table: None,
            declaration: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectInfo {
    pub name: String,
    pub number: String,
    pub client: String,
    pub address: String,
    /// Project series / building phases
    #[serde(default)]
    pub series: Vec<Series>,
}

/// A series / building phase for organizing kozijnen
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Series {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selecting_a_pvc_frame_changes_material_and_rejects_partial_updates() {
        let mut k = Kozijn::new("Selectie", "K1", 1000.0, 1200.0);
        let profile = ProfileRef {
            id: "veka-softline82".into(),
            name: "VEKA".into(),
        };
        let before = serde_json::to_value(&k).unwrap();
        for (snapshot, material) in [("{}", "unknown"), ("broken", r#""pvc""#)] {
            assert!(k
                .apply_frame_profile(
                    profile.clone(),
                    Some(73.0),
                    Some(82.0),
                    Some(snapshot),
                    Some(material),
                )
                .is_err());
            assert_eq!(serde_json::to_value(&k).unwrap(), before);
        }
        k.apply_frame_profile(
            profile,
            Some(73.0),
            Some(82.0),
            Some("null"),
            Some(r#""pvc""#),
        )
        .unwrap();
        assert_eq!(k.frame.material, Material::Pvc);
        assert_eq!(k.grid.columns[0].size, 854.0);
        let fit = crate::geometry::compute_2d_geometry(&k)
            .cell_rects
            .remove(0)
            .fit
            .unwrap();
        assert_eq!(fit.day.x - fit.glass.x, 20.0);
    }

    #[test]
    fn frame_system_change_updates_inherited_profiles_and_preserves_explicit_parts() {
        let mut k = crate::grid::template_double_turn_tilt_sj(
            1600.,
            1300.,
            &crate::template::default_sjabloon(),
        );
        k.frame.right_profile = Some(ProfileRef {
            id: "eigen-stijl".into(),
            name: "Eigen stijl".into(),
        });
        k.cells[1].sash_profile = Some(ProfileRef {
            id: "eigen-vleugel".into(),
            name: "Eigen vleugel".into(),
        });
        let profile = ProfileRef {
            id: "reynaers-masterline8".into(),
            name: "MasterLine 8".into(),
        };
        k.apply_frame_profile(
            profile.clone(),
            Some(53.),
            Some(77.),
            None,
            Some(r#""aluminum""#),
        )
        .unwrap();
        for p in [
            &k.frame.top_profile,
            &k.frame.sill_profile,
            &k.frame.bottom_profile,
            &k.frame.left_profile,
            &k.grid.columns[1].divider_profile,
            &k.cells[0].sash_profile,
        ] {
            assert_eq!(p.as_ref().unwrap().id, profile.id);
        }
        assert_eq!(k.frame.right_profile.as_ref().unwrap().id, "eigen-stijl");
        assert_eq!(
            k.cells[1].sash_profile.as_ref().unwrap().id,
            "eigen-vleugel"
        );
        assert_eq!(
            (k.cells[0].sash_width, k.cells[0].sash_depth),
            (Some(50.), Some(87.))
        );
        k.cells[0].change_panel_type(PanelType::FixedGlass, &k.frame);
        k.cells[0].change_panel_type(PanelType::TurnTilt, &k.frame);
        assert_eq!(k.cells[0].sash_profile.as_ref().unwrap().id, profile.id);
        assert_eq!(k.cells[0].sash_depth, Some(87.));
    }

    #[test]
    fn inward_window_articles_keep_stock_glass_and_section_dimensions_together() {
        use crate::production::{compute_production_data, MemberType};

        let template = crate::template::get_sjabloon("kunststof-82-veka");
        let mut frame = crate::grid::template_single_turn_tilt_sj(1200., 1500., &template);
        for (id, width, day_offset, glass_width) in [
            ("veka-103341", 84., 124., 992.),
            ("veka-103340", 74., 114., 1012.),
        ] {
            if id == "veka-103340" {
                let profile = ProfileRef { id: id.into(), name: "VEKA 103.340".into() };
                // Sending the surrounding frame's dimensions must not resize the article.
                frame.update_cell_sash_profile(0, profile, 73., 82., None).unwrap();
            }
            let sash = frame.cells[0].sash_profile.as_ref().unwrap();
            assert_eq!(sash.id, id);
            assert_eq!(frame.cells[0].sash_width, Some(width));
            assert_eq!(frame.cells[0].sash_depth, Some(82.));
            let geometry = crate::geometry::compute_2d_geometry(&frame);
            let fit = geometry.cell_rects[0].fit.as_ref().unwrap();
            assert_eq!(fit.day.x, day_offset);
            assert_eq!(fit.system_seals.as_ref().unwrap().sealing_levels, Some(3));
            assert_eq!(fit.glass.width, glass_width);
            let lists = compute_production_data(&frame);
            assert_eq!(lists.glass_list[0].width_mm, glass_width);
            assert_eq!(lists.glass_list[0].height_mm, glass_width + 300.);
            let top = lists.cut_list.iter().find(|p| p.member_type == MemberType::SashTop).unwrap();
            assert!(top.profile_name.contains(&sash.name));
            assert_eq!(top.net_length_mm, fit.day.width); // short points of the mitred rail
            assert_eq!(fit.sash_outer.as_ref().unwrap().width, 1120.);
            assert_eq!(top.gross_length_mm, 1132.); // long points, 2 × 4 mm weld and 4 mm kerf
            assert_eq!(top.miter_left_deg, 45.);
            assert_eq!(top.miter_right_deg, 45.);
        }
        let narrow = frame.cells[0].sash_profile.clone().unwrap();
        frame.change_cell_opening(0, PanelType::Turn, Some(OpeningDirection::Outward)).unwrap();
        assert_ne!(frame.cells[0].sash_profile.as_ref().unwrap().id, narrow.id);
        assert!(frame.update_cell_sash_profile(0, narrow.clone(), 74., 82., None).is_err());
        frame.change_cell_opening(0, PanelType::TurnTilt, Some(OpeningDirection::Right)).unwrap();
        assert_eq!(frame.cells[0].sash_profile.as_ref().unwrap().id, "veka-103341");

        // An older saved template can still refer to its original profile family.
        let mut legacy = template;
        legacy.raamhout_profile = legacy.stijl_profile.clone();
        let legacy_frame = crate::grid::template_single_turn_tilt_sj(1200., 1500., &legacy);
        assert_eq!(legacy_frame.cells[0].sash_profile.as_ref().unwrap().id, "veka-softline82");
        assert_eq!(compute_production_data(&legacy_frame).glass_list[0].width_mm, 992.);
    }

    #[test]
    fn old_system_splits_restore_article_width_without_changing_selected_dividers_or_part_ids() {
        let sj = crate::template::get_sjabloon("kunststof-82-veka");
        let mut k = Kozijn::new_with_sjabloon("Rond", "R1", 1200., 1200., &sj);
        k.frame.shape.shape_type = ShapeType::Round;
        k.add_column(400.);
        k.add_row(500.);
        k.grid.columns[1].divider_profile = Some(ProfileRef::default_divider());
        k.grid.columns[1].divider_width = None;
        k.fit_grid_to_frame();
        let chosen = ProfileRef { id: "test-t73".into(), name: "T73".into() };
        k.update_member_profile("divider_h", Some(0), chosen, Some(73.), Some(82.)).unwrap();
        let ratio = k.grid.columns[0].size / k.grid.columns[1].size;
        let post_id = k.vertical_part_id(0);
        let mut project = Project::new("Test", "");
        project.kozijnen.push(k);
        let loaded: Project = serde_json::from_value(serde_json::to_value(project).unwrap()).unwrap();
        let k = &loaded.kozijnen[0];
        assert_eq!(k.vertical_part_id(0), post_id);
        assert_eq!(k.grid.columns[1].divider_profile.as_ref().unwrap().id, "veka-102310");
        assert_eq!(k.grid.columns[1].divider_width, Some(94.));
        assert_eq!(k.grid.rows[1].divider_profile.as_ref().unwrap().id, "test-t73");
        assert_eq!(k.grid.rows[1].divider_width, Some(73.));
        assert!((k.grid.columns[0].size / k.grid.columns[1].size - ratio).abs() < 1e-9);
        let geometry = crate::geometry::compute_2d_geometry(k);
        let last = &geometry.cell_rects[3].rect;
        assert!((last.x + last.width - (1200. - sj.frame_width)).abs() < 1e-6);
        assert!((last.y + last.height - (1200. - sj.frame_width)).abs() < 1e-6);
        let once = serde_json::to_value(&loaded).unwrap();
        let reloaded: Project = serde_json::from_value(once.clone()).unwrap();
        assert_eq!(once, serde_json::to_value(&reloaded).unwrap());
    }

    #[test]
    fn a_catalogue_t_section_keeps_its_dimensions_and_changes_article_with_the_frame() {
        let veka = crate::template::get_sjabloon("kunststof-82-veka");
        let cs77 = crate::template::get_sjabloon("aluminium-77-reynaers");
        let mut k = crate::grid::template_double_turn_tilt_sj(1200., 1500., &veka);
        let before = serde_json::to_value(&k).unwrap();
        assert!(k.update_member_profile("divider_v", Some(0), cs77.tussenstijl_profile.clone(), None, None).is_err());
        assert!(k.update_member_profile("divider_v", Some(0), veka.tussenstijl_profile.clone(), Some(76.), None).is_err());
        assert_eq!(serde_json::to_value(&k).unwrap(), before);
        k.update_member_profile("divider_v", Some(0), veka.tussenstijl_profile, None, None).unwrap();
        assert_eq!(k.grid.columns[1].divider_depth, Some(82.0));
        k.apply_frame_profile(cs77.stijl_profile, Some(51.0), Some(68.0), None, Some("\"aluminum\"")).unwrap();
        let d = &k.grid.columns[1];
        let a = k.system_divider_article(Some(d), k.divider_face_width(true, 0)).unwrap();
        assert_eq!(d.divider_profile.as_ref().unwrap().id, "reynaers-0083113");
        assert_eq!((a.width, a.depth), (76.0, 68.0));
    }

    #[test]
    fn cs77_functional_sightline_and_cuts_use_the_inward_sash_article() {
        use crate::geometry::compute_2d_geometry;
        use crate::production::{compute_production_data, MemberType};

        let template = crate::template::get_sjabloon("aluminium-77-reynaers");
        let single = crate::grid::template_single_turn_tilt_sj(1200., 1500., &template);
        let cell = &single.cells[0];
        assert_eq!(cell.sash_profile.as_ref().unwrap().id, "reynaers-0083102");
        assert_eq!((cell.sash_width, cell.sash_depth), (Some(68.), Some(77.)));
        let geometry = compute_2d_geometry(&single);
        let fit = geometry.cell_rects[0].fit.as_ref().unwrap();
        assert_eq!((fit.day.x, fit.day.y), (89., 89.)); // 51 frame + 5 joint + 33 visible sash
        assert_eq!((fit.day.width, fit.day.height), (1022., 1322.));
        assert_eq!(fit.sash_outer.as_ref().unwrap().width, 1158.);
        let production = compute_production_data(&single);
        let pane = &production.glass_list[0];
        assert!(pane.production_ready, "{:?}", pane.production_issue);
        assert_eq!((pane.width_mm, pane.height_mm), (1062., 1362.));
        let rail = production.cut_list.iter().find(|cut| cut.member_type == MemberType::SashTop).unwrap();
        assert!(rail.profile_name.contains("008.3102"));
        assert_eq!((rail.net_length_mm, rail.gross_length_mm), (1022., 1162.));
        assert_eq!((rail.miter_left_deg, rail.miter_right_deg), (45., 45.));

        // A manually chosen article still belongs to its documented system,
        // including when the desktop or web editor persisted its snapshot.
        let pvc = crate::template::get_sjabloon("kunststof-82-veka");
        let mut revision = crate::grid::template_single_turn_tilt_sj(1200., 1500., &pvc);
        let narrow = ProfileRef { id: "veka-103340".into(), name: "VEKA 103.340".into() };
        let stored = crate::glazing_fit::catalog_snapshot(&narrow.id, &Material::Pvc).cloned();
        revision.update_cell_sash_profile(0, narrow.clone(), 74., 82., stored).unwrap();
        revision.apply_frame_profile(template.stijl_profile.clone(), Some(51.), Some(68.), None, Some(r#""aluminum""#)).unwrap();
        assert_eq!(revision.cells[0].sash_profile.as_ref().unwrap().id, "reynaers-0083102");
        assert_eq!(compute_production_data(&revision).glass_list[0].width_mm, pane.width_mm);
        assert!(revision.update_cell_sash_profile(0, narrow, 74., 82., None).is_err());

        revision.change_cell_opening(0, PanelType::Turn, Some(OpeningDirection::Outward)).unwrap();
        assert_eq!(revision.cells[0].sash_profile.as_ref().unwrap().id, "reynaers-cs77-standard");
        assert_eq!(revision.cells[0].sash_width, Some(51.));

        let mut double = crate::grid::template_double_turn_tilt_sj(1600., 1300., &template);
        let geometry = compute_2d_geometry(&double);
        let left = geometry.cell_rects[0].fit.as_ref().unwrap().sash_outer.as_ref().unwrap();
        let right = geometry.cell_rects[1].fit.as_ref().unwrap().sash_outer.as_ref().unwrap();
        assert_eq!(right.x - (left.x + left.width), 16.); // 76 mm divider, two 30 mm overlaps
        assert!(compute_production_data(&double).glass_list.iter().all(|pane| pane.production_ready));
        double.grid.columns[1].divider_width = Some(48.);
        double.fit_grid_to_frame();
        let geometry = compute_2d_geometry(&double);
        for rect in &geometry.cell_rects {
            let seals = rect.fit.as_ref().unwrap().system_seals.as_ref().unwrap();
            assert_eq!(seals.sash_overlap_mm, Some(24.));
            assert_eq!(seals.unmet_required_overlap_mm, Some(30.));
        }
        let production = compute_production_data(&double);
        assert!(production.glass_list.iter().all(|pane| !pane.production_ready
            && pane.production_issue.as_deref().unwrap().contains("30 mm")));
    }

    #[test]
    fn older_project_gets_persistent_id_on_next_save() {
        let project = Project::new("Bestaand", "P-1");
        let mut value = serde_json::to_value(&project).unwrap();
        value.as_object_mut().unwrap().remove("id");
        let migrated: Project = serde_json::from_value(value).unwrap();
        assert_ne!(migrated.id, Uuid::nil());
        let saved = serde_json::to_string(&migrated).unwrap();
        let reopened: Project = serde_json::from_str(&saved).unwrap();
        assert_eq!(reopened.id, migrated.id);
    }

    #[test]
    fn custom_member_sections_survive_project_loading_and_profile_edits() {
        let profiles: Vec<crate::profile::ProfileDefinition> =
            serde_json::from_str(include_str!("../../profiles/wood/meranti.json")).unwrap();
        let mut profile = profiles[0].clone();
        profile.id = "eigen-tussenhout".into();
        let mut project = Project::new("Pen en gat", "P1");
        project.set_custom_profile(profile.clone());
        project.add_kozijn(Kozijn::new("Rond", "R1", 1200., 1200.));
        project.add_kozijn(Kozijn::new("Getoogd", "B1", 1200., 1400.));
        profile.depth = 86.;
        project.set_custom_profile(profile);
        let json = serde_json::to_string(&project).unwrap();
        assert!(!json.contains("memberProfiles"));
        let opened: Project = serde_json::from_str(&json).unwrap();
        assert_eq!(
            opened.kozijnen[0].frame.member_profiles["eigen-tussenhout"].depth,
            86.
        );
        assert!(std::sync::Arc::ptr_eq(
            &opened.kozijnen[0].frame.member_profiles,
            &opened.kozijnen[1].frame.member_profiles
        ));
    }

    #[test]
    fn placing_a_transom_in_the_arch_preserves_existing_heights_on_reopen() {
        use crate::geometry::compute_2d_geometry;
        let mut k = Kozijn::new("Getoogd", "G1", 1200.0, 1500.0);
        k.frame.shape.shape_type = ShapeType::Arched;
        k.frame.shape.arch_height = Some(300.0);
        k.add_row(700.0);
        let original_y = compute_2d_geometry(&k).h_dividers[0].y;
        assert!(!k.grid.rows_from_day);
        k.add_divider_in_elevation(true, 185.0);
        k.add_divider_in_elevation(false, 373.5);
        assert!(k.grid.rows_from_day);
        let saved = serde_json::to_string(&k).unwrap();
        let reopened: Kozijn = serde_json::from_str(&saved).unwrap();
        let g = compute_2d_geometry(&reopened);
        assert_eq!(g.h_dividers.len(), 2);
        assert!((g.h_dividers[0].y + 33.5 - 185.0).abs() < 1e-6);
        assert!((g.h_dividers[1].y - original_y).abs() < 1e-6);
        assert!((g.v_dividers[0].x - 340.0).abs() < 1e-6);
        let head = g
            .curved_divider_timber
            .iter()
            .find(|p| !p.vertical && p.source_index == 0)
            .unwrap();
        assert_eq!(
            (head.start.radius_mm, head.end.radius_mm),
            (Some(683.0), Some(683.0))
        );
        k.add_divider_in_elevation(true, 187.0); // Already inside the transom
        assert_eq!(k.grid.rows.len(), 3);
    }

    #[test]
    fn changing_opening_type_keeps_window_stock_until_its_function_changes() {
        let mut k = Kozijn::new("Getoogd", "R1", 1200.0, 1500.0);
        let cell = &mut k.cells[0];
        cell.change_panel_type(PanelType::TopHung, &k.frame);
        assert_eq!(cell.sash_profile.as_ref().unwrap().id, "raamhout-69x90");
        cell.sash_width = Some(78.0);
        cell.change_panel_type(PanelType::Turn, &k.frame);
        assert_eq!(cell.sash_width, Some(78.0));
        cell.change_panel_type(PanelType::Door, &k.frame);
        assert_eq!(
            cell.sash_profile.as_ref().unwrap().id,
            "deurhout-studie-114x67"
        );
        assert_eq!((cell.sash_width,cell.sash_depth),(Some(114.),Some(67.)));
        cell.change_panel_type(PanelType::FixedGlass, &k.frame);
        assert!(cell.sash_profile.is_none() && cell.sash_width.is_none());
    }

    #[test]
    fn inserting_column_preserves_existing_part_and_cell_identity() {
        let mut k = Kozijn::new("Test", "K-1", 1600.0, 1400.0);
        k.add_column(500.0);
        k.cells[1].glazing.glass_type = "Rechter ruit".into();
        let old_divider = k.vertical_part_id(0);
        let old_left = k.glass_part_id(0);
        let old_right = k.glass_part_id(1);
        k.add_column(250.0);
        assert_eq!(k.vertical_part_id(1), old_divider);
        assert_eq!(k.glass_part_id(0), old_left);
        assert_eq!(k.glass_part_id(2), old_right);
        assert_ne!(k.glass_part_id(1), old_right);
        assert_eq!(k.cells[2].glazing.glass_type, "Rechter ruit");
        let reopened: Kozijn = serde_json::from_str(&serde_json::to_string(&k).unwrap()).unwrap();
        assert_eq!(reopened.vertical_part_id(1), old_divider);
        assert_eq!(reopened.glass_part_id(2), old_right);
    }

    #[test]
    fn inserting_row_preserves_existing_part_and_cell_identity() {
        let mut k = Kozijn::new("Test", "K-2", 1200.0, 1600.0);
        k.add_row(500.0);
        k.cells[1].glazing.glass_type = "Onderste ruit".into();
        let old_divider = k.horizontal_part_id(0);
        let old_bottom = k.glass_part_id(1);
        k.add_row(250.0);
        assert_eq!(k.horizontal_part_id(1), old_divider);
        assert_eq!(k.glass_part_id(2), old_bottom);
        assert_eq!(k.cells[2].glazing.glass_type, "Onderste ruit");
    }

    #[test]
    fn legacy_ordinal_ids_are_retained_when_grid_is_split() {
        let mut k = Kozijn::new("Oud", "K-3", 1600.0, 1400.0);
        k.add_column(500.0);
        let mut value = serde_json::to_value(&k).unwrap();
        value.as_object_mut().unwrap().remove("partIds");
        let mut legacy: Kozijn = serde_json::from_value(value).unwrap();
        let old_divider = legacy.vertical_part_id(0);
        let old_right = legacy.glass_part_id(1);
        assert_eq!(old_divider, legacy.legacy_part_id(5));
        assert_eq!(old_right, legacy.legacy_part_id(7));
        legacy.add_column(250.0);
        assert_eq!(legacy.vertical_part_id(1), old_divider);
        assert_eq!(legacy.glass_part_id(2), old_right);
    }

    #[test]
    fn multirow_split_preserves_each_existing_cell_and_duplicate_rekeys() {
        let mut k = Kozijn::new("Raster", "K-4", 1600.0, 1600.0);
        k.add_column(500.0);
        k.add_row(500.0);
        k.cells[3].glazing.glass_type = "Rechtsonder".into();
        let before: Vec<_> = (0..4).map(|i| k.glass_part_id(i)).collect();
        k.add_column(250.0);
        let retained: Vec<_> = [0, 2, 3, 5].iter().map(|&i| k.glass_part_id(i)).collect();
        assert_eq!(retained, before);
        assert_eq!(k.cells[5].glazing.glass_type, "Rechtsonder");
        let copy = k.duplicate("K-5");
        assert_ne!(copy.id, k.id);
        assert_ne!(copy.glass_part_id(5), k.glass_part_id(5));
    }

    #[test]
    fn add_column_reserves_divider_space() {
        let mut k = Kozijn::new("Test", "K01", 1200.0, 1500.0);
        let inner_w = k.inner_width(); // 1066
        let fw = k.frame.frame_width; // 67 (= divider width)
        k.add_column(400.0);

        assert_eq!(k.grid.columns.len(), 2);
        assert_eq!(k.cells.len(), 2);
        let sum: f64 = k.grid.columns.iter().map(|c| c.size).sum();
        // Σ kolommen + tussenstijl = binnenmaat: the dimension chain closes.
        assert!(
            (sum + fw - inner_w).abs() < 1e-6,
            "sum {} + fw {} != inner {}",
            sum,
            fw,
            inner_w
        );
        // The divider space is taken proportionally: the 400:666 ratio holds.
        let ratio = k.grid.columns[0].size / k.grid.columns[1].size;
        assert!((ratio - 400.0 / 666.0).abs() < 1e-6);
        // Both columns stay positive.
        assert!(k.grid.columns.iter().all(|c| c.size > 0.0));
    }

    fn grid_closes(k: &Kozijn) {
        let fw = k.frame.frame_width;
        let cols: f64 = k.grid.columns.iter().map(|c| c.size).sum();
        let rows: f64 = k.grid.rows.iter().map(|r| r.size).sum();
        let cols_total = cols + fw * (k.grid.columns.len() - 1) as f64;
        let rows_total = rows + fw * (k.grid.rows.len() - 1) as f64;
        assert!(
            (cols_total - k.inner_width()).abs() < 1e-6,
            "cols {} != inner {}",
            cols_total,
            k.inner_width()
        );
        assert!(
            (rows_total - k.inner_height()).abs() < 1e-6,
            "rows {} != inner {}",
            rows_total,
            k.inner_height()
        );
    }

    #[test]
    fn fit_grid_keeps_chain_closed_after_resize_and_profile_change() {
        let mut k = Kozijn::new("Test", "K01", 1200.0, 1500.0);
        k.add_column(500.0);
        k.add_row(600.0);
        grid_closes(&k);
        // Maatwijziging: 1200 -> 1210 was 0,63 mm off with plain new/old scaling.
        k.frame.outer_width = 1210.0;
        k.fit_grid_to_frame();
        grid_closes(&k);
        k.frame.outer_width = 1500.0;
        k.frame.outer_height = 1700.0;
        k.fit_grid_to_frame();
        grid_closes(&k);
        // Profielbreedte 67 -> 78 verandert ook de dividerbreedte.
        k.frame.frame_width = 78.0;
        k.fit_grid_to_frame();
        grid_closes(&k);
        assert!(k.grid.columns.iter().all(|c| c.size > 0.0));
        assert!(k.grid.rows.iter().all(|r| r.size > 0.0));
    }

    #[test]
    fn typed_vak_size_stays_exact_and_neighbours_absorb() {
        let mut k = Kozijn::new("Test", "K01", 1600.0, 1500.0);
        k.add_column(500.0);
        k.add_column(900.0);
        let before: Vec<f64> = k.grid.columns.iter().map(|c| c.size).collect();
        let rows: Vec<f64> = k.grid.rows.iter().map(|r| r.size).collect();
        let mut wanted = before.clone();
        wanted[0] = 300.0;
        k.set_grid_sizes_fitted(&wanted, &rows);
        assert!(
            (k.grid.columns[0].size - 300.0).abs() < 1e-9,
            "typed value must stay exact"
        );
        grid_closes(&k);
        // The untouched vakken kept their mutual ratio.
        let r_before = before[1] / before[2];
        let r_after = k.grid.columns[1].size / k.grid.columns[2].size;
        assert!((r_before - r_after).abs() < 1e-9);
    }

    #[test]
    fn add_row_reserves_divider_space() {
        let mut k = Kozijn::new("Test", "K01", 1200.0, 1500.0);
        let inner_h = k.inner_height(); // 1366
        let fw = k.frame.frame_width;
        k.add_row(500.0);

        assert_eq!(k.grid.rows.len(), 2);
        let sum: f64 = k.grid.rows.iter().map(|r| r.size).sum();
        assert!(
            (sum + fw - inner_h).abs() < 1e-6,
            "sum {} + fw {} != inner {}",
            sum,
            fw,
            inner_h
        );
        let ratio = k.grid.rows[0].size / k.grid.rows[1].size;
        assert!((ratio - 500.0 / 866.0).abs() < 1e-6);
    }

    #[test]
    fn add_column_on_degenerate_vak_keeps_positive_sizes() {
        // A vak narrower than the divider cannot reserve the space; the split
        // still happens but sizes stay positive (no negative column widths).
        let mut k = Kozijn::new("Test", "K02", 190.0, 400.0);
        // inner width = 190 − 134 = 56 < divider width 67
        assert!(k.inner_width() < k.frame.frame_width);
        k.add_column(28.0);
        assert_eq!(k.grid.columns.len(), 2);
        assert!(k.grid.columns.iter().all(|c| c.size > 0.0));
    }
}

#[cfg(test)]
mod new_kozijn_marks {
    use super::*;

    /// Each new kozijn gets a mark of its own (#15): the app asks for `K01`
    /// every time, and a template for its own fixed mark.
    #[test]
    fn a_new_kozijn_gets_the_next_free_mark_of_its_letter() {
        let mut project = Project::new("Test", "001");
        let marks: Vec<String> = ["K01", "K01", "D01", "K01", "D01"]
            .into_iter()
            .map(|mark| project.add_new_kozijn(Kozijn::new("Kozijn", mark, 900.0, 1400.0)).mark)
            .collect();
        assert_eq!(marks, ["K01", "K02", "D01", "K03", "D02"]);
        let kept: Vec<&str> = project.kozijnen.iter().map(|k| k.mark.as_str()).collect();
        assert_eq!(kept, ["K01", "K02", "D01", "K03", "D02"]);
    }

    #[test]
    fn a_free_mark_follows_the_highest_number_and_keeps_a_mark_that_is_free() {
        let mut project = Project::new("Test", "001");
        for mark in ["K01", "K07", "Pui", "A-1"] {
            project.add_kozijn(Kozijn::new("Kozijn", mark, 900.0, 1400.0));
        }
        assert_eq!(project.free_mark("K05"), "K05", "a free mark stays");
        assert_eq!(project.free_mark("K01"), "K08", "after the highest, not into a gap");
        assert_eq!(project.free_mark("k07"), "K08", "marks differ by more than their case");
        assert_eq!(project.free_mark("Pui"), "Pui02", "a mark without a number gets one");
        assert_eq!(project.free_mark("A-1"), "A-2");
        assert_eq!(project.free_mark(" "), "K08", "an empty mark is a K");
    }
}

#[cfg(test)]
mod ornament_tests {
    use super::*;
    use crate::panel_filling::{PanelComposition, PanelFilling, PanelOrnament, PanelRelief};

    #[test]
    fn berdu_order_has_three_bars_one_leaf_and_checked_pockets() {
        let mut k=Kozijn::new("Hal","BI",1032.,2190.);
        k.interior=true;
        k.cells[0].panel_type=PanelType::Door;
        k.apply_frame_profile(ProfileRef{id:"berdu-rz200-50".into(),name:"RZ 200".into()},
            Some(67.),Some(102.),None,None).unwrap();
        assert_eq!(k.berdu_leaf(),Some((926.,2115.,40.,22.)));
        let job=r#"{"side":"right","jig":"5146000","profileId":"berdu-rz200-50","centres":[220,1910],"width":41,"depth":3}"#;
        let paired = job.replace("{", r#"{"leafPocket":{"width":32,"depth":3},"#);
        let full = paired.replacen("{",r#"{"ivana":{"diameter":2.5,"depth":30},"nemef":{"model":"4139","caseTop":960,"plateTop":920,"axis":20},"#,1);
        let complete=full.replace(r#""diameter":2.5"#,r#""diameter":2.5,"receiverDepth":16"#)
            .replace(r#""axis":20"#,r#""axis":20,"spindle":{"y":995,"tail":19},"screws":{"upper":12,"lower":226,"diameter":2,"depth":30},"strike":{"start":940,"lip":3,"offset":20,"length":152,"width":18}"#);
        assert!(k.set_hinge_routing(&complete).is_err()); // 41/32 misaligned
        k.set_hinge_routing(&complete.replace(r#""width":41"#,r#""width":32"#)).unwrap();
        let stepped=complete.replace(r#""width":41"#,r#""width":32"#)
            .replace(r#""offset":20,"length":152,"width":18"#,r#""offset":21,"length":150,"width":22,"zEnd":22"#);
        let rev=stepped.replace(r#""model":"4139""#,r#""model":"4139","revision":"9413917531_A""#);
        assert!(k.set_hinge_routing(&rev).is_err());
        k.set_hinge_routing(&rev.replace("zEnd\":22","zEnd\":19.5").replace("lip\":3","lip\":1.5")).unwrap();
        k.set_hinge_routing(&stepped).unwrap();
        assert_eq!(k.hinge_routing.as_ref().unwrap().nemef.as_ref().unwrap().strike.as_ref().unwrap().z_end,Some(22.));
        assert!(k.set_hinge_routing(&stepped.replace("150","152")).is_err());
        assert!(k.set_hinge_routing(&stepped.replace("zEnd\":22","zEnd\":65")).is_err());
        let traced=stepped.replace(r#""model":"4139""#,r#""model":"4139","cad":[{"kind":"plate","source":"test.dxf","article":"9413917531","revision":"R1","sha256":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef","variant":"4139/matrix","values":[12,226]}]"#);
        k.set_hinge_routing(&traced).unwrap();
        let ordered=traced.replace(r#""cad":"#,r#""order":{"ean":"8713515123400","lot":"TEST","revision":"R1"},"cad":"#);
        k.set_hinge_routing(&ordered).unwrap();
        assert!(k.set_hinge_routing(&ordered.replace("8713515123400","8713515136998")).is_err());
        assert!(k.set_hinge_routing(&ordered.replace("8713515123400","8713515021102")).is_err());
        let other=rev.replace("9413917531_A","4139-17-12").replace(r#"zEnd":22"#,r#"zEnd":19.5"#).replace(r#"lip":3"#,r#"lip":1.5"#);
        k.set_hinge_routing(&other).unwrap();
        let body=traced.replace("plate\"","case\"").replace("[12,226]","[40,150,17,81]");
        k.set_hinge_routing(&body).unwrap();
        assert!(k.set_hinge_routing(&body.replace("17,81","17,4")).is_err());
        assert!(k.set_hinge_routing(&traced.replace("[12,226]","[10,226]")).is_err());
        k.set_hinge_routing(&full).unwrap();
        assert!(k.set_hinge_routing(&full.replace("2.5","4.5")).is_err());
        assert!(k.set_hinge_routing(&full.replace("960","910")).is_err());
        k.set_hinge_routing(&paired).unwrap();
        assert_eq!(k.hinge_routing.as_ref().unwrap().leaf_pocket.as_ref().unwrap().width,32.);
        assert!(k.set_hinge_routing(&paired.replace("32","40")).is_err());
        k.set_hinge_routing(job).unwrap();
        assert!(k.hinge_routing.as_ref().unwrap().leaf_pocket.is_none());
        assert!(k.set_hinge_routing(&job.replace("1910","250")).is_err());
        assert_eq!(k.hinge_routing.as_ref().unwrap().centres[1],1910.);
        assert!(k.frame.member_outline(0).0.contains(&[55.5,46.]));
        let p=crate::production::compute_production_data(&k);
        assert_eq!(p.cut_list.len(),3);
        assert_eq!(p.cut_list[0].net_length_mm,2123.);
        assert_eq!(p.cut_list[0].gross_length_mm,2147.);
        assert!(p.glass_list.is_empty()&&p.glaslat_list.is_empty());
        assert_eq!(p.panel_list[0].height_mm,2115.);
        assert_eq!(crate::geometry::compute_2d_geometry(&k).frame_rects[1].height,0.);
        k.frame.outer_width=1060.;
        assert!(k.berdu_leaf().is_none());
        assert!(crate::production::compute_production_data(&k).panel_list.is_empty());
    }

    #[test]
    fn identity_and_section_set_roundtrip() {
        let mut project = Project::new("Test", "001");
        let k = project.add_new_kozijn(Kozijn::new("Test", "A", 900., 2100.));
        project.add_kozijn(Kozijn::new("Test", "B", 900., 2100.));
        assert!(project.set_frame_identity(k.id,"Test"," b ",false).is_err());
        let mut k = project.set_frame_identity(k.id,"Hal"," 001 ",true).unwrap();
        assert_eq!(k.mark, "001");
        let mut data = serde_json::to_value(&k).unwrap();
        assert!(serde_json::from_value::<Kozijn>(data.clone()).unwrap().interior);
        data.as_object_mut().unwrap().remove("interior");
        k = serde_json::from_value(data).unwrap();
        assert!(!k.interior);
        k.apply_frame_profile(ProfileRef {id:"ofs-vast-stijl".into(), name:"Vast".into()},Some(67.),Some(114.),None,None).unwrap();
        assert!(k.frame.member_outline(2).0.contains(&[62.,16.]));
        assert!(k.frame.member_outline(3).0.contains(&[50.,106.]));
    }

    /// Ornaments (#17) are kept with the kozijn under the names the app uses.
    #[test]
    fn ornaments_are_kept_with_the_kozijn() {
        let mut k = Kozijn::new("Sier", "K01", 1000.0, 1400.0);
        k.ornaments = serde_json::from_str(
            r#"[{"kind":"rosette","x":500,"y":40},
                {"kind":"drawn","x":500,"y":700,"size":300,"rotation":15,"strokes":[[[0,0],[1,1]]]}]"#,
        )
        .unwrap();
        assert_eq!(k.ornaments[0].kind, FrameOrnamentKind::Rosette);
        assert_eq!(k.ornaments[0].size, 80.0, "an ornament without a size gets the default");
        let json = serde_json::to_value(&k).unwrap();
        assert_eq!(json["ornaments"][1]["kind"], "drawn");
        assert_eq!(json["ornaments"][1]["rotation"], 15.0);
        assert_eq!(json["ornaments"][1]["strokes"][0][1][0], 1.0);
        assert!(json["ornaments"][0].get("strokes").is_none(), "no strokes are not written");
        let back: Kozijn = serde_json::from_value(json).unwrap();
        assert_eq!(back.ornaments.len(), 2);
    }

    /// A project from before the ornaments opens, and a kozijn without any
    /// writes no key for them.
    #[test]
    fn a_kozijn_without_ornaments_reads_and_writes_as_before() {
        let k = Kozijn::new("Gewoon", "K01", 1000.0, 1400.0);
        let mut json = serde_json::to_value(&k).unwrap();
        assert!(json.get("ornaments").is_none());
        json.as_object_mut().unwrap().remove("ornaments");
        let back: Kozijn = serde_json::from_value(json).unwrap();
        assert!(back.ornaments.is_empty());
    }

    /// The build-up of a panel is kept with its filling; a filling from before
    /// has none.
    #[test]
    fn a_panel_keeps_its_build_up() {
        let old: PanelFilling = serde_json::from_str(
            r#"{"fillingType":"solid","material":"multiplex","thicknessMm":24,"uValue":1.8,"color":"RAL9010"}"#,
        )
        .unwrap();
        assert!(old.composition.is_none());
        assert!(serde_json::to_value(&old).unwrap().get("composition").is_none());

        let with: PanelFilling = serde_json::from_str(
            r#"{"fillingType":"door_panel","material":"multiplex","thicknessMm":24,"uValue":1.8,"color":"RAL9010",
                "composition":{"relief":"raised","horizontalDivisions":2,"ornament":"art_nouveau","strokes":[[[0,0],[1,1]]]}}"#,
        )
        .unwrap();
        let PanelComposition { relief, horizontal_divisions, vertical_divisions, ornament, strokes } =
            with.composition.clone().unwrap();
        assert_eq!((relief, ornament), (PanelRelief::Raised, PanelOrnament::ArtNouveau));
        assert_eq!((horizontal_divisions, vertical_divisions, strokes.len()), (2, 0, 1));
        let json = serde_json::to_value(&with).unwrap();
        assert_eq!(json["composition"]["ornament"], "art_nouveau");
        assert_eq!(json["composition"]["horizontalDivisions"], 2);
    }
}

#[cfg(test)]
mod trim_part_tests {
    use super::*;

    const PARTS: &str = r#"[
        {"kind":"cap","material":"meranti","widthMm":1120,"heightMm":180,"thicknessMm":28,"x":-60,"y":-180},
        {"kind":"console","name":"Console","material":"eiken","widthMm":80,"heightMm":160,"thicknessMm":70,"x":0,"y":1400,"quantity":2}
    ]"#;

    /// Ornamental parts (#17) are kept with the kozijn under the names the app
    /// uses; one without a quantity is one.
    #[test]
    fn ornamental_parts_are_set_and_kept() {
        let mut k = Kozijn::new("Sier", "K01", 1000.0, 1400.0);
        k.set_trim_parts(PARTS).unwrap();
        assert_eq!(k.trim_parts.len(), 2);
        assert_eq!((k.trim_parts[0].kind, k.trim_parts[0].quantity), (TrimKind::Cap, 1));
        assert_eq!(k.trim_parts[0].label(), "Kap");
        assert_eq!(k.trim_parts[1].label(), "Console");
        let json = serde_json::to_value(&k).unwrap();
        assert_eq!(json["trimParts"][1]["kind"], "console");
        assert_eq!(json["trimParts"][1]["widthMm"], 80.0);
        assert!(json["trimParts"][0].get("name").is_none(), "an empty name is not written");
        let back: Kozijn = serde_json::from_value(json).unwrap();
        assert_eq!(back.trim_parts, k.trim_parts, "each part keeps its id");
        // a kozijn without any writes no key, and one from before reads
        let plain = serde_json::to_value(Kozijn::new("Gewoon", "K02", 900.0, 1400.0)).unwrap();
        assert!(plain.get("trimParts").is_none());
        assert!(serde_json::from_value::<Kozijn>(plain).unwrap().trim_parts.is_empty());
    }

    /// A part that cannot be made is refused, with what is wrong, and the
    /// parts that were there stay.
    #[test]
    fn a_part_that_cannot_be_made_is_refused_and_nothing_changes() {
        let mut k = Kozijn::new("Sier", "K01", 1000.0, 1400.0);
        k.set_trim_parts(PARTS).unwrap();
        for bad in [
            r#"[{"kind":"cap","material":"meranti","widthMm":0,"heightMm":180,"thicknessMm":28,"x":0,"y":0}]"#,
            r#"[{"kind":"cap","material":" ","widthMm":10,"heightMm":180,"thicknessMm":28,"x":0,"y":0}]"#,
            r#"[{"kind":"cap","material":"meranti","widthMm":10,"heightMm":180,"thicknessMm":28,"x":0,"y":0,"quantity":0}]"#,
            r#"[{"kind":"gargoyle","material":"meranti","widthMm":10,"heightMm":180,"thicknessMm":28,"x":0,"y":0}]"#,
            "geen json",
        ] {
            let error = k.set_trim_parts(bad).unwrap_err();
            assert!(error.to_lowercase().contains("sierde"), "{error}");
            assert_eq!(k.trim_parts.len(), 2, "after {bad}");
        }
        k.set_trim_parts("[]").unwrap();
        assert!(k.trim_parts.is_empty());
    }

    /// Two of a part stand mirrored about the centre line; the box of the
    /// frame grows by what stands outside it.
    #[test]
    fn a_pair_is_mirrored_and_the_extents_grow() {
        let mut k = Kozijn::new("Sier", "K01", 1000.0, 1400.0);
        assert_eq!(k.trim_extents(), [0.0, 0.0, 1000.0, 1400.0]);
        k.set_trim_parts(PARTS).unwrap();
        assert_eq!(k.trim_parts[0].places(1000.0), vec![-60.0], "one cap, once");
        assert_eq!(k.trim_parts[1].places(1000.0), vec![0.0, 920.0]);
        assert_eq!(k.trim_extents(), [-60.0, -180.0, 1060.0, 1560.0]);
        // a part on the centre line mirrors onto itself
        let mut centred = k.trim_parts[1].clone();
        centred.x = 460.0;
        assert_eq!(centred.places(1000.0), vec![460.0]);
        // the numbering skips nothing and is the production list's
        let numbers: Vec<usize> = k.made_trim_parts().map(|(n, _)| n).collect();
        assert_eq!(numbers, [1, 2]);
        assert!((k.trim_parts[1].volume_dm3() - 1.792).abs() < 1e-9);
    }
}

impl Project {
    /// Commit a single editor transaction, preserving project-owned profile definitions.
    pub fn edit_frames(&mut self, data:&str)->Result<(),String>{
        let edits:Vec<Kozijn>=serde_json::from_str(data).map_err(|e|e.to_string())?;
        let mut staged=Vec::new();
        for mut k in edits{
            let i=self.kozijnen.iter().position(|old|old.id==k.id).ok_or("Onbekend kozijn")?;
            if !k.frame.outer_width.is_normal() || !k.frame.outer_height.is_normal() ||
                k.frame.outer_width<=0. || k.frame.outer_height<=0. || k.cells.is_empty() ||
                k.cells.len()>10000 || k.frame.edges.len()>4 ||
                (k.layout.is_none() && k.cells.len()!=k.grid.columns.len()*k.grid.rows.len()){
                return Err("Ongeldige vakken of maatvoering".into())
            }
            if k.frame.frame_width != self.kozijnen[i].frame.frame_width {
                k.fit_grid_to_frame();
            }
            if k.frame.frame_width<=0. || k.frame.frame_depth<=0. ||
               k.inner_width()<=0. || k.inner_height()<=0. {return Err("Kozijn te klein voor deze profielset".into())}
            k.resolve_missing_sashes();
            k.frame.aansluiting.check()?;
            for (side,edge) in k.frame.edges.clone().iter().enumerate(){
                k.frame.set_edge_config(side,&serde_json::to_string(edge).map_err(|e|e.to_string())?)?;
            }
            k.frame.member_profiles=self.kozijnen[i].frame.member_profiles.clone();
            let recalc=k.studio.as_object_mut().and_then(|o|o.remove("resolveHardware"));
            if recalc==Some(serde_json::Value::Bool(true)) && !k.studio_door() {
                let geom=crate::geometry::compute_2d_geometry(&k);
                for rect in geom.cell_rects {
                    let ix=rect.cell_index;
                    let Some(cell)=k.cells.get(ix) else {continue};
                    if !cell.panel_type.is_operable() || cell.hardware_set.as_ref().is_some_and(|s|!s.auto_selected) || !cell.hardware.is_empty(){continue}
                    if k.frame.material.is_profile_system(){
                        k.select_hardware(ix,None)?;
                        continue;
                    }
                    let direction=match k.studio["cells"][ix.to_string()]["hinge"].as_str(){
                        Some("right")=>Some(OpeningDirection::Right),
                        Some("left")=>Some(OpeningDirection::Left),
                        _=>cell.opening_direction
                    };
                    k.cells[ix].hardware_set=crate::hardware::default_hardware_set(
                        cell.panel_type,direction,rect.rect.width,rect.rect.height,cell.glazing.thickness_mm,
                        &k.frame.material,cell.hardware_set.as_ref().map(|s|s.security_class).unwrap_or_default()
                    );
                }
            }
            staged.push((i,k));
        }
        for (i,k) in staged{self.kozijnen[i]=k;}
        Ok(())
    }
}

#[cfg(test)]
mod studio_tests {
    use super::*;
    #[test]
    fn edit_frame_preserves_handing_and_custom_paint(){
        let mut p=Project::new("Buiten","02");
        let mut k=p.add_new_kozijn(Kozijn::new("Raam","K1",1200.,1550.));
        k.cells[0].change_panel_type(PanelType::TurnTilt,&k.frame);
        k.studio=serde_json::json!({"resolveHardware":true,"cells":{"0":{"hinge":"right","colors":{"sash":{"outside":"RAL3005"}}}}});
        p.edit_frames(&serde_json::to_string(&[k]).unwrap()).unwrap();
        let k=&p.kozijnen[0];
        assert_eq!(k.studio["cells"]["0"]["colors"]["sash"]["outside"],"RAL3005");
        assert!(k.studio["resolveHardware"].is_null());
        assert_eq!(k.cells[0].hardware_set.as_ref().unwrap().hinges.as_ref().unwrap().side,crate::hardware::HingeSide::Right);
    }
    #[test]
    fn interior_threshold_and_batch_undo(){
        let mut p=Project::new("Binnen","01");
        let mut k=Kozijn::new("Deur","D1",1000.,2200.);
        k.interior=true;
        k.cells[0].change_panel_type(PanelType::Door,&k.frame);
        let mut k=p.add_new_kozijn(k);
        let original=serde_json::to_string(&p.kozijnen).unwrap();
        k.studio=serde_json::json!({"base":"open","doorFit":"opdek","hingeCount":3});
        p.edit_frames(&serde_json::to_string(&vec![&k]).unwrap()).unwrap();
        let prod=crate::production::compute_production_data(&p.kozijnen[0]);
        assert!(prod.aansluiting_list.iter().any(|a|a.piece_id.ends_with("-STEL")));
        assert!(prod.glass_list.is_empty());
        assert_eq!(prod.panel_list.len(),1);
        assert!(prod.hardware_list.iter().any(|a|a.component=="Paumelle"));
        assert_eq!(crate::geometry::compute_2d_geometry(&k).frame_rects[1].height,0.);
        k.studio["base"]="dust".into();
        assert_eq!(crate::geometry::compute_2d_geometry(&k).frame_rects[1].height,22.);
        let bogus=Kozijn::new("Ander","V2",1200.,1600.);
        assert!(p.edit_frames(&serde_json::to_string(&vec![&k,&bogus]).unwrap()).is_err());
        assert_eq!(p.kozijnen[0].interior_threshold(),Some(0.));
        p.edit_frames(&original).unwrap();
        assert!(p.kozijnen[0].studio.is_null());
    }
}
