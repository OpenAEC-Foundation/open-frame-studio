import {renovationStock,sideContour,stockJoint} from "../../lib/renovationSash.js";
import {wallStrips,wallBands} from "../../lib/wallReturn.js";
import {beadModel} from "../../lib/woodGlazing.js";
import {aansluitDoorsnede,sealPlanes} from "../../lib/aansluitDoorsnede.js";
import {paintMeshes} from "./paintMeshes.js";
import {routingCheck,berduLeaf,provixDoorStudy} from "../../lib/supplierSections.js";
import {strikePocket,securityPin,innerBores} from "./lockRouting.js";
import {routeJamb,machineDoor} from "./jambRouting.js";
import {hsBlanks} from "../../lib/hsBlanks.js";
import { addOrnament, addPanelDetail } from "./ornamentMesh.js";
import { Brush, Evaluator, SUBTRACTION } from "three-bvh-csg";
import { roedenOf } from "../../lib/layout.js";
import { trimRects } from "../../lib/trimParts.js";

// How far a glazing bar reaches through the pane, front to back, in mm.
const ROEDE_DEPTH = 44;
import { panelDetailPaths } from "../../lib/panelDetail.js";
import { ralToHex } from "../../lib/ral-colors.js";
import {
  ringBBox, miterEndsFor, layoutHasBuiten, collectBuitenRects,
  expandBuitenRect, decomposeSteppedFrame, rectAdjacency,
  sectionFromPoints, preferredChannel, openingHalf, memberRuns, machineRebate, sashSides, closingStock, sashReturn,
  stoppedSection, machiningSpans, stockStrip,
  jointPlaneDepths, fingerBands, fingerEndTrims, fingerPieces,
} from "../../lib/frame3d.js";
import { cellFits } from "../../lib/glazingFit.js";
import { carveTimber } from "./carveTimber.js";
import { SEAL_COLORS, jointBand, wallHole } from "./jointSeal.js";
import { contourPoints, contourSide, contourSlab, clipByLine, clipToRect, dividerSweepCuts, insetPolygon, isConcave, sweepRing, timberPlan, trimAtMasonry, splitTimberWeb } from "./curvedMesh.js";
import { dividerFootprint, frameBandFootprint, masonrySpans, touchesPocket, meshFaces, clipStock, stockMesh, dividerMesh } from "./dividerMesh.js";
import { machineTimberJoints } from "./tenonMesh.js";
import { systemClosure } from "./systemClosure.js";
import { fixedGlazingSeat, systemBeadSection } from "./systemBead.js";
import { systemProfileSolids, transformSectionSolids } from "../../lib/systemProfileSolids.js";
import { addHardware } from "./hardwareMesh.js";
// Material colors
const MATERIAL_COLORS = {
  "wood(meranti)": 0xC4956A,
  "wood(accoya)": 0xD4C5A9,
  "wood(vuren)": 0xE8D5A3,
  "wood(eiken)": 0xA07040,
  aluminum: 0xB0B0B0,
  pvc: 0xF0F0F0,
  "wood_aluminum": 0xC4956A,
};

const GLASS_COLOR = 0x88CCDD;
const PANEL_COLOR = 0xD0C8B8;
const DOOR_COLOR = 0xA08060;
const MASONRY_COLOR = 0x9C876D; // matte baksteen (borstwering onder 'buiten'-vak)
const SASH_PROUD_MM = 8; // vleugel-binnenvlak steekt iets voor het kozijn (opdek)
const SEAL_MM = 2; // modelled compressed glazing gasket at each glass face

// Operable sash types (mirror PanelType::is_operable in ofs-core).
const OPERABLE_TYPES = new Set([
  "turn_tilt", "turn", "tilt", "sliding", "door",
  "top_hung", "bottom_hung", "lift_slide", "pivot", "sash_window",
]);

// Panel-filling tint per FillingType (serde snake_case).
const FILLING_COLORS = {
  sandwich: 0xD0C8B8,
  solid: 0xB8A888,
  door_panel: 0xA08060,
  ventilation: 0x9AA0A8,
  blind: 0xC0C0C0,
};

function getMaterialKey(material) {
  if (!material) return "wood(meranti)";
  if (typeof material === "string") return material.toLowerCase();
  // Rust enum serialized as { "wood": "meranti" } or "aluminum"
  if (typeof material === "object") {
    const key = Object.keys(material)[0];
    const val = material[key];
    return `${key}(${val})`.toLowerCase();
  }
  return "wood(meranti)";
}

function getFrameColor(kozijn) {
  // #8: prefer the chosen RAL colour so the picked colour shows in 3D too;
  // fall back to the material's natural tint when no RAL is set.
  const ral = kozijn?.frame?.colorOutside;
  if (ral) {
    const hex = ralToHex(ral);
    if (typeof hex === "string" && hex[0] === "#") return parseInt(hex.slice(1), 16);
  }
  const key = getMaterialKey(kozijn?.frame?.material);
  return MATERIAL_COLORS[key] || MATERIAL_COLORS["wood(meranti)"];
}

// --- Profiel-doorsnedes (echte kozijnhout-/kamerprofiel-secties) ---
//
// crossSection-conventie van de profielbibliotheek (profiles/*.json en
// ui/src/lib/profileContour.js): [u, v]-punten in mm.
//   u: 0 = muurzijde ..... w = vakzijde (dagkant, waar het glas/vak zit)
//   v: 0 = buitenzijde ... d = binnenzijde (bouwdiepte)
// Preserve imported solid contours too: a four-point rectangle has no rebate.
function resolveProfileSection(ref, profiles) {
  if (!ref?.id || !Array.isArray(profiles)) return null;
  const def = profiles.find((p) => p.id === ref.id);
  const cs = def?.crossSection;
  if (!Array.isArray(cs) || cs.length < 3) return null;
  const pts = [];
  for (const p of cs) {
    const u = Number(p?.[0]);
    const v = Number(p?.[1]);
    if (!Number.isFinite(u) || !Number.isFinite(v)) return null;
    // Opeenvolgende dubbele punten overslaan (DXF-import herhaalt punten).
    const prev = pts[pts.length - 1];
    if (prev && Math.abs(prev[0] - u) < 1e-6 && Math.abs(prev[1] - v) < 1e-6) continue;
    pts.push([u, v]);
  }
  // Expliciet sluitpunt (gelijk aan startpunt) weglaten.
  if (pts.length > 2) {
    const [fu, fv] = pts[0];
    const [lu, lv] = pts[pts.length - 1];
    if (Math.abs(fu - lu) < 1e-6 && Math.abs(fv - lv) < 1e-6) pts.pop();
  }
  if (pts.length < 3) return null;
  let minU = Infinity, maxU = -Infinity, minV = Infinity, maxV = -Infinity;
  for (const [u, v] of pts) {
    if (u < minU) minU = u;
    if (u > maxU) maxU = u;
    if (v < minV) minV = v;
    if (v > maxV) maxV = v;
  }
  const w = maxU - minU;
  const d = maxV - minV;
  if (!(w > 0.5) || !(d > 0.5)) return null;
  // `def` rijdt mee voor sponningmetadata (glas-z in de sponning).
  const innerWalls = (Array.isArray(def.innerWalls) ? def.innerWalls : []).filter(r => Array.isArray(r) && r.length >= 3 &&
    r.every(p => Array.isArray(p) && p.length === 2 && p.every(Number.isFinite)));
  return { id: def.id, def, pts, minU, minV, w, d, innerWalls, solids: systemProfileSolids(def) };
}

