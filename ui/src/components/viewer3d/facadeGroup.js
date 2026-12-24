import { drawing, sameCell } from "../../lib/facade.js";
import { systemOf } from "../../lib/facadeSystems.js";
import { MATERIAL_COLORS, getMaterialKey } from "./frameGroup.js";

// The vliesgevel in 3D: X from the left as seen from outside, Y up from the top
// (0 to -height), Z from the middle of the depth inwards. In a known system the
// cap, pressure plate and screw channel have its outline; otherwise a general one.

const DEPTH = 114; // as DEPTH in ofs-core/src/export/ifcx_facade.rs
const PANEL = 24;
const BITE = 13; // how far the glass reaches behind the pressure plate
const GASKET = 9; // how far a gasket reaches under the plate
const WALL = 2.5; // of an aluminium member

const GLAZED = ["glass", "openable_window"];

function depthOf(ref, profiles) {
  const known = profiles?.find((p) => p.id === ref?.id)?.depth;
  const named = /(\d+(?:[.,]\d+)?)\s*[x×]\s*(\d+(?:[.,]\d+)?)/i.exec(ref?.name ?? "")?.[2];
  const depth = Number(known ?? named?.replace(",", "."));
  return depth > 0 ? depth : DEPTH;
}

const thicknessOf = (panel) => (GLAZED.includes(panel.panelType) && panel.glazing?.thicknessMm) || PANEL;

/** Where everything is behind the outside face, in mm. */
export function facadeLayers(vg, profiles) {
  const system = systemOf(vg);
  if (system) {
    // as Vliesgevel::layers in ofs-core/src/vliesgevel/system.rs
    const { mullionDepth, transomDepth } = vg.system;
    const back = system.glassFront + Math.max(...vg.panels.map(thicknessOf), 0), member = back + system.innerGasket;
    return {
      system, depth: member + Math.max(mullionDepth, transomDepth), depths: { mullion: () => member + mullionDepth, transom: () => member + transomDepth },
      plate: system.gasketFront, glass: system.glassFront, thick: thicknessOf, back, member, inner: member - system.flange, bite: system.glassBite,
    };
  }
  const profile = (line, own) => depthOf(line?.profile ?? own, profiles);
  const [mullion, transom] = [depthOf(vg.mullionProfile, profiles), depthOf(vg.transomProfile, profiles)];
  const depths = {
    mullion: (i) => profile(vg.mullions[i], vg.mullionProfile),
    transom: (i) => profile(vg.transoms[i], vg.transomProfile),
  };
  const all = [mullion, transom, ...vg.mullions.map((_, i) => depths.mullion(i)), ...vg.transoms.map((_, i) => depths.transom(i))];
  const least = Math.min(...all);
  // as Vliesgevel::layers in ofs-core/src/vliesgevel/system.rs
  const glass = Math.min(24, least / 5), most = least * 0.6;
  const thick = (panel) => Math.min(thicknessOf(panel), most);
  const back = glass + Math.max(...vg.panels.map(thick), 0);
  const member = back + glass / 5;
  return { depth: Math.max(...all), depths, cap: glass * 0.58, plate: glass * 0.8, glass, thick, back, member, inner: member, bite: BITE };
}

/** Lines around the chosen cells. */
export function markCells(THREE, group, vg, cells) {
  const old = group.children.find((o) => o.userData.role === "facade-chosen");
  if (old) {
    old.removeFromParent();
    old.geometry.dispose();
    old.material.dispose();
  }
  const z = -group.userData.depth / 2 - 2, points = [];
  for (const { panel, x, y, width, height } of drawing(vg).cells) {
    if (!cells.some((c) => sameCell(c, panel))) continue;
    const corners = [[x, -y], [x + width, -y], [x + width, -y - height], [x, -y - height]];
    corners.forEach((p, i) => points.push(new THREE.Vector3(...p, z), new THREE.Vector3(...corners[(i + 1) % 4], z)));
  }
  if (!points.length) return;
  const lines = new THREE.LineSegments(new THREE.BufferGeometry().setFromPoints(points), new THREE.LineBasicMaterial({ color: 0xd97706, depthTest: false }));
  lines.renderOrder = 10;
  Object.assign(lines.userData, { role: "facade-chosen", apart: 5 }); // with the cover caps
  group.add(lines);
}