import { machineMember, fittedHandle } from "./hsStudy.js";
import { addDts, ttTimber } from "./dts.js";
export function buildFrameGroup(THREE, kozijn, geometry, profiles, highlightStock=false) {
  const kozijnGroup = new THREE.Group();
  const frameColor = getFrameColor(kozijn);
  const frameDepth = kozijn.frame?.frameDepth || 114;

  // Frame material — PBR properties depend on material type
  const matKey = getMaterialKey(kozijn?.frame?.material);
  const isAluminum = matKey === "aluminum";
  const frameMat = new THREE.MeshStandardMaterial({
    color: frameColor,
    roughness: isAluminum ? 0.3 : 0.7,
    metalness: isAluminum ? 0.8 : 0.0,
  });

  // Glass material — realistic PBR glass
  const glassMat = new THREE.MeshPhysicalMaterial({
    color: GLASS_COLOR,
    transparent: true,
    opacity: 0.3,
    roughness: 0.05,
    metalness: 0.0,
    transmission: 0.9,
    ior: 1.5,
    thickness: 0.5,
    side: THREE.DoubleSide,
  });

  // Door material
  const doorMat = new THREE.MeshStandardMaterial({
    color: DOOR_COLOR,
    roughness: 0.6,
    metalness: 0.0,
  });

  const sealMat = new THREE.MeshStandardMaterial({ color: 0x343536, roughness: 0.88 });
  const sectionLineMat = new THREE.LineBasicMaterial({ color: 0x4c5054 });
  const reinforcementMat = new THREE.MeshStandardMaterial({ color: 0x77838b, metalness: 0.75, roughness: 0.45 });
  const insulatorMat = new THREE.MeshStandardMaterial({ color: 0x42474b, roughness: 0.85 });

  // Divider material (same as frame)
  const dividerMat = frameMat.clone();

  // Sash frame material (matches the frame; slightly different sheen)
  const sashMat = new THREE.MeshStandardMaterial({
    color: frameColor,
    roughness: isAluminum ? 0.3 : 0.65,
    metalness: isAluminum ? 0.8 : 0.0,
  });

  // Glazing-bead material (glaslat) — matches the frame colour
  const beadMat = new THREE.MeshStandardMaterial({
    color: frameColor,
    roughness: isAluminum ? 0.35 : 0.6,
    metalness: isAluminum ? 0.7 : 0.0,
  });

  // Helper: role-tag voor de debug-samenvatting (__OFS_3D_SUMMARY__)
  function tag(mesh, role) {
    if (mesh) mesh.userData.role = role;
    return mesh;
  }

  // Helper: create a box mesh from a 2D rect, extruded into Z
  function makeBox(rect, depth, material, zOffset = 0) {
    const geo = new THREE.BoxGeometry(rect.width, rect.height, depth);
    const mesh = new THREE.Mesh(geo, material);
    // Position: rect x,y are top-left in 2D, convert to center for Three.js
    mesh.position.set(
      rect.x + rect.width / 2,
      -(rect.y + rect.height / 2), // flip Y (2D y-down to 3D y-up)
      zOffset
    );
    mesh.castShadow = true;
    mesh.receiveShadow = true;
    return mesh;
  }

  // Helper: shrink a rect inwards by `by` mm on every side
  function insetRectBy(rect, by) {
    return {
      x: rect.x + by,
      y: rect.y + by,
      width: Math.max(1, rect.width - 2 * by),
      height: Math.max(1, rect.height - 2 * by),
    };
  }

  // --- Echte profiel-extrusies voor kozijnleden ---
  // Hergebruik binnen deze build: één THREE.Shape per profiel en één
  // ExtrudeGeometry per uniek (profiel, lengte)-paar — vakken met gelijke
  // maten delen zo hun geometrie. Meshes mogen geometrie delen: de teardown
  // in build3DKozijn/onDestroy mag dispose() dan meermaals aanroepen
  // (BufferGeometry.dispose is idempotent).
  const sectionCache = new Map(); // profileRef.id -> section | null
  const shapeCache = new Map(); // section.id -> THREE.Shape
  const extrudeCache = new Map(); // `${section.id}|${lengte}` -> ExtrudeGeometry
  const profileList = Array.isArray(profiles) ? profiles : [];

  function getSection(ref) {
    const key = ref?.id;
    if (!key) return null;
    if (sectionCache.has(key)) return sectionCache.get(key);
    const selected = resolveProfileSection(ref, profileList);
    const section = miterCorners && selected?.def?.material !== baseMat ? null : selected;
    sectionCache.set(key, section);
    return section;
  }

  function getExtrudedGeometry(section, length, mirrored) {
    const shapeKey = mirrored ? `${section.id}|m` : section.id;
    const key = `${shapeKey}|${length}`;
    let geo = extrudeCache.get(key);
    if (!geo) {
      let shape = shapeCache.get(shapeKey);
      if (!shape) {
        // Gespiegeld: u' = w - u (vakzijde wisselt van kant); ExtrudeGeometry
        // normaliseert de omgekeerde winding zelf.
        const su = (u) => (mirrored ? section.w - (u - section.minU) : u - section.minU);
        shape = (section.outlines || [section.pts]).map(ring => new THREE.Shape(
          ring.map(([x,y]) => new THREE.Vector2(su(x), y - section.minV))
        ));
        shapeCache.set(shapeKey, shape);
      }
      geo = new THREE.ExtrudeGeometry(shape, { depth: length, bevelEnabled: false });
      extrudeCache.set(key, geo);
    }
    return geo;
  }

  // Eén kozijnlid als profiel-extrusie.
  //
  // Viewer-assen: X = breedte (2D x), Y = hoogte (2D y omgeklapt), Z = diepte
  // met -Z = buiten en +Z = binnen (glas en muur zitten richting -Z). De
  // shape leeft lokaal in XY (x = u = aanzichtbreedte, y = v = bouwdiepte,
  // v=0 = buiten) en wordt langs lokaal +Z over de lidlengte geëxtrudeerd.
  // De rotaties (Euler-order ZYX, numeriek geverifieerd tegen three r183):
  //   stijl  ("v"): (u, v, t) -> wereld (u, -t, v) — doorsnede in het
  //                 XZ-vlak, extrusie langs Y; u loopt naar +X
  //   dorpel ("h"): (u, v, t) -> wereld (t, u, v)  — doorsnede in het
  //                 YZ-vlak, extrusie langs X; u loopt naar +Y
  // `mirrored` klapt de doorsnede in de aanzichtrichting zodat de vakzijde
  // (u=w) naar het vak wijst: linkerstijl/onderdorpel normaal,
  // rechterstijl/bovendorpel gespiegeld; tussenleden (glas aan twee kanten)
  // blijven ongespiegeld/gecentreerd.
  // Binnenvlakken liggen vlak in één front: v=d (binnen) op Z=+frameDepth/2,
  // zodat een dieper profiel (bv. onderdorpel met waterhol) aan de
  // buitenzijde uitsteekt — zoals in het echt. De doorsnede wordt in de
  // aanzichtrichting gecentreerd op het lid als profiel- en lidbreedte
  // verschillen.
  // opts: { zInner, side, miterStart, miterEnd }
  //   zInner     — wereld-z van het binnenvlak (v=d); default frameDepth/2.
  //   side       — 'top'|'bottom'|'left'|'right': welke buitenrand het lid
  //                heeft (nodig om de verstekrichting te bepalen).
  //   miterStart — 45°-verstek op het startvlak van de extrusie (links voor
  //                "h", boven voor "v"); miterEnd idem op het eindvlak.
  // Het verstek wordt geschoren op een kloon van de extrusie: eindkap-
  // vertices schuiven langs de lid-as evenredig met hun afstand tot de
  // buitenrand, zodat twee versteklede elkaar exact op de 45°-diagonaal
  // ontmoeten (zoals de framePolygons uit de payload).
  function makeProfileMember(rect, section, material, orientation, mirrored = false, opts = {}) {
    const length = orientation === "v" ? rect.height : rect.width;
    if (!(length > 0) || !(rect.width > 0) || !(rect.height > 0)) return null;
    const zInner = typeof opts.zInner === "number" ? opts.zInner : frameDepth / 2;
    let geo = getExtrudedGeometry(section, length, mirrored);
    const crossW = orientation === "v" ? rect.width : rect.height;
    const off = (crossW - section.w) / 2;
    const shiftAt = (u) => {
      const fromEdge = opts.side === "top" || opts.side === "right" ? crossW - off - u : off + u;
      return Math.min(crossW, length / 2, Math.max(0, fromEdge));
    };
    if (opts.miterStart || opts.miterEnd) {
      geo = geo.clone();
      const pos = geo.getAttribute("position");
      for (let i = 0; i < pos.count; i++) {
        const shift = shiftAt(pos.getX(i));
        const z = pos.getZ(i);
        if (opts.miterStart && Math.abs(z) < 1e-3) pos.setZ(i, shift);
        else if (opts.miterEnd && Math.abs(z - length) < 1e-3) pos.setZ(i, length - shift);
      }
      pos.needsUpdate = true;
      geo.computeVertexNormals();
    }
    const mesh = new THREE.Mesh(geo, material);
    // The catalogue's interior paths include both air chambers and solids
    // (steel, isolators, cover caps). Show their boundaries on the cut faces.
    if (section.innerWalls?.length) {
      const lines = [];
      for (const ring of section.innerWalls) {
        for (let i = 0; i < ring.length; i++) {
          for (const end of [false, true]) {
            for (const [x, y] of [ring[i], ring[(i+1) % ring.length]]) {
              const u = mirrored ? section.w - (x-section.minU) : x-section.minU;
              const t = end ? length - (opts.miterEnd ? shiftAt(u) : 0) : opts.miterStart ? shiftAt(u) : 0;
              lines.push(u, y - section.minV, t + (end ? 0.01 : -0.01));
            }
          }
        }
      }
      const detail = new THREE.BufferGeometry();
      detail.setAttribute("position", new THREE.Float32BufferAttribute(lines, 3));
      mesh.add(new THREE.LineSegments(detail, sectionLineMat));
    }
    mesh.rotation.order = "ZYX"; // eerst de X-, dan de Z-rotatie op de vector
    const zBinnen = zInner - section.d; // v=0 hier → v=d op zInner
    if (orientation === "v") {
      mesh.rotation.set(Math.PI / 2, 0, 0);
      mesh.position.set(
        rect.x + (rect.width - section.w) / 2, // aanzicht gecentreerd op het lid
        -rect.y, // extrusie start bovenaan en loopt omlaag
        zBinnen
      );
    } else {
      mesh.rotation.set(Math.PI / 2, 0, Math.PI / 2);
      mesh.position.set(
        rect.x, // extrusie start links
        -(rect.y + rect.height) + (rect.height - section.w) / 2,
        zBinnen
      );
    }
    mesh.castShadow = true;
    mesh.receiveShadow = true;
    return mesh;
  }

  function addExtrudedMember(rect, section, material, orientation, mirrored, opts, role) {
    function add(mesh, kind) {
      if (!mesh) return;
      const footprint = opts.footprint;
      if (footprint) {
        // The core supplies the finished footprint of each physical bar, also
        // when the rectangular grid starts below the spring. Cap each material
        // at that same head contour, leaving the air chambers open on the cut.
        mesh.updateMatrix();
        const point = new THREE.Vector3();
        const faces = meshFaces(mesh, (u,v,t) => {
          point.set(u,v,t).applyMatrix4(mesh.matrix);
          return [point.x,-point.y,point.z];
        });
        mesh = stockMesh(THREE,clipStock(faces,footprint,true),mesh.material,role);
        if (!mesh) return;
        const {vertical,sourceIndex,pieceIndex} = footprint.member;
        mesh.userData.divider = {vertical,sourceIndex,pieceIndex};
      }
      if (section.def?.supplierSection && role==="frame-member") {
        if (route && opts.side===route.side && section.def.id===route.profileId)
          mesh=routeJamb(THREE,mesh,f,route);
        if(route?.nemef?.strike&&opts.side===(route.side==="left"?"right":"left")&&section.def.id===route.profileId)
          mesh=strikePocket(THREE,mesh,f,route);
        mesh.userData.profileId=section.def.id;
      }
      if (kind) mesh.userData.sectionMaterial = kind;
      if (section.def?.dividerFrame) mesh.userData.profileId = section.def.id;
      kozijnGroup.add(tag(mesh,role));
    }
    if (!section.solids) {
      add(makeProfileMember(rect, section, material, orientation, mirrored, opts));
      return;
    }
    const byMaterial = new Map();
    for (const part of section.solids) {
      if (!byMaterial.has(part.material)) byMaterial.set(part.material, []);
      byMaterial.get(part.material).push(part.points);
    }
    for (const [kind, outlines] of byMaterial) {
      const stock = { ...section, id: section.id + "|" + kind, outlines, innerWalls: [] };
      const finish = kind === "insulator" ? insulatorMat : kind === "reinforcement" ? reinforcementMat : material;
      add(makeProfileMember(rect, stock, finish, orientation, mirrored, opts),kind);
    }
  }

  const f = kozijn.frame || {};
  const fw = f.frameWidth || 67;
  const {route}=routingCheck(kozijn);
  if(route?.nemef?.fit){
    const l=route.nemef,closingRight=route.side==="left";
    for(const [i,b] of l.bolts.entries()){
      const z=(route.outside?-1:1)*(f.frameDepth/2-l.axis);
      const mat=new THREE.MeshStandardMaterial({color:l.fit[i].free?0x38738d:0xc43e22});
      let bolt;
      if(l.outlines){
        const points=l.outlines[i].map(([px,py])=>new THREE.Vector2(px-b.centre,py));
        const geo=new THREE.ExtrudeGeometry(new THREE.Shape(points),{depth:b.throwMm,bevelEnabled:false});
        // Plate X goes down the door, Y across the edge, extrusion towards the strike.
        const dir=closingRight?1:-1;
        geo.applyMatrix4(new THREE.Matrix4().set(0,0,dir,0,-1,0,0,0,0,-dir,0,0,0,0,0,1));
        bolt=new THREE.Mesh(geo,mat);
        bolt.position.set(closingRight?f.outerWidth-53:53,-l.top-l.plateTop-b.centre,z);
      }else bolt=makeBox({x:closingRight?f.outerWidth-53:53-b.throwMm,
        y:l.top+l.plateTop+b.centre-b.height/2,width:b.throwMm,height:b.height},
        b.width,mat,z);
      bolt.userData.boltFit=l.fit[i];
      kozijnGroup.add(tag(bolt,"hardware"));
    }
  }
  if(route?.ivana?.receiverDepth)for(const y of route.centres)
    kozijnGroup.add(tag(securityPin(THREE,f,route,y),"hardware"));
  const insideDoor=kozijn.interior&&!kozijn.layout&&kozijn.cells?.length===1&&kozijn.cells[0].panelType==="door"&&f.shape?.shapeType==="rectangular"?kozijn.studio:null;
  const doorDetail=insideDoor?.doorFit;
  const berdu=berduLeaf(kozijn),provix=provixDoorStudy(kozijn);
  const baseMat = matKey.startsWith("wood(") ? "wood" : matKey; // wood|pvc|aluminum|wood_aluminum
  const miterCorners = baseMat === "aluminum" || baseMat === "pvc";
  const layoutTree = kozijn.layout || null;
  const physicalSystemDividers = miterCorners && (Array.isArray(geometry.curvedDividerTimber) ||
    geometry.curvedDividers?.every(c => !c.segments.length));
  // Older geometry without individual cut pieces uses the legacy web.
  const hollowFrame = !geometry.curvedFrame || (!geometry.vDividers?.length &&
    !geometry.hDividers?.length && !layoutHasBuiten(layoutTree)) || physicalSystemDividers;
  const sweepMaterials = hollowFrame ? {reinforcement:reinforcementMat,insulator:insulatorMat} : null;
  const memberRefs = {
    top: f.topProfile || f.profile,
    bottom: f.bottomProfile || f.sillProfile || f.profile,
    left: f.leftProfile || f.profile,
    right: f.rightProfile || f.profile,
  };
  const memberDefaults = {
    top: { orientation: "h", mirrored: true },
    bottom: { orientation: "h", mirrored: false },
    left: { orientation: "v", mirrored: false },
    right: { orientation: "v", mirrored: true },
  };

  const defaultSection = getSection(f.profile);
  const frameInner = frameDepth / 2;
  const timber = baseMat === "wood" || baseMat === "wood_aluminum";
  const rebateH = f.profileSnapshot?.sponningHoogte || defaultSection?.def?.sponning?.depth ||
    geometry.sponningHoogte || (timber ? 17 : baseMat === "pvc" ? 20 : 25);

  function simpleRebate(width, depth, height, ledge, outside) {
    const h = Math.min(height, Math.max(0, width - 1));
    const v = Math.max(1, Math.min(depth - 1, ledge));
    const pts = [[0, 0], [width, 0], [width, v], [width-h, v], [width-h, depth], [0, depth]];
    if (outside) for (const p of pts) p[1] = depth - p[1];
    return sectionFromPoints(["rebate", width, depth, h, v, outside].join("|"), pts);
  }

  function fitSection(section, width, depth = section?.d || frameDepth, fit) {
    if (!section) {
      const fallbackLedge = timber ? depth - (f.profileSnapshot?.sponningDiepte || 51) : Math.min(25, depth * 0.4);
      const ledge = fit?.rebateDepth > 0 ? depth - fit.rebateDepth : fallbackLedge;
      const h = fit?.contours?.rebateHeight ?? (fit ? (fit.rebate.width - fit.day.width) / 2 : rebateH);
      return simpleRebate(width, depth, h, ledge, false);
    }
    if (section.w === width && section.d === depth) return section;
    // Keep the rebate at catalogue size when fitting a wider/narrower stock.
    const h = Math.min(section.def?.sponning?.depth || rebateH, width / 2, section.w / 2);
    const body = section.w - h;
    const resize = ([x, y]) => {
      const u = x - section.minU;
      return [u >= body ? width - (section.w - u) : u * (width-h) / body,
        (y-section.minV) * depth / section.d];
    };
    return { ...sectionFromPoints([section.id, width, depth].join("|"), section.pts.map(resize)), def: section.def,
      innerWalls: section.innerWalls?.map(r => r.map(resize)),
      solids: transformSectionSolids(section.solids, r => r.map(resize)) };
  }

  // Where no dedicated T-section is supplied, use two glazing shoulders
  // around one common carrier. Reflect at the middle of the chamber/thermal
  // break, not at the middle of a one-sided frame's overall face width.
  function systemDividerStock(section, width, depth) {
    if (section && depth > 0 && section.d !== depth) section = fitSection(section,section.w,depth);
    const uses = section?.def?.applicableAs || [];
    if (!section?.solids || !(uses.includes("frame") || uses.includes("sash"))) return section;
    const lip = Math.min(section.w/2,section.def.sponning?.depth || rebateH);
    const targetLip = Math.min(lip,width * 0.45);
    const body = section.w-lip, carrier = width-2*targetLip;
    const resize = ([x,y]) => {
      const u = x-section.minU;
      return [u < body ? targetLip+u*carrier/body : width-(section.w-u)*targetLip/lip,y];
    };
    return {...section,id:section.id+"|T|"+width,w:width,minU:0,pts:section.pts.map(resize),
      innerWalls:section.innerWalls?.map(r=>r.map(resize)),solids:transformSectionSolids(section.solids,r=>r.map(resize))};
  }

  function flipDepth(section) {
    const flip = ([u, v]) => [u, 2 * section.minV + section.d - v];
    return { ...section, id: section.id + "|flipped", pts: section.pts.map(flip),
      innerWalls: section.innerWalls?.map(r => r.map(flip)),
      solids: transformSectionSolids(section.solids, r => r.map(flip)) };
  }

  // The sill under a window or glass that comes from outside: the fall runs up
  // to the stop at the inside, as in the core (sill_outward).
  function outwardSill(section) {
    const { minU, minV, w, d } = section, rebate = section.def.sponning.depth || 17;
    const channel = preferredChannel(section, Math.min(2, w / 4), true);
    if (d < 100 || w <= rebate + 30 || (channel && channel[0] < 0.01)) return section;
    const s = d - 47, floor = w - rebate, nose = floor - Math.tan(Math.PI / 18) * (s - 3);
    const pts = [[0, 0], [nose - 3, 0], [nose, 3], [floor, s], [w, s], [w, d - 3], [w - 3, d], [0, d], [0, s], [12, s], [12, 20.4], [0, 16]];
    return { ...section, id: section.id + "|outward", pts: pts.map(([u, v]) => [u + minU, v + minV]) };
  }

  function orientPocket(section, outside) {
    // The sill drains outward even when the glazing beads are indoors.
    if (outside == null) return section;
    if (section.def?.sponning?.slopeDegrees) return outside ? outwardSill(section) : section;
    const channel = preferredChannel(section, Math.min(2, section.w / 4), outside);
    if (!channel) return section;
    const opensOutside = channel[0] < 0.01, opensInside = channel[1] > section.d - 0.01;
    if (outside ? !opensInside || opensOutside : !opensOutside || opensInside) return section;
    return flipDepth(section);
  }

  function findSashSection(cell, isDoor) {
    const selected = getSection(cell?.sashProfile);
    if (selected) return selected;
    const preferred = isDoor ? ["deurhout-studie-114x67","deur-meranti-67x114", "deurhout-54x118"]
      : ["raamhout-69x90", "raamhout-rsx-54x78"];
    for (const id of timber ? preferred : []) {
      const section = getSection({ id });
      if (section) return section;
    }
    if (defaultSection?.def?.applicableAs?.includes("sash")) return defaultSection;
    const candidates = profileList.filter(p => p.material === baseMat && p.applicableAs?.includes("sash"));
    const candidate = candidates.find(p => p.manufacturer === defaultSection?.def?.manufacturer) || candidates[0];
    return getSection(candidate) || defaultSection;
  }

  // The stepped sill and tussendorpels of the core, and what a light stands on.
  const steps = [
    ...(geometry.timberSill ? [{ made: geometry.timberSill, rect: { x: 0, y: f.outerHeight - fw, width: f.outerWidth, height: fw } }] : []),
    ...(geometry.timberRails || []).map(r => ({ made: r.section, rect: r.rect, rail: true, index: r.index })),
  ];
  const profileUnder = (cellIndex, kind) => steps.find(s => s.made.parts?.some(p => p.cellIndex === cellIndex && p.kind === kind))?.made;

  const leafCount = node => node.kind === "leaf" ? 1 : (node.children || []).reduce((n, c) => n + leafCount(c.node), 0);
  const aligned = !layoutTree || leafCount(layoutTree) === kozijn.cells?.length;
  const cells = (geometry.cellRects || []).map(cr => {
    const v = cr.vulling;
    const cell = aligned ? kozijn.cells?.[cr.cellIndex] : null;
    const type = v?.type || cell?.panelType || "fixed_glass";
    const door = type === "deur" || type === "door";
    const operable = door || type === "raam" || OPERABLE_TYPES.has(type);
    const fits = cellFits(cr, cell, f, geometry);
    const fit = fits[0];
    const source = operable ? findSashSection(cell, door) : defaultSection;
    const snap = operable ? cell?.sashProfileSnapshot || (timber ? null : f.profileSnapshot) : f.profileSnapshot;
    const side = v?.glaslat || cell?.glaslat?.position || snap?.beadPosition;
    const sourceChannel = source && preferredChannel(source, 4, false);
    const outside = side ? side === "buiten" : sourceChannel
      ? sourceChannel[0] < 0.01 && sourceChannel[1] < source.d - 0.01
      : fit?.beadPosition === "buiten";
    const opensOut = fit?.contours?.sashOpensOutward ?? (v ? v.opensOutward ?? (v.openType === "uitzet") :
      cell?.openingDirection === "outward" || (type === "top_hung" && cell?.openingDirection !== "inward"));
    const w = fit?.contours?.sashWidth ?? (fit?.sashOuter ? (fit.sashOuter.width - fit.day.width) / 2 : 0);
    const system = fit?.systemSeals;
    const depth = cell?.sashDepth || (system && (snap?.sashBuildDepth || source?.def?.ventDepth));
    const blank = operable && w > 0 ? fitSection(source, w, depth || undefined, fit) : null;
    const sash = blank && orientPocket(blank, outside);
    // The opening direction controls the frame stop, independently of the
    // side from which glass is installed in the movable sash.
    let sashInner = opensOut && sash ? -frameInner - SASH_PROUD_MM + sash.d : frameInner + SASH_PROUD_MM;
    // A projecting lip closes on a second, shallower shoulder. Measure its
    // underside on the actual frame-facing contour (u = 0 in sash coordinates).
    const lip = sash?.def?.sponning?.opdekWidth ?? sash?.def?.sponning?.opdek_width;
    let lipContact = null, sashParts = sash ? [sash] : [];
    if (lip > 0 && sash.def.material === "wood") {
      const frameChannel = s => preferredChannel({ ...s,
        pts: s.pts.map(([u,v]) => [2*s.minU + s.w-u,v]) }, Math.min(2, lip/2), opensOut);
      let frameSide = blank, channel = frameChannel(blank);
      if (channel && (opensOut ? channel[0] === 0 : channel[1] === blank.d)) {
        frameSide = flipDepth(blank);
        channel = frameChannel(frameSide);
      }
      if (channel && (opensOut ? channel[1] === sash.d : channel[0] === 0)) {
        lipContact = sashInner - sash.d + channel[opensOut ? 0 : 1];
        sashParts = sashSides(sash, frameSide);
      }
    }
    const closure = fit?.contours;
    const clearance = closure?.sashClearance;
    // Over a stepped sill the sash closes on the stop of the section, clear of
    // the aluminium profile outside it.
    const onSill = !closure && !opensOut && fit?.sashOuter &&
      profileUnder(cr.cellIndex, "stop");
    const seatDepth = onSill ? frameDepth - onSill.jambStop : closure?.sashSeatDepth ?? defaultSection?.def?.aanslagSponning?.depth;
    const frameMaterial = defaultSection?.def?.material || baseMat;
    let seatStop = null, sillReturn = null;
    const sashOverlap = onSill ? cr.rect.x - fit.sashOuter.x : closure?.sashSeat ? closure.sashOverlap : 0;
    const sashRebate = closure?.rebateHeight ?? (onSill ? fit.day.x - fit.rebate.x : 0);
    if (sash && sashOverlap > 0 && seatDepth > 0 && frameMaterial === "wood") {
      const sign = opensOut ? -1 : 1;
      seatStop = sign * (frameInner - Math.min(frameDepth - 1, seatDepth));
      const face = seatStop + sign * SEAL_MM;
      const back = opensOut ? sashInner : sashInner - sash.d;
      const returnDepth = sign * (face - back);
      const returnWidth = sashOverlap + (clearance ?? defaultSection?.def?.aanslagSponning?.clearance ?? 4);
      if (lipContact != null) {
        // Keep the factory lip and seal groove intact. Its underside seats
        // against the shallow frame stop; its body enters the second pocket.
        sashInner += face - lipContact;
        lipContact = face;
      } else if ((sash.def?.material || baseMat) === "wood" && returnDepth > 0 && returnDepth < sash.d &&
                 returnWidth < sash.w - sashRebate) {
        sashParts = sashReturn(sash, returnWidth, face - (sashInner - sash.d), opensOut);
        if (onSill) sillReturn = { width: returnWidth, from: back - 1, to: face };
      } else {
        sashInner += face - back;
      }
    }
    let systemFit = null;
    if (system?.hinged && sash && miterCorners) {
      const section = orientPocket(fitSection(defaultSection,fw),opensOut);
      const overlap = closure?.sashOverlap ?? system.sashOverlapMm ?? Math.max(0,cr.rect.x-fit.sashOuter.x);
      const keepArticle = !opensOut && !!sash.def?.articleNumber && sash.def.inwardWindowFrame === section.def?.id &&
        Number.isFinite(sash.def.sashInsideOffset);
      if (keepArticle) sashInner = frameInner + sash.def.sashInsideOffset;
      systemFit = systemClosure(section,sash,frameInner,sashInner,overlap,system,hollowFrame,keepArticle);
      if (systemFit) {
        sashParts = systemFit.parts;
        systemFit.byStock = new Map([[section.id,systemFit]]);
        systemFit.bySide = new Map();
      }
    }
    const studyMode=!fit?.contours&&fits.length===1&&sash&&renovationStock(sash.def,opensOut,outside,w,sash.d);
    const joint=studyMode&&stockJoint(studyMode,fw,frameDepth,cr.rect.x-fit.sashOuter.x,0);
    const studySides=new Map();
    if(joint){
      sashInner=joint.z+sash.d-frameInner;
      const hinge=kozijn.studio?.cells?.[cr.cellIndex]?.hinge??v?.hingeSide??cell?.hardwareSet?.hinges?.side??cell?.openingDirection;
      ["left","right","top","bottom"].forEach((side,i)=>{
        const pts=sideContour(sash.def,studyMode,i,hinge);
        studySides.set(side,{parts:[{...sash,id:sash.id+"|"+side+"|"+hinge,pts}]});
      });
    }
    return { studyMode:joint?studyMode:null,joint,studySides,rect: cr.rect, opening: cr.openingContour, fits, cellIndex: cr.cellIndex, cell, v, type, door, sash, outside, opensOut,
      sashInner, sashParts, lip, lipContact, seatStop, sillReturn, clearance, seats: [], systemFit, hardwareLeaves:cr.hardwareLeaves };
  });

  // `probe` reads the machined section without recording glazing seats.
  function rebateAtMember(section, job, side, fixedOrientation = false, probe = false) {
    if (!job || !job.fits.length) return [section];
    const fit = job.fits[0];
    if (!job.sash) {
      const stock = fixedOrientation ? section : orientPocket(section, job.outside);
      if (!probe) job.seats.push({ section: stock, side });
      return [stock];
    }
    const last = job.fits.at(-1);
    const outer = fit.sashOuter;
    const overlap = fit.contours?.sashOverlap ?? {
      left: job.rect.x - outer.x,
      right: last.sashOuter.x + last.sashOuter.width - job.rect.x - job.rect.width,
      top: job.rect.y - outer.y,
      bottom: outer.y + outer.height - job.rect.y - job.rect.height,
    }[side];
    const study=job.studyMode&&stockJoint(job.studyMode,section.w,section.d,overlap,side==="bottom"?3:0);
    if(study&&section.minU===0&&section.minV===0){
      const shape=sectionFromPoints([section.id,job.studyMode,side,overlap].join("|"),
        [[0,0],...study.stop,[0,section.d]]);
      return [{...shape,def:section.def}];
    }
    const stock = fixedOrientation ? section : orientPocket(section, job.opensOut);
    const material = stock.def?.material || baseMat;
    if (material !== "wood") {
      if (job.systemFit) {
        const {byStock,bySide} = job.systemFit;
        if (!byStock.has(stock.id)) {
          byStock.set(stock.id,systemClosure(stock,job.sash,frameInner,job.sashInner,overlap,fit.systemSeals,
            hollowFrame,job.systemFit.keepArticle));
        }
        bySide.set(side,byStock.get(stock.id));
        return [stock];
      }
      // PVC, aluminium and clad sections have manufactured channels. Set
      // the leaf against the existing stop without machining a new slot.
      if (overlap > 0) {
        const channel = preferredChannel(stock, overlap, job.opensOut);
        if (channel) {
          const stop = frameInner - stock.d + channel[job.opensOut ? 1 : 0];
          job.sashInner = job.opensOut ? Math.min(job.sashInner, stop - SEAL_MM)
            : Math.max(job.sashInner, stop + SEAL_MM + job.sash.d);
        }
      }
      return [stock];
    }
    const clearance = job.clearance ?? section.def?.aanslagSponning?.clearance ?? 4;
    const stop = job.opensOut ? job.sashInner + SEAL_MM : job.sashInner - job.sash.d - SEAL_MM;
    const v = stop - (frameInner - section.d);
    const cutHeight = Math.min(stock.w-1, Math.max(0, overlap) + clearance);
    if (job.seatStop != null) {
      const seat = job.seatStop - (frameInner - section.d);
      const stockWidth = Math.min(stock.w, Math.max(cutHeight, stock.def?.sponning?.depth || rebateH));
      const shallow = closingStock(stock, stockWidth).flatMap(s => machineRebate(s, cutHeight, seat, job.opensOut));
      if (job.lipContact == null) return shallow;
      const bodyHeight = Math.max(0, overlap - job.lip) + clearance;
      return shallow.flatMap(s => machineRebate(s, bodyHeight, v, job.opensOut));
    }
    if (job.lipContact != null && overlap > clearance) {
      const underLip = job.lipContact + (job.opensOut ? SEAL_MM : -SEAL_MM) - (frameInner-stock.d);
      const bodyHeight = Math.max(0, overlap - job.lip) + clearance;
      const parts = machineRebate(stock, cutHeight, underLip, job.opensOut)
        .flatMap(part => machineRebate(part, bodyHeight, v, job.opensOut));
      // A glazing section is already hollow at the front of the shallow lip.
      // Complete its sash stop only within that empty channel.
      const channel = preferredChannel(stock, overlap, job.opensOut);
      if (channel && overlap > bodyHeight) {
        const lo = job.opensOut ? Math.max(underLip, channel[0]) : channel[0];
        const hi = job.opensOut ? channel[1] : Math.min(underLip, channel[1]);
        if (hi > lo) {
          const x0 = stock.minU + stock.w - overlap, x1 = stock.minU + stock.w - bodyHeight;
          const y0 = stock.minV + lo, y1 = stock.minV + hi;
          parts.push({ ...stock, id: [stock.id, "lip", x0,x1,y0,y1].join("|"), innerWalls: [],
            pts: [[x0,y0], [x1,y0], [x1,y1], [x0,y1]] });
        }
      }
      return parts;
    }
    return machineRebate(stock, cutHeight, v, job.opensOut);
  }

  // The part of a span left when the member's ends (those of `member`) are
  // set back by `start` / `end`; null when nothing is left.
  function setBackWithin(span, member, vertical, start, end) {
    const axis = vertical ? "y" : "x", len = vertical ? "height" : "width";
    const lo = Math.max(span[axis], member[axis] + start);
    const hi = Math.min(span[axis] + span[len], member[axis] + member[len] - end);
    return hi - lo > 1e-6 ? { ...span, [axis]: lo, [len]: hi - lo } : null;
  }

  // The aluminium profiles on the sill and the tussendorpels, each as long as the light above it.
  if (steps.some(s => s.made.parts?.length)) {
    const alu = new THREE.MeshStandardMaterial({ color: 0xb4babf, metalness: 0.15, roughness: 0.45 });
    for (const { rect, made } of steps) for (const part of made.parts || []) {
      const section = { id: `sill|${part.kind}|${part.cellIndex}`, pts: part.outline, minU: 0, minV: 0, w: rect.height, d: frameDepth };
      const mesh = makeProfileMember({ x: part.x, y: rect.y, width: part.lengthMm, height: rect.height }, section, alu, "h", false, { side: "bottom" });
      if (mesh) kozijnGroup.add(tag(mesh, "sill-profile"));
    }
  }

  const dts=geometry.dts?.blocks?.length ? geometry.dts : null;
  if(dts) addDts(THREE,kozijnGroup,dts,f.outerHeight);
  function trimForNeut(rect){
    return dts && Math.abs(rect.y+rect.height-f.outerHeight+dts.height)<1e-5
      ? {...rect,height:rect.height-dts.timberStart+dts.height} : rect;
  }
  function addMember(rect, side, base, opts = {}, half = false) {
    if(!half && dts && side==="bottom") return;
    if(!half && insideDoor && ["open","dust","wet"].includes(insideDoor.base)&&side==="bottom"){
      if(rect.height>0)kozijnGroup.add(tag(makeBox({...rect,x:f.frameWidth,width:f.outerWidth-2*f.frameWidth},frameDepth,frameMat,0),"frame-member"));
      return;
    }
    if(!half&&doorDetail&&side!=="bottom"){
      const outside=kozijn.cells[0].openingDirection==="outward";
      const [rise,seat]=doorDetail==="opdek"?[19.5,25.5]:[17,45];
      const isHead=side==="top";
      const back={...rect};
      if(isHead)back.height-=rise;
      else{back.width-=rise;if(side==="right")back.x+=rise}
      if(back.width>0&&back.height>0&&frameDepth>seat){
        kozijnGroup.add(tag(makeBox(back,seat,frameMat,(outside?-1:1)*(frameDepth-seat)/2),"frame-member"));
        kozijnGroup.add(tag(makeBox(rect,frameDepth-seat,frameMat,(outside?1:-1)*seat/2),"frame-member"));
        return
      }
    }
    if(!half && (side==="left"||side==="right")) rect=trimForNeut(rect);
    const { orientation, mirrored } = memberDefaults[side];
    const vertical = orientation === "v";
    const width = vertical ? rect.width : rect.height;
    if (!(width > 0) || !(vertical ? rect.height : rect.width)) return;
    // The stepped sill of the core, whole over its length: what stands on it
    // needs no rebate in it.
    if(!half && side==="bottom" && geometry.timberSill && Math.abs(rect.y+rect.height-f.outerHeight)<1e-3){
      const section=sectionFromPoints("timber-sill",geometry.timberSill.outline);
      const pieces=opts.fingerStart||opts.fingerEnd ? fingerPieces(section,section.minV+section.d,opts.fingerStart,opts.fingerEnd) : null;
      if(pieces) for(const piece of pieces){
        const r=setBackWithin(rect,rect,false,piece.start,piece.end);
        if(r) addExtrudedMember(r,piece.section,frameMat,orientation,mirrored,{side,footprint:opts.footprint},"frame-member");
      } else addExtrudedMember(rect,section,frameMat,orientation,mirrored,{side,footprint:opts.footprint,miterStart:opts.start,miterEnd:opts.end},"frame-member");
      return;
    }
    // The upper half of a stepped tussendorpel; the lower one is a head like any other.
    const rail = half && side==="bottom" && steps.find(s => s.rail && Math.abs(s.rect.y-rect.y)<1e-3 && Math.abs(s.rect.height-rect.height)<1e-3);
    if(rail){
      addExtrudedMember({...rect,height:rect.height/2},openingHalf(sectionFromPoints("timber-rail",rail.made.outline)),dividerMat,orientation,mirrored,{side,footprint:opts.footprint},"divider");
      return;
    }
    // Factory sections already include the stop, wall groove and any seal kerf.
    // Re-cutting a generic pocket here would destroy the article geometry.
    if(!half && base?.def?.supplierSection && base.w===width && base.d===frameDepth){
      for(const run of memberRuns(rect,side,cells)){
        if(run.cell && !run.cell.sash)run.cell.seats.push({section:base,side});
      }
      addExtrudedMember(rect,base,frameMat,orientation,mirrored,{...opts,side},"frame-member");
      return;
    }
    const runs = memberRuns(rect, side, cells);
    for (const [i, run] of runs.entries()) {
      const stock = fitSection(base, width, undefined, !run.cell?.sash && run.cell?.fits[0]);
      const r = { ...run.rect };
      if (half) {
        if (vertical) { r.width /= 2; if (side === "left") r.x += r.width; }
        else { r.height /= 2; if (side === "top") r.y += r.height; }
      }
      const job = run.cell;
      const cutParts = rebateAtMember(stock, job, side);
      const miterStart = i === 0 && opts.start, miterEnd = i === runs.length - 1 && opts.end;
      let pocket;
      if ((stock.def?.material || baseMat) === "wood" && job?.fits.length) {
        const first = job.fits[0], last = job.fits.at(-1);
        if (first.sashOuter) {
          const pair = { ...first.sashOuter, width: last.sashOuter.x + last.sashOuter.width - first.sashOuter.x };
          pocket = insetRectBy(pair, -(stock.def?.aanslagSponning?.clearance || 4));
        } else pocket = first.rebate;
      }
      const fingerStart = i === 0 ? opts.fingerStart : null, fingerEnd = i === runs.length - 1 ? opts.fingerEnd : null;
      // A finger-jointed member is profiled over its whole length and coped
      // at the corner, so its rebate is not stopped short of the ends.
      const spans = machiningSpans(r, vertical, fingerStart || fingerEnd ? null : pocket, miterStart, miterEnd);
      for (const part of spans) {
        const pieces = part.cut ? cutParts : stoppedSection(stock);
        for (const piece of pieces) {
          const section = half ? openingHalf(piece) : piece;
          if (section.pts.length < 3) continue;
          if (fingerStart || fingerEnd) {
            for (const finger of fingerPieces(section, stock.minV + stock.d, fingerStart, fingerEnd)) {
              const rect = setBackWithin(part.rect, r, vertical, finger.start, finger.end);
              if (rect) addExtrudedMember(rect, finger.section, frameMat, orientation, mirrored,
                { side, footprint: opts.footprint }, "frame-member");
            }
            continue;
          }
          addExtrudedMember(part.rect, section, half ? dividerMat : frameMat, orientation, mirrored,
            { side, footprint: opts.footprint, miterStart: part.cut && miterStart, miterEnd: part.cut && miterEnd },
            half ? "divider" : "frame-member");
        }
      }
    }
  }

  function addDivider(rect, vertical, division, footprint) {
    if(vertical) rect=trimForNeut(rect);
    const width = vertical ? rect.width : rect.height;
    const selected = getSection(footprint?.member.profile ?? division?.dividerProfile);
    const sides = vertical ? ["left","right"] : ["top","bottom"];
    const article = selected?.def?.dividerFrame;
    if (article === f.profile?.id && article && Math.abs(selected.w - width) < 1e-6 &&
        Math.abs(selected.d - (division?.dividerDepth ?? frameDepth)) < 1e-6) {
      // Both rebates and the carrier belong to a single extrusion, including
      // asymmetric webs. Register each neighbouring seat on the actual stock.
      for (const side of sides) {
        for (const run of memberRuns(rect, side, cells)) rebateAtMember(selected, run.cell, side, true);
      }
      addExtrudedMember(rect, selected, dividerMat, vertical ? "v" : "h", false,
        { side: sides[0], footprint }, "divider");
      return;
    }
    const base = article ? defaultSection : selected || defaultSection;
    const section = miterCorners ? systemDividerStock(base, width, division?.dividerDepth) : base;
    for (const side of sides) addMember(rect, side, section, {footprint}, true);
  }

  // Frame members — de payload is leidend (leden mogen elkaar niet
  // doorsnijden of gaten laten):
  //  1. Stepped (melkmeisje, layout met 'buiten'-vak): framePolygons zijn
  //     ringen per vak; decomponeer hun unie (min vakken/dividers) tot
  //     disjuncte leden. Zo bestaat de dorpel onder het zijlicht, loopt er
  //     geen lid door de borstweringzone en ontstaan geen dubbele
  //     coplanaire boxen (z-fighting).
  //  2. Per-lid polygonen (verstek / gemengde hoeken): volgorde [top,
  //     bottom, left, right]; lidlengte = bbox van de polygon, diagonale
  //     uiteinden worden als 45°-verstek geschoren.
  //  3. Anders: de klassieke frameRects (byte-identiek grid-pad).
  const framePolys = Array.isArray(geometry.framePolygons) ? geometry.framePolygons : [];
  const steppedFrame = framePolys.length > 0 && layoutTree && layoutHasBuiten(layoutTree);
  const curve = geometry.curvedFrame;
  // a free contour, a trapezium or a triangle: pieces with straight or sampled sides
  const freeForm = !!curve && ["polygon", "trapezoid", "triangle"].includes(f.shape?.shapeType);
  const polygonDay = !curve && f.shape?.shapeType === "polygon" && geometry.trapezoidInner?.length >= 3
    ? geometry.trapezoidInner : null;
  const timberCuts = geometry.curvedTimber?.length ? timberPlan(geometry.curvedTimber) : null;
  let masonryGaps=[];
  function addSweep(outer, inner, sections, z, mat, role, pathAtDepth, plan) {
    const at = typeof sections === "function" ? sections : () => sections;
    for (const mesh of sweepRing(THREE,outer,inner,at,z,mat,role,pathAtDepth,plan?.cuts,sectionLineMat,sweepMaterials)) kozijnGroup.add(mesh);
  }
  function addSlab(outer, holes, z, thickness, mat, role) {
    const slab = contourSlab(THREE, outer, holes, z, thickness, mat);
    if (slab) kozijnGroup.add(tag(slab, role));
  }
  // A piece of timber as a slab of its own outline, with the rebates of the
  // lights round it cut out: for what a sweep round a light cannot follow.
  function addCutPiece(csg, loop, zMin, depth, mat, role, owner, rebates) {
    const slab = contourSlab(THREE, loop, [], zMin, depth, mat);
    if (!slab) return;
    const own = ringBBox(loop);
    for (const cut of rebates) {
      const b = cut.box;
      if (b.x + b.width < own.x || b.x > own.x + own.width || b.y + b.height < own.y || b.y > own.y + own.height) continue;
      const tool = contourSlab(THREE, cut.loop, [], cut.from, cut.depth, mat);
      if (!tool) continue;
      try {
        const bake = mesh => { mesh.geometry.translate(0, 0, mesh.position.z); mesh.position.z = 0; mesh.updateMatrixWorld(true); return mesh.geometry; };
        const next = csg.evaluate(new Brush(bake(slab)), new Brush(bake(tool)), SUBTRACTION).geometry;
        if (next.getAttribute("position")?.count) { slab.geometry.dispose(); slab.geometry = next; }
      } catch { /* the piece keeps its plain shape */ }
      tool.geometry.dispose();
    }
    // named, so the pen-en-gat of the core is machined into it
    Object.assign(slab.userData, owner);
    kozijnGroup.add(tag(slab, role));
  }
  /** The rebate the glass of `fit` lies in, through the open face of the timber. */
  function glazingRebate(job, fit, back, front) {
    if (!fit?.contours?.rebate?.segments.length) return null;
    const { lo, hi, outside } = glazingChannel(job, fit);
    const loop = contourPoints(fit.contours.rebate);
    if (!(hi - lo > 0.5) || loop.length < 3) return null;
    const from = outside ? back - 1 : lo, to = outside ? hi : front + 1;
    return { loop, from, depth: to - from, box: ringBBox(loop) };
  }
  function addCurvedFrame() {
    const outer = contourPoints(curve.outer);
    if (outer.length < 3) return;
    const openings = cells.filter(j => j.opening?.segments.length);
    const split = geometry.vDividers?.length || geometry.hDividers?.length || layoutHasBuiten(layoutTree);
    // Between adjacent pockets leave a continuous web, also where a mullion
    // terminates obliquely against the arch. Bound the cuts by actual stock.
    const widths = [fw, ...(geometry.vDividers || []).map(r => r.width), ...(geometry.hDividers || []).map(r => r.height)];
    const band = Math.min(...widths) * 0.48;
    const outsideBand = fw * 0.46;
    const web = split ? insetPolygon(outer, outsideBand) : outer;
    const day = contourPoints(curve.day);
    if (geometry.innerArch || freeForm) {
      // Binnenboog (#17): the lights above it are bounded by two arcs, which
      // the rebated sweeps below cannot follow. Each piece is a slab of its
      // own outline instead (so the exploded view can move it), and the
      // rebate of every light round it is cut out of it: the glazing rebate
      // of a fixed light, the rebate a sash closes into.
      const rebates = [];
      for (const job of openings) {
        const fit = job.fits[0], paths = fit?.contours;
        if (job.sash) {
          // the rebate a sash closes into: as deep as the sash, open to the
          // side it swings to
          const seat = paths?.sashSeat?.segments.length ? contourPoints(paths.sashSeat) : [];
          if (seat.length < 3 || !(job.sash.d > 0) || !Number.isFinite(job.sashInner)) continue;
          const outward = !!paths.sashOpensOutward;
          const from = outward ? frameInner - frameDepth - 1 : job.sashInner - job.sash.d;
          const to = outward ? job.sashInner : frameInner + 1;
          if (to - from > 0.5) rebates.push({ loop: seat, from, depth: to - from, box: ringBBox(seat) });
          continue;
        }
        const rebate = glazingRebate(job, fit, frameInner - frameDepth, frameInner);
        if (rebate) rebates.push(rebate);
      }
      const csg = new Evaluator(); csg.useGroups = false;
      const addPiece = (loop, mat, role, owner) => addCutPiece(csg, loop, frameInner-frameDepth, frameDepth, mat, role, owner, rebates);
      const framePieces = (geometry.curvedTimber || []).map(m => [contourPoints(m.outline), m]).filter(([loop]) => loop.length >= 3);
      if (framePieces.length) for (const [loop, m] of framePieces) addPiece(loop, frameMat, "frame-member", { timber: { role: m.role, index: m.index } });
      else addSlab(outer, [day], frameInner-frameDepth, frameDepth, frameMat, "frame-member");
      for (const piece of geometry.curvedDividerTimber || []) {
        const loop = contourPoints(piece.outline);
        if (loop.length >= 3) addPiece(loop, dividerMat, "divider", { divider: { vertical: piece.vertical, sourceIndex: piece.sourceIndex, pieceIndex: piece.pieceIndex } });
      }
      return;
    }
    const dividerParts=geometry.curvedDividerTimber ??
      (layoutTree && !geometry.cellRects?.length || geometry.curvedDividers?.every(c=>!c.segments.length) ? [] : null);
    const dividers = split && dividerParts?.map(dividerFootprint);
    const frameParts = timberCuts && geometry.curvedTimber.map(frameBandFootprint);
    if (dividers && layoutHasBuiten(layoutTree)) {
      masonryGaps=masonrySpans(day,dividers,geometry.vDividers,geometry.hDividers);
    }
    const dividerFaces = new Map();
    function dividerStock(part, job) {
      const {vertical,sourceIndex}=part.member;
      const source=(vertical ? geometry.vDividers : geometry.hDividers)[sourceIndex];
      const ref=(vertical ? kozijn.grid?.columns : kozijn.grid?.rows)?.[sourceIndex+1]?.dividerProfile;
      return fitSection(getSection(!layoutTree && ref) || defaultSection,
        vertical ? source.width : source.height, undefined, !job?.sash && job?.fits[0]);
    }
    function cutFrame(mesh, parts, owner) {
      let faces=meshFaces(mesh);
      for (const part of parts) faces=clipStock(faces,part,false);
      if (owner) faces=clipStock(faces,owner,true);
      const cut=stockMesh(THREE,faces,mesh.material,"frame-member");
      mesh.geometry.dispose();
      if (cut) {
        Object.assign(cut.userData,mesh.userData);
        for (const line of [...mesh.children]) cut.add(line);
      }
      return cut;
    }
    function pieceSection(piece, side) {
      if (piece?.role === "arc") {
        return getSection(piece.profileSide === "bottom" ? f.bottomProfile || f.profile : memberRefs.top);
      }
      return getSection(memberRefs[piece?.role || side]);
    }
    function withPiece(section, piece) {
      return piece ? { ...section, id: section.id + "|" + piece.role + piece.index, timber: piece } : section;
    }
    if (split && physicalSystemDividers) {
      // Stock around the perimeter remains a full extrusion. Each neighbouring
      // light can specify the direction of its stop or glazing pocket.
      const stocks = new Map();
      const sectionsAt = (x,y,midX=x,midY=y) => {
        const {side} = contourSide(curve.day,x,y);
        const piece = timberCuts?.at(midX,midY);
        let job, nearest = Infinity;
        for (const candidate of openings) {
          const {distance} = contourSide(candidate.opening,x,y);
          if (distance < nearest) { nearest = distance; job = candidate; }
        }
        const key = [piece?.role,piece?.index,side,job?.cellIndex].join("|");
        if (!stocks.has(key)) {
          const stock = fitSection(pieceSection(piece,side) || defaultSection,fw,undefined,!job?.sash && job?.fits[0]);
          stocks.set(key,rebateAtMember(stock,job,side).map(s => withPiece(s,piece)));
        }
        return stocks.get(key);
      };
      const cuts = dividerSweepCuts(outer,day,geometry.vDividers || [],geometry.hDividers || [],timberCuts?.cuts);
      addSweep(outer,day,sectionsAt,frameInner,frameMat,"frame-member",undefined,{cuts});
      for (const part of dividers || []) {
        const {vertical,sourceIndex} = part.member;
        const source = (vertical ? geometry.vDividers : geometry.hDividers)[sourceIndex];
        const division = !layoutTree && (vertical ? kozijn.grid?.columns : kozijn.grid?.rows)?.[sourceIndex+1];
        const [x0,y0,x1,y1] = part.box;
        const blank = vertical ? {...source,y:y0,height:y1-y0} : {...source,x:x0,width:x1-x0};
        addDivider(blank, vertical, division, part);
      }
      return;
    }
    const frameOffsets = new Map();
    const pockets = [];
    for (const job of openings) {
      const opening = contourPoints(job.opening);
      const paths = job.fits[0]?.contours;
      const planes = job.opening.segments.filter(s => s.kind === "line").map(s => {
        const dx = s.to[0]-s.from[0], dy = s.to[1]-s.from[1], length = Math.hypot(dx,dy);
        const nx = dy/length, ny = -dx/length;
        return { nx, ny, limit: nx*s.from[0] + ny*s.from[1] };
      });
      const pocketAt = depth => {
        if (!job.sash && paths && Math.abs(depth - paths.rebateHeight) < 1e-6) return contourPoints(paths.rebate);
        if (job.sash && paths?.sashSeat && Math.abs(depth - paths.sashOverlap - paths.sashClearance) < 1e-6) {
          return contourPoints(paths.sashSeat);
        }
        if (!frameOffsets.has(depth)) frameOffsets.set(depth, insetPolygon(day, -depth));
        return planes.reduce((polygon, p) => clipByLine(polygon, p.nx,p.ny,p.limit+depth), frameOffsets.get(depth));
      };
      const pocket = split ? pocketAt(band) : outer;
      pockets.push(pocket);
      const pocketBox=ringBBox(pocket);
      const neighbours=dividers && dividers.filter(part=>touchesPocket(part,pocket,pocketBox));
      const wallGaps=masonryGaps.filter(part=>touchesPocket(part,pocket,pocketBox));
      const stocks = new Map();
      const sectionsAt = (x,y,midX=x,midY=y) => {
        const { side } = contourSide(job.opening, x, y);
        const vertical = side === "left" || side === "right";
        const dividers = (vertical ? geometry.vDividers : geometry.hDividers) || [];
        const offset = vertical ? 0 : geometry.vDividers?.length || 0;
        const dividerIndex = !neighbours && split && contourSide(curve.day, x, y).distance > 0.2
          ? dividers.findIndex((r,i) => {
            const actual = geometry.curvedDividers?.[offset+i];
            if (actual) return contourSide(actual,x,y).distance < 0.2;
            return x >= r.x-0.2 && x <= r.x+r.width+0.2 && y >= r.y-0.2 && y <= r.y+r.height+0.2;
          }) : -1;
        const piece = dividerIndex < 0 ? timberCuts?.at(midX,midY) || (neighbours && timberCuts?.nearest(midX,midY)) : null;
        const key = side + "|" + dividerIndex + "|" + (piece ? piece.role + piece.index : "");
        if (stocks.has(key)) return stocks.get(key);
        let base = pieceSection(piece,side) || defaultSection, width = fw;
        if (dividerIndex >= 0) {
          const ref = (vertical ? kozijn.grid?.columns : kozijn.grid?.rows)?.[dividerIndex+1]?.dividerProfile;
          base = getSection(!layoutTree && ref) || defaultSection;
          width = vertical ? dividers[dividerIndex].width : dividers[dividerIndex].height;
        }
        const stock = fitSection(base, width, undefined, !job.sash && job.fits[0]);
        const parts = rebateAtMember(stock, job, side).map(s => {
          const strip = split ? stockStrip(s, width-band, band) : s;
          return dividerIndex >= 0 ? { ...strip, id: strip.id + "|divider", meshRole: "divider" } : withPiece(strip,piece);
        });
        stocks.set(key, parts);
        return parts;
      };
      if (!neighbours) {
        addSweep(pocket, opening, sectionsAt, frameInner, frameMat, "frame-member", pocketAt, timberCuts);
        continue;
      }
      // A rebated band crosses the butt joint into the adjoining stock. Fit
      // both profiles right up to the same nominal day and cap their ends.
      if (!timberCuts || pocket.some(([x,y])=>timberCuts.at(x,y))) {
        for (const owner of frameParts?.filter(o=>touchesPocket(o,pocket,pocketBox)) ?? [null]) {
          const piece=owner?.member;
          const stock=piece && fitSection(pieceSection(piece) || defaultSection,fw,undefined,!job.sash && job.fits[0]);
          const strips=piece && rebateAtMember(stock,job,piece.profileSide).map(s=>withPiece(stockStrip(s,fw-band,band),piece));
          for (const mesh of sweepRing(THREE,pocket,opening,strips ? ()=>strips : sectionsAt,frameInner,frameMat,"frame-member",
            pocketAt,timberCuts?.cuts,sectionLineMat)) {
            const cut=cutFrame(mesh,neighbours.concat(wallGaps),owner);
            if (cut) kozijnGroup.add(cut);
          }
        }
      }
      for (const part of neighbours) {
        const stock=dividerStock(part,job);
        const [x0,y0]=part.box;
        const side = part.member.vertical ? (job.rect.x<x0 ? "right" : "left") : (job.rect.y<y0 ? "bottom" : "top");
        const sections=rebateAtMember(stock,job,side).map(s=>stockStrip(s,stock.w-band,band));
        const collector=dividerFaces.get(part) || [];
        for (const mesh of sweepRing(THREE,pocket,opening,()=>sections,frameInner,dividerMat,"divider",pocketAt)) {
          collector.push(...clipStock(meshFaces(mesh),part,true));
          mesh.geometry.dispose();
        }
        dividerFaces.set(part,collector);
      }
    }
    if (split) {
      let frameOnlySlab;
      if (dividers) {
        const webSlab=contourSlab(THREE,web,pockets,frameInner-frameDepth,frameDepth,frameMat);
        if (webSlab) {
          const faces=meshFaces(webSlab);
          let frameFaces=faces;
          for (const part of dividers) {
            const core=clipStock(faces,part,true);
            const depth=dividerStock(part).d;
            const scaled=core.map(face=>face.map(([x,y,z])=>[x,y,frameInner+(z-frameInner)*depth/frameDepth]));
            const mesh=dividerMesh(THREE,scaled.concat(dividerFaces.get(part) || []),part,dividerMat,sectionLineMat);
            if (mesh) kozijnGroup.add(mesh);
            frameFaces=clipStock(frameFaces,part,false);
          }
          for (const wall of masonryGaps) frameFaces=clipStock(frameFaces,wall,false);
          webSlab.geometry.dispose();
          frameOnlySlab=stockMesh(THREE,frameFaces,frameMat,"frame-member");
        }
      }
      if (timberCuts) {
        const depthOf = piece => (pieceSection(piece) || defaultSection)?.d || frameDepth;
        if (frameOnlySlab || !dividers) {
          for (const mesh of splitTimberWeb(THREE,web,pockets,day,frameInner-frameDepth,frameDepth,frameMat,sectionLineMat,timberCuts,depthOf,frameOnlySlab)) kozijnGroup.add(mesh);
        }
      } else if (frameOnlySlab) kozijnGroup.add(frameOnlySlab);
      else if (!dividers) addSlab(web, pockets, frameInner-frameDepth, frameDepth, frameMat, "frame-member");
      const edges = new Map();
      addSweep(outer, web, (x,y,midX=x,midY=y) => {
        const piece = timberCuts?.at(midX,midY);
        const side = contourSide(curve.outer,x,y).side, key = piece || side;
        if (!edges.has(key)) edges.set(key, [withPiece(stockStrip(fitSection(pieceSection(piece,side) || defaultSection, fw), 0, outsideBand),piece)]);
        return edges.get(key);
      }, frameInner, frameMat, "frame-member", undefined, timberCuts);
    } else if (!openings.length) {
      addSlab(outer, [], frameInner-frameDepth, frameDepth, frameMat, "frame-member");
    }
  }
  // Finger-jointed frame corners (sormiliitos, WinMaster ADR-0018). Both
  // members reach the outer corner; per depth layer one of them stops on the
  // other's profile. Corners [TL, TR, BL, BR]; a member's start is its left
  // (rails) or top (stiles) end.
  // A frame member's section at one of its ends, after the rebate
  // machining of the opening it borders; its outlines are all the pieces.
  function machinedEnd(side, rect, atStart) {
    const vertical = memberDefaults[side].orientation === "v";
    const runs = memberRuns(rect, side, cells);
    const run = atStart ? runs[0] : runs.at(-1);
    const stock = fitSection(getSection(memberRefs[side]), vertical ? rect.width : rect.height,
      undefined, !run?.cell?.sash && run?.cell?.fits[0]);
    const parts = rebateAtMember(stock, run?.cell, side, false, true);
    return { ...stock, outlines: parts.flatMap(part => part.outlines || [part.pts]) };
  }

  function frameFingerEnds(boxes) {
    const settings = geometry.cornerSettings;
    if (!Array.isArray(settings) || !settings.some(j => j?.jointType === "finger")) return null;
    const outer = {
      x0: Math.min(...Object.values(boxes).map(b => b.x)),
      y0: Math.min(...Object.values(boxes).map(b => b.y)),
      x1: Math.max(...Object.values(boxes).map(b => b.x + b.width)),
      y1: Math.max(...Object.values(boxes).map(b => b.y + b.height)),
    };
    const stock = {};
    for (const side of ["top", "bottom", "left", "right"]) {
      const b = boxes[side], vertical = memberDefaults[side].orientation === "v";
      stock[side] = fitSection(getSection(memberRefs[side]), vertical ? b.width : b.height);
    }
    const ends = { top: ["left", "right"], bottom: ["left", "right"], left: ["top", "bottom"], right: ["top", "bottom"] };
    const corner = (a, b) => {
      const top = a === "top" || b === "top", left = a === "left" || b === "left";
      return (top ? 0 : 2) + (left ? 0 : 1);
    };
    const out = {};
    for (const side of ["top", "bottom", "left", "right"]) {
      const vertical = memberDefaults[side].orientation === "v";
      const rect = { ...boxes[side] };
      const res = { rect };
      ends[side].forEach((other, k) => {
        const joint = settings[corner(side, other)];
        if (joint?.jointType !== "finger") return;
        const through = joint.throughMember === "dorpel" ? !vertical : vertical;
        const owner = through ? side : other;
        const ownerStock = stock[owner];
        const planes = jointPlaneDepths(getSection(memberRefs[owner])?.def, ownerStock.d);
        const depth = Math.max(stock[side].d, stock[other].d);
        const bands = fingerBands(planes, depth);
        // Cope to the other member as it is really machined at this corner
        // (sash stop included), so the joint closes without gaps.
        const otherEnd = machinedEnd(other, boxes[other], ends[other].indexOf(side) === 0);
        res[k === 0 ? "start" : "end"] = fingerEndTrims(bands, through, otherEnd, otherEnd.minV + otherEnd.d);
        // Run the member out to the outer corner; the trims set it back.
        if (vertical) {
          if (k === 0) { rect.height += rect.y - outer.y0; rect.y = outer.y0; }
          else rect.height = outer.y1 - rect.y;
        } else if (k === 0) { rect.width += rect.x - outer.x0; rect.x = outer.x0; }
        else rect.width = outer.x1 - rect.x;
      });
      out[side] = res;
    }
    return out;
  }

  // The stepped sill lies under the members that stand on it: a curved frame
  // gets it in place of its swept one, and every foot is cut to its slope.
  function standOnSteps() {
    for (const step of steps) standOnStep(step);
  }
  function standOnStep({ rect, made: sill, rail, index }) {
    const height = rect.height, top = -rect.y;
    if (curve && rail) {
      // the upper half of the bar as the lights cut it makes way for the section of the core
      const bars = kozijnGroup.children.filter(m => m.userData.divider && !m.userData.divider.vertical && m.userData.divider.sourceIndex === index);
      const csg = new Evaluator(); csg.useGroups = false;
      const box = new THREE.BoxGeometry(rect.width + 200, height / 2 + 40, frameDepth + 40);
      box.translate(rect.x + rect.width / 2, top - height / 2 + (height / 2 + 40) / 2, frameInner - frameDepth / 2);
      for (const mesh of bars) {
        mesh.updateMatrix();
        const geo = mesh.geometry.clone().applyMatrix4(mesh.matrix);
        geo.computeBoundingBox();
        const { min, max } = geo.boundingBox;
        if (!geo.getAttribute("normal")) geo.computeVertexNormals();
        if (!geo.getAttribute("uv")) geo.setAttribute("uv", new THREE.Float32BufferAttribute(new Float32Array(geo.getAttribute("position").count * 2), 2));
        try {
          const low = csg.evaluate(new Brush(geo), new Brush(box), SUBTRACTION).geometry;
          if (!low.getAttribute("position")?.count) continue;
          mesh.geometry = low.applyMatrix4(mesh.matrix.clone().invert());
          const before = kozijnGroup.children.length;
          addExtrudedMember({ x: min.x, y: rect.y, width: max.x - min.x, height: height / 2 },
            openingHalf(sectionFromPoints("timber-rail", sill.outline)), dividerMat, "h", false, { side: "bottom" }, "divider");
          for (const half of kozijnGroup.children.slice(before)) half.userData.divider = { ...mesh.userData.divider };
        } catch { /* the bar keeps the rebate of the lights */ }
        geo.dispose();
      }
      box.dispose();
    } else if (curve) {
      const own = (geometry.curvedTimber || []).find(m => m.profileSide === "bottom" && m.role !== "arc");
      if (!own) return;
      for (const mesh of [...kozijnGroup.children]) {
        if (mesh.userData.timber?.role !== own.role || mesh.userData.timber.index !== own.index) continue;
        kozijnGroup.remove(mesh);
        mesh.geometry?.dispose();
      }
      const before = kozijnGroup.children.length, box = ringBBox(contourPoints(own.outline));
      addExtrudedMember({ x: box.x, y: f.outerHeight - fw, width: box.width, height: fw },
        sectionFromPoints("timber-sill", sill.outline), frameMat, "h", false, { side: "bottom" }, "frame-member");
      for (const mesh of kozijnGroup.children.slice(before)) mesh.userData.timber = { role: own.role, index: own.index };
    }
    const deepest = Math.max(...sill.outline.map(p => p[1]));
    const crown = sill.outline.filter(p => p[0] > height - 35).sort((a, b) => a[1] - b[1] || a[0] - b[0]);
    if (crown.length < 3) return;
    const under = height - 60, drop = 40;
    const section = sectionFromPoints("under-sill", [[under, -1], [crown[0][0], -1], ...crown, [height, deepest + 1], [under, deepest + 1]]);
    const tool = makeProfileMember({ x: rect.x - 1, y: rect.y, width: rect.width + 2, height: section.w },
      section, frameMat, "h", false, { side: "bottom", zInner: frameInner + 1 });
    if (!tool) return;
    tool.position.y += height - section.w + (section.minU - under);
    const bake = mesh => { mesh.updateMatrix(); return mesh.geometry.clone().applyMatrix4(mesh.matrix); };
    const cutter = new Brush(bake(tool));
    cutter.updateMatrixWorld(true);
    const csg = new Evaluator(); csg.useGroups = false;
    for (const mesh of kozijnGroup.children) {
      if (!["frame-member", "divider"].includes(mesh.userData.role) || !mesh.geometry?.attributes?.position) continue;
      const geo = bake(mesh);
      geo.computeBoundingBox();
      if (Math.abs(geo.boundingBox.min.y - top) > 0.6 || geo.boundingBox.max.x < rect.x + 0.6 || geo.boundingBox.min.x > rect.x + rect.width - 0.6) continue;
      const pos = geo.getAttribute("position");
      for (let i = 0; i < pos.count; i++) if (pos.getY(i) < top + 0.6) pos.setY(i, top - drop);
      geo.computeVertexNormals();
      if (!geo.getAttribute("uv")) geo.setAttribute("uv", new THREE.Float32BufferAttribute(new Float32Array(pos.count * 2), 2));
      try {
        const foot = new Brush(geo);
        foot.updateMatrixWorld(true);
        const cut = csg.evaluate(foot, cutter, SUBTRACTION).geometry;
        if (cut.getAttribute("position")?.count) mesh.geometry = cut.applyMatrix4(mesh.matrix.clone().invert());
      } catch { /* the member keeps its square foot */ }
      geo.dispose();
    }
    cutter.geometry.dispose();
  }

  if (curve) {
    addCurvedFrame();
    standOnSteps();
    machineTimberJoints(THREE, kozijnGroup, geometry.curvedDividerTimber, frameInner, geometry.archJoints);
  } else if (polygonDay) {
    addSlab(geometry.trapezoidOuter, [polygonDay], -frameInner, frameDepth, frameMat, "frame-member");
  } else if (steppedFrame) {
    const ow = f.outerWidth || geometry.outerRect?.width || 0;
    const oh = f.outerHeight || geometry.outerRect?.height || 0;
    const vakRects = (geometry.cellRects || []).map((c) => c.rect);
    const holeRects = [
      ...vakRects,
      ...(geometry.vDividers || []),
      ...(geometry.hDividers || []),
    ];
    const rings = framePolys.map(ringBBox);
    for (const m of decomposeSteppedFrame(rings, holeRects)) {
      const orientation = m.width >= m.height ? "h" : "v";
      const adj = rectAdjacency(m, vakRects);
      let side;
      if (orientation === "h") {
        // Vak boven het lid (2D) → het gedraagt zich als onderdorpel;
        // vak eronder → bovendorpel. Sponning wijst zo naar het vak.
        if (adj.top && !adj.bottom) side = "bottom";
        else if (adj.bottom && !adj.top) side = "top";
        else side = m.y < oh / 2 ? "top" : "bottom";
      } else {
        if (adj.right && !adj.left) side = "left";
        else if (adj.left && !adj.right) side = "right";
        else side = m.x < ow / 2 ? "left" : "right";
      }
      addMember(m, side, getSection(memberRefs[side]));
    }
  } else if (framePolys.length === 4) {
    const sides = ["top", "bottom", "left", "right"];
    const boxes = Object.fromEntries(sides.map((side, i) => [side, ringBBox(framePolys[i])]));
    const fingers = timber ? frameFingerEnds(boxes) : null;
    sides.forEach((side, i) => {
      const poly = framePolys[i];
      addMember(fingers?.[side]?.rect ?? boxes[side], side, getSection(memberRefs[side]),
        { ...miterEndsFor(poly, memberDefaults[side].orientation),
          fingerStart: fingers?.[side]?.start, fingerEnd: fingers?.[side]?.end });
    });
  } else {
    const rects = geometry.frameRects || [];
    const sides = ["top", "bottom", "left", "right"];
    const fingers = timber && rects.length === 4
      ? frameFingerEnds(Object.fromEntries(sides.map((side, i) => [side, rects[i]])))
      : null;
    rects.forEach((rect, i) => {
      const side = sides[i];
      if (side) addMember(fingers?.[side]?.rect ?? rect, side, getSection(memberRefs[side]),
        fingers ? { fingerStart: fingers[side]?.start, fingerEnd: fingers[side]?.end } : undefined);
    });
  }

  // 'Buiten'-vakken (melkmeisje-borstwering): metselwerkvolume in plaats van
  // een zwart gat, doorgetrokken tot de buitenrand aan zijden zonder kozijn.
  if (layoutTree && geometry.innerRect && layoutHasBuiten(layoutTree)) {
    const masonryMat = new THREE.MeshStandardMaterial({
      color: MASONRY_COLOR, roughness: 0.95, metalness: 0.0,
    });
    for (const gap of masonryGaps) addSlab(gap.loop,[],-frameInner,frameDepth,masonryMat,"masonry");
    for (const b of collectBuitenRects(layoutTree, geometry.innerRect, geometry.layoutDividerWidth ?? fw)) {
      const r = expandBuitenRect(b, geometry.innerRect, fw);
      if (curve) {
        const boundary = clipToRect(contourPoints(curve.outer), r);
        if (boundary.length >= 3) {
          for (const mesh of [...kozijnGroup.children]) {
            if (mesh.userData.role !== "masonry") trimAtMasonry(THREE, mesh, r);
          }
          addSlab(boundary, [], -frameInner, frameDepth, masonryMat, "masonry");
        }
        continue;
      }
      // 1 mm terugliggend aan beide dieptezijden: geen coplanaire vlakken
      // met muur (achter) of kozijnbinnenvlak (voor).
      kozijnGroup.add(tag(makeBox(r, frameDepth - 2, masonryMat, 0), "masonry"));
    }
  }

  // In system grids the transoms butt against continuous mullions. A free
  // subdivision has its own split order and already has disjoint rectangles.
  function dividerSegments(rect, vertical, others) {
    const [along,length,across,width] = vertical ? ["y","height","x","width"] : ["x","width","y","height"];
    const end = rect[along]+rect[length];
    const stops = others.filter(r => r[across] <= rect[across] && r[across]+r[width] >= rect[across]+rect[width] &&
      r[along] < end && r[along]+r[length] > rect[along]).sort((a,b)=>a[along]-b[along]);
    const segments = [];
    let start = rect[along];
    for (const stop of stops) {
      if (stop[along] > start) segments.push({...rect,[along]:start,[length]:stop[along]-start});
      start = Math.max(start,stop[along]+stop[length]);
    }
    if (end > start) segments.push({...rect,[along]:start,[length]:end-start});
    return segments;
  }
  const continuousMullions = miterCorners && !layoutTree;
  if (!curve) for (const vertical of [true,false]) {
    const members = (vertical ? geometry.vDividers : geometry.hDividers) || [];
    const cross = (vertical ? geometry.hDividers : geometry.vDividers) || [];
    const grid = vertical ? kozijn.grid?.columns : kozijn.grid?.rows;
    for (const [i,rect] of members.entries()) {
      const division = !layoutTree && grid?.[i+1];
      const segments = vertical === continuousMullions ? [rect] : dividerSegments(rect,vertical,cross);
      for (const segment of segments) {
        if (polygonDay) addSlab(clipToRect(polygonDay, segment), [], -frameInner, frameDepth, dividerMat, "divider");
        else addDivider(segment, vertical, division);
      }
    }
  }

  if (!curve) standOnSteps();

  // Corner joints of a rectangular sash. Systems keep their mitres; timber
  // sashes follow the frame's sash joint (stiles through by default).
  function sashCorners(job) {
    const joint = kozijn.frame?.sashJoint;
    if (miterCorners || !joint || job.systemFit) return { miter: miterCorners, stilesThrough: true };
    const stilesThrough = joint.throughMember !== "dorpel";
    if (joint.jointType === "verstek") return { miter: true, stilesThrough };
    if (joint.jointType !== "finger") return { miter: false, stilesThrough };
    const sash = job.sash, innerV = sash.minV + sash.d;
    const flipped = String(sash.id).includes("|flipped");
    const bands = fingerBands(jointPlaneDepths(sash.def, sash.d, flipped), sash.d);
    return { miter: false, stilesThrough, finger: { stilesThrough,
      through: fingerEndTrims(bands, true, sash, innerV),
      tenon: fingerEndTrims(bands, false, sash, innerV) } };
  }

  function addRing(rect, section, zInner, mat, role, miter = false, stilesThrough = false, sash = null, openBelow = false) {
    const w = section.w;
    const finger = sash?.finger;
    const cutV = miter || stilesThrough || finger ? 0 : w;
    const cutH = !miter && stilesThrough && !finger ? w : 0;
    const members = {
      top: { x: rect.x + cutH, y: rect.y, width: rect.width - 2*cutH, height: w },
      bottom: { x: rect.x + cutH, y: rect.y + rect.height-w, width: rect.width - 2*cutH, height: w },
      left: { x: rect.x, y: rect.y + cutV, width: w, height: rect.height - 2*cutV },
      right: { x: rect.x + rect.width-w, y: rect.y + cutV, width: w, height: rect.height - 2*cutV },
    };
    // the wisseldorpel of a verticaal schuifraam is slimmer than the other rails
    const slim = sash?.narrow && sash.narrow.width < w - 0.5 ? sash.narrow : null;
    if (slim?.side === "top") members.top.height = slim.width;
    if (slim?.side === "bottom") Object.assign(members.bottom, { y: rect.y + rect.height - slim.width, height: slim.width });
    if (openBelow) delete members.bottom;
    for (const [side, r] of Object.entries(members)) {
      const { orientation, mirrored } = memberDefaults[side];
      for (const part of machiningSpans(r, orientation === "v", finger ? null : sash?.pocket, miter, miter)) {
        const stocks = sash?.bySide?.get(side)?.parts ?? sash?.profiles;
        const pieces = slim?.side === side ? [fitSection(section, slim.width)] : !sash || sash.meetingSide===side ? [section] : part.cut ? stocks : stoppedSection(stocks.at(-1));
        for (const piece of pieces) {
          if (finger) {
            const vertical = orientation === "v";
            const trims = vertical === finger.stilesThrough ? finger.through : finger.tenon;
            const innerV = section.minV + section.d;
            for (const p of fingerPieces(piece, innerV, trims, trims)) {
              const piece = setBackWithin(part.rect, r, vertical, p.start, p.end);
              if (piece) addExtrudedMember(piece, p.section, mat, orientation, mirrored, { side, zInner }, role);
            }
            continue;
          }
          addExtrudedMember(part.rect, piece, mat, orientation, mirrored,
            { side, zInner, miterStart: miter, miterEnd: miter }, role);
        }
      }
    }
  }

  function ringSection(w, d, bevel = 0, outside = false) {
    const b = Math.min(bevel, w / 2, d / 2);
    const pts = b > 0 ? [[0,0], [w,0], [w,d-b], [w-b,d], [0,d]] : [[0,0], [w,0], [w,d], [0,d]];
    if (outside) for (const p of pts) p[1] = d - p[1];
    return sectionFromPoints(["ring", w, d, b, outside].join("|"), pts);
  }

  // Head and foot of the stiles are cut away with the return of the rails, so
  // the leaf closes on the stop over its whole width.
  function cutReturn(meshes, outer, width, from, to) {
    const csg = new Evaluator(); csg.useGroups = false;
    for (const y of [outer.y - 1, outer.y + outer.height - width]) {
      const tool = makeBox({ x: outer.x - 1, y, width: outer.width + 2, height: width + 1 }, to - from, sashMat, (from + to) / 2);
      tool.updateMatrix();
      const cutter = new Brush(tool.geometry.applyMatrix4(tool.matrix));
      cutter.updateMatrixWorld(true);
      for (const mesh of meshes) {
        mesh.updateMatrix();
        const geo = mesh.geometry.clone().applyMatrix4(mesh.matrix);
        if (!geo.getAttribute("uv")) geo.setAttribute("uv", new THREE.Float32BufferAttribute(new Float32Array(geo.getAttribute("position").count * 2), 2));
        try {
          const next = csg.evaluate(new Brush(geo), cutter, SUBTRACTION).geometry;
          if (next.getAttribute("position")?.count) mesh.geometry = next.applyMatrix4(mesh.matrix.clone().invert());
        } catch { /* the stile keeps its full end */ }
        geo.dispose();
      }
      cutter.geometry.dispose();
    }
  }

  /** The bead under this pane is an aluminium one on the sill. */
  const beadOnSill = job => !!profileUnder(job.cellIndex, "outsideBead");

  function addTimberBeads(r,base,foot,contact,outside,open=false){
    const models=[0,1,2,3].map(i=>beadModel(kozijn,i));
    const gap=outside&&models[3]?.label.startsWith("Neuslat")?4:0;
    const top=models[2]?.height??base.w, bottom=models[3]?models[3].height+(models[3].rise||0):base.w;
    for(const [i,side] of ["left","right","top","bottom"].entries()){
      if(open&&i===3)continue;
      const model=models[i];
      const section=model?sectionFromPoints(["lat",model.label,outside].join("|"),
        model.points.map(([u,v])=>[u,outside?-v:v])):base;
      const start=model?Math.min(...model.points.map(p=>p[0])):0;
      const length=r.height-top-bottom-gap;
      const rect=i<2?{x:i===0?r.x+start:r.x+r.width-section.w-start,y:r.y+top,width:section.w,height:length}
        :{x:r.x,y:i===2?r.y+start:r.y+r.height-section.w-start,width:r.width,height:section.w};
      const {orientation,mirrored}=memberDefaults[side];
      const zInner=contact+(outside?0:model?section.d:foot);
      addExtrudedMember(rect,section,beadMat,orientation,mirrored,{side,zInner},"bead");
    }
  }

  // Where the pane of `fit` sits in the depth of its host: the glazing
  // channel from `lo` to `hi`, open to the outside or to the inside.
  function glazingChannel(job, fit) {
    const { day, glass } = fit;
    const hostInner = job.sash ? job.sashInner : frameInner;
    const seats = job.sash ? [{ section: job.sash }] : job.seats;
    if (!seats.length) seats.push({ section: fitSection(defaultSection, fw) });
    const paths = fit.contours;
    const paneCover = paths ? paths.rebateHeight - paths.edgeClearance : (glass.width - day.width) / 2;
    const filling = job.door && job.cell?.panelFilling;
    const thickness = filling?.thicknessMm || fit.glassThickness || job.cell?.glazing?.thicknessMm || 24;
    const sealDepth = fit.sealThickness ?? SEAL_MM;
    const fixedSeat = !paths && !job.sash && !job.outside && seats.every(s => s.section.id === seats[0].section.id)
      && fixedGlazingSeat(seats[0].section, paneCover, thickness, sealDepth);
    // A sill upstand or a deeper head can limit the common glazing channel.
    const channels = seats.map(({ section }) => {
      const channel = fixedSeat?.channel || preferredChannel(section, paneCover, job.outside);
      if (!channel) return null;
      const origin = hostInner - section.d;
      return { lo: origin + channel[0], hi: origin + channel[1],
        outside: channel[0] < 0.01 && channel[1] < section.d - 0.01 };
    }).filter(Boolean);
    const outside = job.outside ?? (channels.length ? channels.every(c => c.outside) : fit.beadPosition === "buiten");
    const lo = channels.length ? Math.max(...channels.map(c => c.lo)) : hostInner;
    const hi = channels.length ? Math.min(...channels.map(c => c.hi)) : hostInner;
    return { hostInner, seats, paths, paneCover, filling, thickness, sealDepth, fixedSeat, outside, lo, hi };
  }

  function addGlazing(job, fit) {
    const { day, glass, rebate } = fit;
    if (!(glass?.width > 0 && glass.height > 0 && day?.width > 0 && day.height > 0)) return;
    const { hostInner, seats, paths, paneCover, filling, thickness, sealDepth, fixedSeat, outside, lo, hi } = glazingChannel(job, fit);
    const face = outside ? hi - sealDepth : lo + sealDepth;
    const dir = outside ? -1 : 1;
    const beadFace = face + dir * thickness;
    if (paths) {
      addSlab(contourPoints(paths.glass), [], Math.min(face,beadFace), thickness, filling ? doorMat : glassMat, filling ? "door" : "glass");
    } else {
      kozijnGroup.add(tag(makeBox(glass, thickness, filling ? doorMat : glassMat,
        face + dir * thickness / 2), filling ? "door" : "glass"));
    }
    // the division and the relief of a door panel, on its face as on a fixed panel
    if (filling?.composition) addPanelDetail(THREE, kozijnGroup, panelDetailPaths(day, filling.composition), Math.min(face, beadFace) - .3);

    const beadHeight = fit.beadHeight || job.cell?.glaslat?.heightMm || geometry.glaslatHoogte || 17;
    // Use the same stock dimensions as the drawing and cut list. A selected
    // bead can stand proud of the frame when the glazing package is thick.
    const foot = fit.beadWidth || seats[0].section.def?.glaslatWidth || geometry.glaslatBreedte || 15;
    const sealHeight = Math.min(5, Math.max(1, paneCover));
    if (foot > 0.1) {
      const z = beadFace + dir * sealDepth + (outside ? 0 : foot);
      const bead = ringSection(beadHeight, foot, 2, outside);
      const clipped = !paths && !outside && systemBeadSection(seats, hostInner, beadFace + sealDepth,
        (rebate.width - day.width) / 2, beadHeight, foot, sealHeight, (rebate.width - glass.width) / 2);
      // A light above a binnenboog (#17) lies between two arcs: its bead is a
      // flat band of that shape, since a sweep cannot go round it.
      const arcRadii = paths ? paths.day.segments.filter(s => s.kind === "arc").map(s => s.radius) : [];
      const ringSector = !!geometry.innerArch && arcRadii.some(r => Math.abs(r - arcRadii[0]) > 0.01) || !!paths && isConcave(contourPoints(paths.day));
      if (ringSector) {
        const start = beadFace + dir * sealDepth;
        addSlab(contourPoints(paths.rebate), [contourPoints(paths.beadInner)], Math.min(start, start + dir * foot), foot, beadMat, "bead");
        return;
      }
      if (paths) addSweep(contourPoints(paths.rebate), contourPoints(paths.beadInner), [bead], z, beadMat, "bead");
      else if (!filling&&[0,1,2,3].some(i=>beadModel(kozijn,i))) addTimberBeads(rebate,bead,foot,beadFace+dir*sealDepth,outside,beadOnSill(job));
      else if (clipped) addRing(insetRectBy(rebate, clipped.section.minU), clipped.section,
        clipped.zInner, beadMat, "bead", fit.beadMitered ?? true);
      else addRing(rebate, bead, z, beadMat, "bead", fit.beadMitered ?? true, false, null, beadOnSill(job));
    }
    if (!(sealDepth > 0)) return;
    if (paths) {
      const gasket = ringSection(sealHeight, sealDepth);
      function gasketAt(contour, z) {
        const edge = contourPoints(contour);
        addSweep(insetPolygon(edge, 1-sealHeight), insetPolygon(edge, 1), [gasket], z, sealMat, "seal");
      }
      gasketAt(paths.day, face + (outside ? sealDepth : 0));
      if (foot > 0.1) gasketAt(paths.beadInner, beadFace + (outside ? 0 : sealDepth));
      return;
    }
    const setback = fixedSeat?.sealSetback || 0;
    const outsideSealHeight = Math.min(sealHeight, paneCover - setback + 1);
    const sealOuter = insetRectBy(day, -outsideSealHeight + 1 - setback);
    addRing(sealOuter, ringSection(outsideSealHeight, sealDepth), face + (outside ? sealDepth : 0), sealMat, "seal");
    if (foot > 0.1) {
      const beadSealRect = insetRectBy(rebate, beadHeight-sealHeight+1);
      addRing(beadSealRect, ringSection(sealHeight, sealDepth), beadFace + (outside ? 0 : sealDepth), sealMat, "seal");
    }
  }

  function addCurvedSash(job, fit) {
    const paths = fit.contours;
    const outer = contourPoints(paths.sashOuter), day = contourPoints(paths.day);
    if (paths.sashTimber?.length && isConcave(outer)) {
      // beside a bent mullion or over a binnenboog: piece by piece
      const back = job.sashInner - job.sash.d, csg = new Evaluator();
      csg.useGroups = false;
      const rebate = glazingRebate(job, fit, back, job.sashInner);
      for (const m of paths.sashTimber) {
        const loop = contourPoints(m.outline);
        if (loop.length >= 3) addCutPiece(csg, loop, back, job.sash.d, sashMat, "sash",
          { timber: m, leaf: { cellIndex: job.cellIndex, side: paths.sashLeaf || null } }, rebate ? [rebate] : []);
      }
      return;
    }
    const plan = paths.sashTimber?.length ? timberPlan(paths.sashTimber) : null;
    const stocks = new Map();
    const returns = new Map();
    function sectionsAt(x, y, midX = x, midY = y) {
      if (job.systemFit && job.fits.length===2) {
        const left=fit===job.fits[0], meetingX=left ? fit.day.x+fit.day.width : fit.day.x;
        if (Math.abs(x-meetingX)<0.15) return [job.sash];
      }
      if (job.systemFit) {
        const parts=job.systemFit.bySide.get(contourSide(paths.day,x,y).side)?.parts || job.sashParts;
        if (!sweepMaterials || parts.length<2 || !job.sash.solids) return parts;
        // The fitted return is sliced at changes in the frame nose. Join its
        // strips before sweeping to avoid internal surfaces at every level.
        if (!returns.has(parts)) returns.set(parts,[{...job.sash,id:parts.map(p=>p.id).join("/"),
          solids:parts.flatMap(p=>p.solids)}]);
        return returns.get(parts);
      }
      const member = plan?.at(midX, midY);
      if (!member) return job.sashParts;
      if (!stocks.has(member)) {
        stocks.set(member, job.sashParts.map(s => ({ ...s,
          id: s.id + "|" + member.role + member.index, timber: member,
          leaf: { cellIndex: job.cellIndex, side: paths.sashLeaf || null } })));
      }
      return stocks.get(member);
    }
    // Erosion from the outside also preserves a short edge which disappears
    // at the narrower day contour of an off-centre curved leaf.
    const profileAt = depth => Math.abs(depth - paths.rebateHeight) < 1e-6
      ? contourPoints(paths.rebate) : insetPolygon(outer, job.sash.w - depth);
    addSweep(outer, day, sectionsAt, job.sashInner, sashMat, "sash", profileAt, plan);
  }

  function addSystemSeals(job) {
    const {rect} = job;
    const corners = [[rect.x,rect.y],[rect.x+rect.width,rect.y],[rect.x+rect.width,rect.y+rect.height],[rect.x,rect.y+rect.height]];
    const opening = job.opening || {segments:corners.map((from,i)=>({kind:"line",from,to:corners[(i+1)%4]}))};
    const day = contourPoints(opening);
    const systems = new Set([job.systemFit,...job.systemFit.bySide.values()]);
    for (const level of ["inner","middle","outer"]) {
      for (const [field,material,role] of [["stop",frameMat,"system-stop"],["rubber",sealMat,"sash-seal"]]) {
        const shapes = new Map();
        for (const system of systems) {
          const points = system?.seals.find(seal=>seal.level===level)?.[field];
          if (points) shapes.set(system,points);
        }
        if (!shapes.size) continue;
        const common = sectionFromPoints(role,[...shapes.values()].flat());
        const sections = new Map([...shapes].map(([system,pts],i)=>[system,[{...common,pts,id:role+i}]]));
        const at = (x,y) => sections.get(job.systemFit.bySide.get(contourSide(opening,x,y).side) || job.systemFit) || [];
        const path = depth => insetPolygon(day,common.minU+common.w-depth);
        for (const mesh of sweepRing(THREE,path(common.w),path(0),at,common.minV+common.d,material,role,path)) {
          mesh.userData.systemSeal = {cellIndex:job.cellIndex,level};
          kozijnGroup.add(mesh);
        }
      }
    }
  }

  // The HS opening has two leaves on separate tracks. Keep any transom above it.
  const study=geometry.hsStudy;
  const mount=study?.installed;
  const isLiftBay=job=>mount?.cell===job.cellIndex || dts?.track && Math.abs(job.rect.y+job.rect.height-f.outerHeight+dts.height)<1e-4;
  for (const job of cells) {
    if(doorDetail){
      const o=doorDetail==="opdek",r=job.rect,rise=(o?19.5:17)-3;
      const gap=insideDoor.gap??(o?20:22);
      const leaf={x:r.x-rise,y:r.y-rise,width:r.width+2*rise,height:r.height+rise-gap};
      const sign=kozijn.cells[0].openingDirection==="outward"?-1:1;
      const seat=o?25.5:45,thick=o?23:40;
      if(leaf.height>0){
        kozijnGroup.add(tag(makeBox(leaf,thick,doorMat,sign*(frameInner-seat+2+thick/2)),"door"));
        if(o)kozijnGroup.add(tag(makeBox({x:leaf.x-10,y:leaf.y-10,width:leaf.width+20,height:leaf.height+10},17,doorMat,sign*(frameInner-seat+2+thick+8.5)),"door"));
        const count=insideDoor.hingeCount||3,right=(insideDoor.cells?.[0]?.hinge||kozijn.cells[0].openingDirection)==="right";
        for(let i=0;i<count;i++){
          const barrel=new THREE.Mesh(new THREE.CylinderGeometry(o?7:5,o?7:5,o?65:76,16),new THREE.MeshStandardMaterial({color:0x939698,metalness:.65}));
          barrel.position.set(right?leaf.x+leaf.width:leaf.x,-leaf.y-160-(leaf.height-320)*i/(count-1),sign*(frameInner+(o?16:4)));
          kozijnGroup.add(tag(barrel,"hardware"));
        }
      }
      continue
    }
    if(provix){
      // Clearance model only. Detail 6 supplies no leaf order or sill dimensions.
      for(const [x,v,d] of [[53,0,64],[75,64,15]]){
        const width=f.outerWidth-2*x,height=job.rect.height-6;
        if(width>0&&height>0){
          const slab=makeBox({x,y:job.rect.y+3,width,height},d,doorMat,-frameInner+v+d/2);
          kozijnGroup.add(tag(v===0?machineDoor(THREE,slab,f,route):innerBores(THREE,slab,f,route),"door"));
        }
      }
      continue;
    }
    if(berdu){
      if(berdu.standard){
        let door=makeBox({x:53,y:53,width:berdu.width,height:berdu.height},berdu.thickness,
          doorMat,frameInner-berdu.thickness/2);
        door=machineDoor(THREE,door,f,route);
        kozijnGroup.add(tag(door,"door"));
      }
      continue;
    }
    if(mount && mount.cell===job.cellIndex){
      for(const moving of [false,true]){
        const {x,y,width:w,height:h}=moving?mount.moving:mount.fixed;
        const s=mount.stile,z=(moving?mount.axis:mount.fixed_axis)-frameDepth/2;
        const role=moving?"hs-sliding":"hs-fixed";
        for(const {suffix,start:[u,v],size:[width,height],outline} of hsBlanks(w,h,s,mount.depth,study.input.system==="ro")){
          const part=tag(makeBox({x:x+u,y:y+h-v-height,width,height},mount.depth,sashMat,z),role);
          if(outline){
            const shape=new THREE.Shape(outline.map(([a,b])=>new THREE.Vector2(a-width/2,b-height/2)));
            part.geometry.dispose();
            part.geometry=new THREE.ExtrudeGeometry(shape,{depth:mount.depth,bevelEnabled:false}).translate(0,0,-mount.depth/2);
          }
          if(moving){
            part.userData.hsPiece=mount.member.slice(0,-2)+suffix;
            if(suffix!=="DB")machineMember(part,study,part.userData.hsPiece===mount.member);
          }
          kozijnGroup.add(part);
        }
        const fit=job.fits[moving===mount.left?0:1];
        kozijnGroup.add(tag(makeBox({x:x+s,y:y+s,width:w-2*s,height:h-2*s},fit?.glassThickness||24,glassMat,z),"glass"));
      }
      fittedHandle(kozijnGroup,study,frameDepth);
      continue;
    }
    if(isLiftBay(job)){
      const t=dts.track;
      const metal=new THREE.MeshStandardMaterial({color:0x637383,metalness:.28,roughness:.36});
      for(const moving of [false,true]){
        const [lo,hi]=moving?t.sliding:t.fixed;
        const hw=dts.hardware;
        const axis=hw?(moving?130:34):moving?t.axis:Math.min(33.5,t.axis/3);
        const z=axis-frameDepth/2;
        const thick=hw?68:Math.min(56,(t.axis-10)/2+20,2*axis-4,2*(dts.depth-axis)-2);
        const top=hw?f.outerHeight-hw.fh-50:job.rect.y+4;
        const bottom=f.outerHeight-(hw?50:moving?t.crest+29:dts.height+4);
        const w=hi-lo-(hw?0:6),h=bottom-top;
        if(w<=2||h<=2)continue;
        const stile=hw?92:Math.min(67,w/4,h/4);
        const x=hw?lo:lo+3;
        const role=moving?"hs-sliding":"hs-fixed";
        const box=(x,y,width,height,depth,material,centre,part)=>kozijnGroup.add(tag(makeBox({x,y,width,height},depth,material,centre),part));
        for(const u of [x,x+w-stile]){
          box(u,top,stile,h,thick,sashMat,z,role);
          if(hw&&moving)ttTimber(THREE,kozijnGroup.children.at(-1),dts,true,(u===x)===dts.slideLeft);
        }
        for(const v of [top,bottom-stile]){
          box(x+stile,v,w-2*stile,stile,thick,sashMat,z,role);
          if(hw&&moving&&v!==top)ttTimber(THREE,kozijnGroup.children.at(-1),dts,false,false);
        }
        box(x+stile,top+stile,w-2*stile,h-2*stile,Math.min(thick-2,job.cell?.glazing?.thicknessMm||24),glassMat,z,"glass");
        if(moving&&!hw){
          const u=x+(dts.slideLeft?stile/2:w-stile/2);
          const mid=top+h/2;
          const face=z+thick/2;
          const len=Math.min(190,h*.35);
          box(u-12,mid-len/2,24,len,6,metal,face+3,"hs-lock");
          box(u-6,mid-len*.38,12,14,39,metal,face+24,"hs-lever");
          box(u-7,mid-len*.38,14,len*.8,14,metal,face+42,"hs-lever");
        }
      }
      continue;
    }
    if (job.opening && !job.opening.segments.length) continue;
    if (polygonDay && job.fits.length) {
      // Clip each leaf and pane separately so a divided sash keeps its centre stile.
      for (const fit of job.fits) {
        const opening = clipToRect(polygonDay, fit.sashOuter || job.rect);
        if (opening.length < 3) continue;
        // Intersect the actual day rectangle with the offset head contour.
        const day = fit.sashOuter ? clipToRect(polygonDay.map(([x, y]) =>
          [x, y + Math.max(0, fit.day.y - fit.sashOuter.y)]), fit.day) : opening;
        if (fit.sashOuter) addSlab(opening, [day], -frameInner + 4, frameDepth - 8, sashMat, "sash");
        const thickness = job.cell?.glazing?.thicknessMm || 24;
        addSlab(day, [], -thickness / 2, thickness, job.type === "door" ? doorMat : glassMat, job.type === "door" ? "door" : "glass");
      }
      continue;
    }
    if (job.fits.length) {
      const outer = job.fits[0].sashOuter;
      const overlap = job.fits[0].contours?.sashOverlap ?? (outer && job.rect.x - outer.x);
      if (job.systemFit) addSystemSeals(job);
      else if(job.joint){
        const [u,z,v,end]=job.joint.seal;
        addRing(insetRectBy(outer,u-fw+overlap),ringSection(v-u,end-z),end-frameInner,sealMat,"sash-seal");
      }
      else if (job.sash && overlap > 1) {
        const contact = job.seatStop != null ? job.seatStop + (job.opensOut ? -SEAL_MM : SEAL_MM) :
          job.lipContact ?? (job.opensOut ? job.sashInner : job.sashInner - job.sash.d);
        const compressionFace = contact + (job.opensOut ? SEAL_MM : 0);
        const sealWidth = Math.min(overlap, 5, job.lipContact == null ? overlap : job.lip / 2);
        const reach = job.lipContact == null ? sealWidth : overlap;
        const seal = ringSection(sealWidth, SEAL_MM);
        if (job.opening) {
          const opening = contourPoints(job.opening);
          if (isConcave(opening)) addSlab(insetPolygon(opening, -reach), [insetPolygon(opening, sealWidth-reach)], compressionFace-SEAL_MM, SEAL_MM, sealMat, "sash-seal");
          else addSweep(insetPolygon(opening, -reach), insetPolygon(opening, sealWidth-reach), [seal], compressionFace, sealMat, "sash-seal");
        } else addRing(insetRectBy(job.rect, -reach), seal, compressionFace, sealMat, "sash-seal");
      }
      // A verticaal schuifraam: the upper sash slides outside the lower one,
      // so it stands one sash depth further out.
      const stacked = (job.type === "sash_window" || job.v?.openType === "verticaalschuif") && job.fits.length === 2 && job.sash;
      const outerPlane = job.sashInner;
      for (const fit of job.fits) {
        if (stacked) job.sashInner = outerPlane - (fit === job.fits[0] ? job.sash.d : 0);
        if (job.sash && fit.sashOuter) {
          if (fit.contours) addCurvedSash(job, fit);
          else {
            // renovation study joints keep their own per-side contours
            const corners = job.joint ? { miter: miterCorners, stilesThrough: true } : sashCorners(job);
            const before = kozijnGroup.children.length;
            addRing(fit.sashOuter, job.sash, job.sashInner, sashMat, "sash", corners.miter, corners.stilesThrough,
              { pocket: fit.rebate, profiles: job.sashParts, bySide:job.joint?job.studySides:job.systemFit?.bySide, finger: corners.finger,
                meetingSide:job.systemFit && job.fits.length===2 ? fit===job.fits[0] ? "right" : "left" : null,
                narrow: stacked ? { side: fit === job.fits[0] ? "bottom" : "top",
                  width: job.fits[0].sashOuter.y + job.fits[0].sashOuter.height - job.fits[1].sashOuter.y } : null });
            if (job.sillReturn) cutReturn(kozijnGroup.children.slice(before), fit.sashOuter, job.sillReturn.width, job.sillReturn.from, job.sillReturn.to);
          }
        }
        addGlazing(job, fit);
      }
      if (stacked) { job.sashInner = outerPlane; continue; }
      if (job.fits.length === 2 && job.sash) {
        const a = job.fits[0].sashOuter, b = job.fits[1].sashOuter;
        const seam = (a.x + a.width + b.x) / 2;
        const z = job.opensOut ? job.sashInner - job.sash.d - 7.5 : job.sashInner + 7.5;
        if (job.opening) {
          const closure = insetPolygon(contourPoints(job.opening), -overlap);
          addSlab(clipByLine(clipByLine(closure, -1, 0, 20-seam), 1, 0, seam+20), [], z-7.5, 15, sashMat, "sash");
        } else kozijnGroup.add(tag(makeBox({ x: seam-20, y: a.y, width: 40, height: a.height }, 15, sashMat, z), "sash"));
      }
      continue;
    }
    if (!["panel", "paneel", "ventilation", "rooster"].includes(job.type)) continue;
    const ventilation = job.type === "rooster" || job.type === "ventilation";
    const filling = job.v?.filling || job.cell?.panelFilling;
    // on a stepped sill it stands against the profile, as glass does
    const seat = !ventilation && profileUnder(job.cellIndex, "glazing");
    const thickness = filling?.thicknessMm || (seat ? 40 : frameDepth * 0.6);
    const z = seat ? frameInner - frameDepth + seat.jambStop + 4 + thickness / 2 : filling?.setbackMm || 0;
    const r = insetRectBy(job.rect, 4);
    const color = FILLING_COLORS[filling?.fillingType] || (ventilation ? FILLING_COLORS.ventilation : PANEL_COLOR);
    const mat = new THREE.MeshStandardMaterial({color, roughness: 0.8});
    const panel = polygonDay ? clipToRect(polygonDay, r) : job.opening && insetPolygon(contourPoints(job.opening), 4);
    if (panel) addSlab(panel, [], z-thickness/2, thickness, mat, "panel");
    else kozijnGroup.add(tag(makeBox(r, thickness, mat, z), "panel"));
    if (filling?.composition) addPanelDetail(THREE, kozijnGroup, panelDetailPaths(job.rect, filling.composition), z - thickness/2 - .3);
    if (ventilation) {
      const slats = Math.max(2, Math.min(8, Math.floor(r.height / 90)));
      const slatMat = new THREE.MeshStandardMaterial({ color: 0x6B7178, roughness: 0.5, metalness: 0.3 });
      for (let i = 1; i <= slats; i++) {
        const top = r.y + i*r.height/(slats+1)-4;
        if (panel) {
          const strip = clipByLine(clipByLine(insetPolygon(panel, 6), 0,-1,-top),0,1,top+8);
          addSlab(strip, [], z-thickness/2-6, 6, slatMat, "panel");
        } else kozijnGroup.add(tag(makeBox({ x: r.x+6, y: top, width: Math.max(1,r.width-12), height: 8 },
          6, slatMat, z - thickness/2 - 3), "panel"));
      }
    }
  }

  if (typeof f.material === "object" || f.material === "wood_aluminum") {
    for (const ornament of kozijn.ornaments || []) addOrnament(THREE, kozijnGroup, ornament, -frameInner - .5);
  }
  // Roeden (#17): each bar a strip on the glass, stretch by stretch along
  // its centre line; it stands out a little on both faces of the pane.
  for (const cellRect of geometry.cellRects || []) {
    const pattern = roedenOf(kozijn, cellRect);
    if (!pattern || !cellRect.roeden?.length) continue;
    const width = pattern.widthMm || 22;
    for (const bar of cellRect.roeden) {
      for (let i = 1; i < bar.points.length; i++) {
        const [x0, y0] = bar.points[i - 1], [x1, y1] = bar.points[i];
        const length = Math.hypot(x1 - x0, y1 - y0);
        if (!(length > 0.5)) continue;
        const strip = new THREE.Mesh(new THREE.BoxGeometry(length, width, ROEDE_DEPTH), frameMat);
        strip.position.set((x0 + x1) / 2, -(y0 + y1) / 2, 0);
        strip.rotation.z = -Math.atan2(y1 - y0, x1 - x0);
        strip.castShadow = true;
        kozijnGroup.add(tag(strip, "roede"));
      }
    }
  }

  // Ornamental parts (#17): each a block on the face of the frame that the
  // ornaments are on (−Z, in front of the wall), standing out from it by its
  // thickness, sawn to its outline and carved layer by layer. A part that lies
  // wholly beside the frame (a cap above, an apron below) reaches back to the
  // wall, so it does not float in front of it.
  for (const [partIndex, part] of (kozijn.trimParts || []).entries()) {
    const t = part.thicknessMm;
    if (!(t > 0)) continue;
    const copies = (geometry.carvedParts || []).filter(m => m.partIndex === partIndex);
    for (const [copy, r] of trimRects(part, f).entries()) {
      if (!(r.width > 0 && r.height > 0)) continue;
      const beside = r.x + r.width <= 0 || r.x >= f.outerWidth || r.y + r.height <= 0 || r.y >= f.outerHeight;
      const depth = beside && kozijn.interior && f.profile?.id==="ofs-binnen-56" ? t+10 : t;
      const layers = copies.find(m => m.copy === copy)?.layers;
      if (layers) for (const layer of layers) {
        // layers count from the back of the part; the lowest one reaches the wall
        const back = layer.fromMm <= 0 ? depth - t : 0;
        for (const [outer, ...holes] of layer.shapes) addSlab(outer, holes, -frameInner - layer.toMm, layer.toMm - layer.fromMm + back, frameMat, "trim-part");
      }
      else kozijnGroup.add(tag(makeBox(r, depth, frameMat, -frameInner - t + depth / 2), "trim-part"));
    }
  }
  // Snijwerk (#17): the lines of each motif just in front of the face it is
  // cut into: the face of the frame, or of the ornamental part it is on.
  const cutIn = carveTimber(THREE, kozijnGroup, geometry.carvedCuts, -frameInner, frameDepth);
  for (const carved of geometry.carvings || []) {
    const carving = kozijn.carvings?.[carved.index];
    const part = carving?.on === "trim" ? kozijn.trimParts?.[carving.index] : null;
    // on an ornamental part the cut itself is there: the line lies in the groove
    const inTimber = !part && cutIn.has(carved.index);
    if ((inTimber || part && geometry.carvedParts) && carved.technique === "cut_out") continue;
    const groove = inTimber || part && geometry.carvedParts?.some(m => m.partIndex === carving.index && !m.uncut) ? carved.depthMm : 0;
    const z = -frameInner - (part?.thicknessMm || 0) + groove - 0.6;
    const points = [];
    for (const line of carved.lines) {
      for (let i = 1; i < line.length; i++) {
        points.push(line[i - 1][0], -line[i - 1][1], z, line[i][0], -line[i][1], z);
      }
    }
    if (!points.length) continue;
    const lines = new THREE.BufferGeometry();
    lines.setAttribute("position", new THREE.Float32BufferAttribute(points, 3));
    const material = new THREE.LineBasicMaterial({ color: carved.technique === "cut_out" ? 0x2b2418 : 0x6b5a3a });
    kozijnGroup.add(tag(new THREE.LineSegments(lines, material), "carving"));
  }
  if(!doorDetail&&!berdu&&!provix) addHardware(THREE,kozijnGroup,cells.filter(job=>!isLiftBay(job)),frameInner,frameDepth);
  const stop = geometry.perimeterStop;
  if (stop?.thicknessMm > 0) {
    addSlab(contourPoints(stop.outer), [contourPoints(stop.inner)],
      -frameInner, stop.thicknessMm, frameMat, "perimeter-stop");
  }

  // Four wall returns leave a real opening, also when orbiting to the exterior.
  const wallMat = new THREE.MeshStandardMaterial({ color: 0xd0c8b8, roughness: 0.9 });
  const outer = geometry.outerRect || { x: 0, y: 0, width: f.outerWidth, height: f.outerHeight };
  const wallDepth = kozijn.interior ? (berdu?80:f.profile?.id==="ofs-binnen-56"?70:frameDepth) : 300;
  const wallStart = kozijn.interior ? -wallDepth/2 : -frameInner;
  const wall=f.aansluiting?.wall;
  const wallEdges=[];
  // The joint with the wall: kit, compriband, foam or tape in each plane.
  const sealMats={};
  const jointMat=type=>sealMats[type]??=new THREE.MeshStandardMaterial({color:SEAL_COLORS[type]??SEAL_COLORS.kit,roughness:.95});
  const jointHole=curve||polygonDay?wallHole(geometry.edgeLines):null;
  if(jointHole)for(const line of geometry.edgeLines){
    if(line.kind!=="joint")continue;
    const planes=sealPlanes(frameDepth);
    for(const [plane,type] of Object.entries(f.edges?.[line.side]?.seals||{})){
      if(!type||type==="geen"||!planes[plane])continue;
      const [from,to]=planes[plane];
      for(const seg of line.path)addSlab(jointBand(seg,line.offsetMm),[],from-frameInner,to-from,jointMat(type),"joint-seal");
    }
  }
  if(!curve&&!polygonDay){
    for(let i=0;i<4;i++){
      const section=aansluitDoorsnede(kozijn,i,{profiles:profileList});
      wallEdges.push(section);
      const shapes=section.shapes.filter(p=>["carrier","lat","folie","finish","seal"].includes(p.kind));
      for(const sh of shapes){
        const foil=sh.kind==="folie",seal=sh.kind==="seal";
        const mat=seal?jointMat(sh.seal):new THREE.MeshStandardMaterial({color:foil?0xba4330:sh.kind==="finish"?0x81b8a7:0xc8995a});
        const a=sh.points.map(([x,y])=>[[x,y],[-x,y],[y,x],[-y,x]][i]);
        const pieces=foil?a.slice(1).map((p,j)=>[a[j],p]):[a];
        for(const points of pieces){
          const xs=points.map(p=>p[0]),zs=points.map(p=>p[1]);
          const u=Math.min(...xs),v=Math.min(...zs),t=Math.max(.6,Math.max(...xs)-u),d=Math.max(.6,Math.max(...zs)-v);
          const rect=i<2?{x:i?outer.width-u-t:u,y:0,width:t,height:outer.height}:{x:0,y:i===2?u:outer.height-u-t,width:outer.width,height:t};
          // the seal of head and sill closes the corner with that of the jambs
          if(seal&&i>1){rect.x-=t;rect.width+=2*t;}
          kozijnGroup.add(tag(makeBox(rect,d,mat,v+d/2-frameInner),seal?"joint-seal":foil?"folie":sh.kind==="finish"?"finish":"carrier"));
        }
      }
    }
  }
  const layers=[];
  if(wall?.outerLeafMm>0 || wall?.innerLeafMm>0 || wall?.insulationMm>0){
    const start=-frameInner-(wall.neggeMm||0);
    const inner=start+(wall.outerLeafMm||0)+(wall.cavityMm||0);
    const insulation=Math.min(wall.insulationMm||0,wall.cavityMm||0);
    if(wall.outerLeafMm>0)layers.push([start,wall.outerLeafMm,wallMat,"outerLeaf"]);
    if(wall.innerLeafMm>0)layers.push([inner,wall.innerLeafMm,new THREE.MeshStandardMaterial({color:0xbac2ca}),"innerLeaf"]);
    if(insulation>0) layers.push([inner-insulation,insulation,new THREE.MeshStandardMaterial({color:0xe7c779}),"insulation"]);
  }else layers.push([wallStart,wallDepth,wallMat]);
  for(const [z0,d,mat,kind] of layers){
  if (curve || polygonDay) {
    const x0 = outer.x-300, x1 = outer.x+outer.width+300, y0 = outer.y-200, y1 = outer.y+outer.height+200;
    addSlab([[x0,y0],[x1,y0],[x1,y1],[x0,y1]], [jointHole ?? (polygonDay ? geometry.trapezoidOuter : contourPoints(curve.outer))], z0,d,mat,"wall");
  } else {
    const start=z0+frameInner;
    const edges=wallEdges.map(s=>s.bands?.[kind]||wallBands(start,d,s.gaps?.innerLeaf||0));
    for(const part of wallStrips(outer,edges,start,start+d)){
      kozijnGroup.add(tag(makeBox(part.rect,part.d,mat,part.z-frameInner+part.d/2),"wall"));
    }
  }
  }

  paintMeshes(THREE,kozijnGroup,kozijn,cells);
  if(highlightStock){
    const accents=new Map();
    kozijnGroup.traverse(mesh=>{
      const role=mesh.userData.role;
      if(!mesh.isMesh||!["sash","door","bead"].includes(role))return;
      if(!accents.has(role)){
        const color=role==="bead"?0xffde89:0xe98b38;
        accents.set(role,new THREE.MeshStandardMaterial({color,emissive:color,emissiveIntensity:0.36,roughness:.65}));
      }
      mesh.material=accents.get(role);
    });
  }
  return kozijnGroup;
}