export function buildFacadeGroup(THREE, vg, profiles) {
  const group = new THREE.Group();
  const at = facadeLayers(vg, profiles), D = at.depth;
  const { cells, mullions, transoms, columns, rows } = drawing(vg);
  const key = getMaterialKey(vg.material), wood = key.startsWith("wood");
  const paint = (color, metalness = 0, roughness = 0.6) => new THREE.MeshStandardMaterial({ color, metalness, roughness });
  const mat = {
    member: wood ? paint(MATERIAL_COLORS[key] ?? 0xc4956a, 0, 0.7) : paint(0xb8bcc0, 0.25, 0.45),
    alloy: paint(0xb8bcc0, 0.25, 0.45),
    plate: paint(0x8d949a, 0.4, 0.5),
    rubber: paint(0x2b2d2f, 0, 0.9),
    insulator: paint(0x4a5056, 0, 0.85),
    glass: new THREE.MeshPhysicalMaterial({ color: 0x88ccdd, transparent: true, opacity: 0.3, roughness: 0.05, transmission: 0.9, ior: 1.5, thickness: 0.5, side: THREE.DoubleSide }),
    opaque_panel: paint(0x9aa0a6),
    spandrel_panel: paint(0x53606b, 0.1, 0.3),
    door: paint(0xa08060),
    ventilation: paint(0x9aa0a8, 0.2, 0.5),
  };

  // How far each part comes forward in the exploded view.
  const APART = { "facade-cap": 5, "facade-plate": 4, "facade-gasket": 3, "facade-glass": 2, "facade-panel": 2, "facade-leaf": 2, "facade-insulator": 1 };
  const bases = {
    mullion: [[1, 0, 0], [0, 0, 1], [0, -1, 0]], // section in X and Z, from the top down
    transom: [[0, 1, 0], [0, 0, 1], [1, 0, 0]], // section in Y and Z, from left to right
    face: [[1, 0, 0], [0, 1, 0], [0, 0, 1]], // drawn on the facade, inwards
  };
  const loop = (points, Type) => new Type(points.map((p) => new THREE.Vector2(...p)));
  const rect = (u0, u1, v0, v1) => [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
  /** One or more outlines [points, ...holes] stretched over a length. */
  function part(role, material, along, outlines, start, length, extra) {
    if (!(length > 0)) return;
    const shapes = outlines.map(([points, ...holes]) => {
      const shape = loop(points, THREE.Shape);
      shape.holes = holes.map((h) => loop(h, THREE.Path));
      return shape;
    });
    const geometry = new THREE.ExtrudeGeometry(shapes, { depth: length, bevelEnabled: false, curveSegments: 1 });
    const [a, b, c] = bases[along].map((v) => new THREE.Vector3(...v));
    geometry.applyMatrix4(new THREE.Matrix4().makeBasis(a, b, c).setPosition(c.clone().multiplyScalar(start)));
    const mesh = new THREE.Mesh(geometry, material);
    Object.assign(mesh.userData, { role, apart: APART[role] ?? 0 }, extra);
    group.add(mesh);
  }
  const z = (outside) => outside - D / 2;

  /** The parts of one member; u runs across it, `edge` is which side has no glass. */
  function member(along, kind, u0, u1, start, length, index, edge) {
    const own = at.depths[kind](index), w = u1 - u0, middle = (u0 + u1) / 2, extra = { axis: kind, index };
    const outline = [rect(u0, u1, z(at.member), z(own))];
    const wall = Math.min(at.system?.wall ?? WALL, w / 6, (own - at.member) / 6);
    if (!wood) outline.push(rect(u0 + wall, u1 - wall, z(at.member) + wall, z(own) - wall));
    part("facade-member", mat.member, along, [outline], start, length, extra);
    if (at.system) return clamp(along, middle, u0, u1, start, length, extra, edge);
    // a cover cap clipped over the pressure plate
    const lip = Math.min(2, w / 10);
    part("facade-cap", mat.alloy, along, [[[
      [u0, z(0)], [u1, z(0)], [u1, z(at.plate)], [u1 - lip, z(at.plate)], [u1 - lip, z(0) + lip],
      [u0 + lip, z(0) + lip], [u0 + lip, z(at.plate)], [u0, z(at.plate)],
    ]]], start, length, extra);
    part("facade-plate", mat.plate, along, [[rect(u0 + 1.5 * lip, u1 - 1.5 * lip, z(at.cap), z(at.plate))]], start, length, extra);
    const bite = Math.min(BITE, w / 3), half = Math.max(w / 2 - bite - 2, 1);
    const [from, to] = [edge === "low" ? u0 : middle - half, edge === "high" ? u1 : middle + half];
    // between the panes, on into the joint with the mullion
    const reach = kind === "transom" ? bite : 0;
    part("facade-insulator", mat.insulator, along, [[rect(from, to, z(at.plate), z(at.member))]], start - reach, length + 2 * reach, extra);
  }

  /** What holds the glass in a known system; its outlines are drawn from the middle of the member. */
  function clamp(along, middle, u0, u1, start, length, extra, edge) {
    const s = at.system, put = (points, from) => [points.map(([u, v]) => [middle + u, z(from + v)])];
    part("facade-cap", mat.alloy, along, [put(s.cap, 0)], start, length, extra);
    part("facade-plate", mat.plate, along, [put(s.plate, 0)], start, length, extra);
    part("facade-base", mat.alloy, along, s.base.map((b) => put(b, at.member)), start, length, extra);
    // between the plate and the screw channel, and where a side has no glass
    const fill = [], tip = at.member - s.channel;
    if (tip > s.web) fill.push([rect(middle - 4.9, middle + 4.9, z(s.web), z(tip))]);
    const filler = edge === "low" ? [u0, u0 + s.glassBite] : edge === "high" ? [u1 - s.glassBite, u1] : null;
    if (filler) fill.push([rect(...filler, z(at.glass), z(at.back))]);
    if (fill.length) part("facade-insulator", mat.insulator, along, fill, start, length, extra);
  }

  const last = { mullion: columns.length - 1, transom: rows.length - 1 };
  for (const m of mullions) member("mullion", "mullion", m.x, m.x + m.width, -0, m.height, m.index, m.index < 0 ? "low" : m.index === last.mullion ? "high" : "");
  // Y goes up in 3D: the bottom transom has its glass above
  for (const t of transoms) member("transom", "transom", -t.y - t.height, -t.y, t.x, t.width, t.index, t.index < 0 ? "low" : t.index === last.transom ? "high" : "");

  const grown = ({ x, y, width, height }, by, bv = by) => rect(x - by, x + width + by, -y - height - bv, -y + bv);
  const [bx, by] = [vg.mullionWidth, vg.transomWidth].map((w) => Math.min(at.bite, w / 3));

  for (const c of cells) {
    if (!(c.width > 0 && c.height > 0)) continue;
    const { panel } = c, type = panel.panelType, thick = at.thick(panel), extra = { cell: { col: panel.col, row: panel.row } };
    const pane = grown(c, bx, by);
    const ring = [grown(c, Math.min(GASKET, bx), Math.min(GASKET, by)), grown(c, 0)];
    const slab = (role, material, outline, from, to) => part(role, material, "face", [outline], z(from), to - from, extra);
    slab("facade-gasket", mat.rubber, ring, at.plate, at.glass);
    slab("facade-gasket", mat.rubber, ring, at.glass + thick, at.inner);
    if (type === "glass") slab("facade-glass", mat.glass, [pane], at.glass, at.glass + thick);
    else if (type === "ventilation") louvres(c, pane, thick, slab, extra);
    else if (type === "door" || type === "openable_window") leaf(c, pane, thick, slab, extra);
    else slab("facade-panel", mat[type] ?? mat.opaque_panel, [pane], at.glass, at.glass + thick);
  }

  function louvres(c, pane, thick, slab, extra) {
    const edge = Math.min(30, c.width / 4, c.height / 4), inner = grown(c, -edge);
    slab("facade-panel", mat.ventilation, [pane, inner], at.glass, at.glass + thick);
    const [bottom, height] = [-c.y - c.height + edge, c.height - 2 * edge];
    const count = Math.min(60, Math.max(1, Math.round(height / 45))), pitch = height / count;
    const rise = pitch * 0.9, blade = Math.min(3, pitch / 6);
    // sloping down to the outside, so that rain runs off
    const blades = Array.from({ length: count }, (_, i) => {
      const y = bottom + i * pitch;
      return [[[y, z(at.glass)], [y + blade, z(at.glass)], [y + rise, z(at.glass + thick)], [y + rise - blade, z(at.glass + thick)]]];
    });
    part("facade-panel", mat.ventilation, "transom", blades, c.x + edge, c.width - 2 * edge, extra);
  }

  /** A door or window: a frame clamped in as if it were glass, with the leaf in it. */
  function leaf(c, pane, thick, slab, extra) {
    const door = c.panel.panelType === "door";
    const unit = Math.min(1, c.width / 400, c.height / 400);
    const [frame, stile] = [25 * unit, (door ? 80 : 55) * unit];
    const back = Math.min(D, at.glass + Math.max(60, thick + 20));
    slab("facade-leaf", mat.alloy, [pane, grown(c, -frame)], at.glass, at.glass + thick);
    const gap = 4 * unit, outer = grown(c, -frame - gap), inner = grown(c, -frame - gap - stile);
    slab("facade-leaf", mat.alloy, [outer, inner], at.glass, back);
    const middle = (at.glass + back - thick) / 2;
    slab(door ? "facade-panel" : "facade-glass", door ? mat.door : mat.glass, [inner], middle, middle + thick);
    if (!c.panel.openingDirection) return;
    const right = c.panel.openingDirection === "right"; // where the hinges are
    const [x0, x1] = [c.x + frame + gap, c.x + c.width - frame - gap];
    const [bottom, top] = [-c.y - c.height + frame + gap, -c.y - frame - gap];
    const x = right ? x0 + stile / 2 : x1 - stile / 2;
    const y = door ? Math.min(bottom + 1050, (bottom + top) / 2) : (bottom + top) / 2;
    const box = (u0, u1, v0, v1, from, to) => slab("facade-hardware", mat.plate, [rect(Math.min(u0, u1), Math.max(u0, u1), v0, v1)], from, to);
    const inward = right ? 1 : -1, size = 120 * unit;
    const handle = (from, to) => box(x - inward * 9 * unit, x + inward * size, y - 9 * unit, y + 9 * unit, from, to);
    handle(back + 30, back + 42);
    box(x - 9 * unit, x + 9 * unit, y - 9 * unit, y + 9 * unit, back, back + 30);
    if (door) {
      handle(at.glass - 42, at.glass - 30);
      box(x - 9 * unit, x + 9 * unit, y - 9 * unit, y + 9 * unit, at.glass - 30, at.glass);
    }
    const side = right ? x1 : x0;
    for (const h of [bottom + 200 * unit, top - 200 * unit]) box(side - 8 * unit, side + 8 * unit, h - 45 * unit, h + 45 * unit, back, back + 14);
  }

  group.userData = { ...group.userData, depth: D, facade: true };
  return group;
}

/** Every layer straight forward, in its own order; the members stay. */
export function explodeFacade(group, factor) {
  for (const part of group.children) {
    const { apart, exploded } = part.userData;
    if (!apart) continue;
    const base = exploded?.base ?? part.position.clone();
    part.position.copy(base);
    if (factor > 0) {
      part.userData.exploded = { base };
      part.position.z -= apart * factor * 160;
    } else delete part.userData.exploded;
  }
}
