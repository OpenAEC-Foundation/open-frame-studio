import test from "node:test";
import assert from "node:assert/strict";
import { aansluitDoorsnede, memberOutline, turn } from "./aansluitDoorsnede.js";

const profile = { id: "wood-67x114", name: "Stijl 67x114", crossSection: [[0, 0], [67, 0], [67, 63], [50, 63], [50, 114], [0, 114]] };
const edge = {
  carrier: { kind: "spouwlat", width: 100, height: 38, material: "vuren", offsetMm: 10 },
  overig: [{ kind: "aftimmerlat", width: 56, height: 12, material: "meranti", offsetMm: 20 }],
  water: { material: "dpc", widthMm: 150, fixing: "geniet" },
  seals: { buiten: "compriband", midden: "geen", binnen: "kit" },
  folieBuiten: "dampopen", folieBinnen: "dampremmend",
  stelruimteMm: 5,
};
const kozijn = (extra = {}) => ({
  frame: {
    frameWidth: 67, frameDepth: 114, profile: { id: "wood-67x114", name: "Stijl 67x114" }, edges: [edge, edge, edge, edge],
    aansluiting: { wall: { outerLeafMm: 100, neggeMm: 70, cavityMm: 140, insulationMm: 120, innerLeafMm: 150 }, supply: { drager: "fabriek", folie: "fabriek", afdichting: "derden" } },
    ...extra,
  },
});
const bounds = (points) => ({ x0: Math.min(...points.map((p) => p[0])), x1: Math.max(...points.map((p) => p[0])), y0: Math.min(...points.map((p) => p[1])), y1: Math.max(...points.map((p) => p[1])) });

test("a side is turned the way it is built", () => {
  assert.deepEqual(turn(0, [-10, 30]), [-10, 30]);
  assert.deepEqual(turn(1, [-10, 30]), [10, 30]);
  assert.deepEqual(turn(2, [-10, 30]), [30, -10], "the wall of a head is above it");
  assert.deepEqual(turn(3, [-10, 30]), [30, 10], "the wall of a sill is below it");
});

test("the member is the profile's outline, or a block of the frame's size", () => {
  assert.equal(memberOutline(kozijn(), 0, [profile]).points.length, 6);
  const plain = memberOutline(kozijn(), 0, []);
  assert.deepEqual(plain.points, [[0, 0], [67, 0], [67, 114], [0, 114]]);
  // the sill takes its own profile
  const own = { id: "sill", name: "Onderdorpel", crossSection: [[0, 0], [67, 0], [67, 139], [0, 139]] };
  const k = kozijn({ sillProfile: { id: "sill", name: "Onderdorpel" } });
  assert.equal(memberOutline(k, 3, [profile, own]).name, "Onderdorpel");
  assert.equal(memberOutline(k, 0, [profile, own]).name, "Stijl 67x114");
});

test("the section has a part for each thing the model says, numbered like its legend", () => {
  const section = aansluitDoorsnede(kozijn(), 0, { profiles: [profile] });
  const kinds = section.shapes.map((s) => s.kind);
  for (const kind of ["outerLeaf", "insulation", "innerLeaf", "frame", "carrier", "lat", "seal", "water", "folie"]) {
    assert.ok(kinds.includes(kind), kind);
  }
  assert.equal(kinds.filter((k) => k === "seal").length, 2, "buiten and binnen; the middle plane has none");
  assert.equal(kinds.filter((k) => k === "folie").length, 2);
  // every numbered shape is a line of the legend, in order
  assert.deepEqual(section.legend.map((l) => l.n), section.legend.map((_, i) => i + 1));
  assert.deepEqual(section.shapes.filter((s) => s.n).map((s) => s.n), section.legend.map((l) => l.n));
  const by = (kind) => section.legend.find((l) => l.kind === kind);
  assert.equal(by("carrier.spouwlat").detail, "38 × 100 vuren");
  assert.equal(by("carrier.spouwlat").delivery, "fabriek");
  assert.equal(by("seal.compriband").delivery, "derden", "what others deliver is drawn, and said so");
  assert.equal(by("frame").detail, "Stijl 67x114");
});

test("the carrier stands against the wall side of the member, over its width, from its offset", () => {
  const section = aansluitDoorsnede(kozijn(), 0, { profiles: [profile] });
  const carrier = bounds(section.shapes.find((s) => s.kind === "carrier").points);
  assert.deepEqual([carrier.x0, carrier.x1, carrier.y0, carrier.y1], [-38, 0, 10, 110]);
  // the wall stands beyond the carrier and the setting room
  const outer = bounds(section.shapes.find((s) => s.kind === "outerLeaf").points);
  assert.equal(outer.x1, -43);
  assert.deepEqual([outer.y0, outer.y1], [-70, 30]);
  const inner = bounds(section.shapes.find((s) => s.kind === "innerLeaf").points);
  assert.deepEqual([inner.y0, inner.y1], [170, 320], "outer leaf 100 and cavity 140 behind the negge of 70");
  const insulation = bounds(section.shapes.find((s) => s.kind === "insulation").points);
  assert.deepEqual([insulation.y0, insulation.y1], [50, 170]);
  // other timber stands beside the carrier
  const lat = bounds(section.shapes.find((s) => s.kind === "lat").points);
  assert.deepEqual([lat.x0, lat.x1], [-50, -38]);
});

test("a right jamb is the mirror, a head and a sill stand on edge", () => {
  const left = aansluitDoorsnede(kozijn(), 0, { profiles: [profile] });
  const right = aansluitDoorsnede(kozijn(), 1, { profiles: [profile] });
  const l = bounds(left.shapes.find((s) => s.kind === "carrier").points);
  const r = bounds(right.shapes.find((s) => s.kind === "carrier").points);
  assert.deepEqual([r.x0, r.x1, r.y0, r.y1], [0, 38, l.y0, l.y1]);
  const head = aansluitDoorsnede(kozijn(), 2, { profiles: [profile] });
  const h = bounds(head.shapes.find((s) => s.kind === "carrier").points);
  assert.deepEqual([h.x0, h.x1, h.y0, h.y1], [10, 110, -38, 0], "the wall is above the head");
  const sill = bounds(aansluitDoorsnede(kozijn(), 3, { profiles: [profile] }).shapes.find((s) => s.kind === "carrier").points);
  assert.deepEqual([sill.y0, sill.y1], [0, 38], "and below the sill");
  assert.deepEqual([left.orientation, head.orientation], ["plan", "vertical"]);
});

test("a side with nothing says what is missing and still draws the member", () => {
  const bare = aansluitDoorsnede({ frame: { frameWidth: 67, frameDepth: 114, edges: [] } }, 0, {});
  assert.deepEqual(bare.shapes.map((s) => s.kind), ["frame"]);
  assert.deepEqual(bare.notes, ["schematic","noWall"]);
  assert.ok(bare.box.width > 67 && bare.box.height > 114);
  // a carrier that is already in the wall is dashed and never ours
  const existing = aansluitDoorsnede(kozijn(), 0, { carrier: { kind: "bestaande_lat", width: 100, height: 27 } });
  const shape = existing.shapes.find((s) => s.kind === "existing");
  assert.ok(shape.dash);
  assert.equal(existing.legend.find((l) => l.kind === "carrier.bestaande_lat").delivery, "derden");
  // a wall without a negge is drawn from the outside face, and says so
  const noNegge = aansluitDoorsnede(kozijn({ aansluiting: { wall: { outerLeafMm: 100 } } }), 0, {});
  assert.deepEqual(noNegge.notes, ["schematic","negge"]);
  // the foils differ in their line
  const folies = aansluitDoorsnede(kozijn(), 0, { profiles: [profile] }).shapes.filter((s) => s.kind === "folie");
  assert.deepEqual(folies.map((s) => s.dash), ["5 2", null]);
});

test("the section as an SVG for print: 1:5 on paper, with a title and the legend under it", async () => {
  const { aansluitSvg } = await import("./aansluitDoorsnede.js");
  const section = aansluitDoorsnede(kozijn(), 0, { profiles: [profile] });
  const rows = section.legend.map((l) => `${l.n} ${l.kind} & ${l.detail}`);
  const svg = aansluitSvg(section, { title: "K01 links <jamb>", outside: "buiten", rows });
  assert.ok(svg.startsWith("<svg xmlns=") && svg.trimEnd().endsWith("</svg>"));
  assert.ok(svg.includes("K01 links &lt;jamb&gt;") && svg.includes("&amp;"), "text is escaped");
  assert.equal(svg.match(/<circle/g).length, section.legend.length);
  // every part once, and over it a layer for each family of lines of its hatch
  const layers = (svg.match(/fill="url\(#arcering-/g) || []).length;
  assert.ok(layers > 0, "the materials are hatched");
  assert.equal(svg.match(/<path/g).length - layers, section.shapes.length + section.dimensions.length);
  const mmWide = Number(svg.match(/width="([\d.]+)mm"/)[1]);
  assert.ok(Math.abs(mmWide - section.box.width / 5) < 0.02 || mmWide >= 24, `${mmWide}`);
  assert.ok(svg.includes('stroke-dasharray="5 2"'), "the dampopen foil is dashed");
  assert.ok(!svg.includes("NaN") && !svg.includes("undefined"));
});

test("the carrier sits in the rebate of the wall side, and stays at the face where it lies over a lip", async () => {
  const { wallSeat } = await import("./aansluitDoorsnede.js");
  // a renovation rebate: 13 deep from 30 mm behind the outside face, a lip of 30 in front
  const renovation = { id: "renovatie", name: "Renovatie", crossSection: [[0, 0], [67, 0], [67, 114], [13, 114], [13, 30], [0, 30]] };
  assert.equal(wallSeat(renovation.crossSection, 35, 114), 13, "wholly in the rebate");
  assert.equal(wallSeat(renovation.crossSection, 10, 110), 0, "over the lip");
  assert.equal(wallSeat(renovation.crossSection, 200, 300), 0, "beyond the member");
  assert.equal(wallSeat(profile.crossSection, 0, 114), 0, "a flat wall side");
  const k = kozijn({ profile: { id: "renovatie", name: "Renovatie" } });
  const strip = { kind: "strook", width: 79, height: 18, material: "multiplex", offsetMm: 35 };
  const inRebate = aansluitDoorsnede(k, 0, { profiles: [renovation], carrier: strip, overig: [] });
  const carrier = bounds(inRebate.shapes.find((s) => s.kind === "carrier").points);
  assert.deepEqual([carrier.x0, carrier.x1], [-5, 13], "18 thick, standing in the 13 deep rebate");
  // the wall, the seal and the water layer move with it
  const outer = bounds(inRebate.shapes.find((s) => s.kind === "outerLeaf").points);
  assert.equal(outer.x1, 13 - 18 - 5);
  const seal = bounds(inRebate.shapes.find((s) => s.kind === "seal").points);
  assert.equal(seal.x1, -5);
  const water = bounds(inRebate.shapes.find((s) => s.kind === "water").points);
  assert.equal(water.x0, 13 - 18 - 1.5);
  const overLip = aansluitDoorsnede(k, 0, { profiles: [renovation], carrier: { ...strip, offsetMm: 10, width: 100 }, overig: [] });
  assert.deepEqual([bounds(overLip.shapes.find((s) => s.kind === "carrier").points).x0, bounds(overLip.shapes.find((s) => s.kind === "carrier").points).x1], [-18, 0]);
});

test("the wall side chosen on a side is drawn: a mortar groove and a renovation rebate", async () => {
  const { withWallSide } = await import("./aansluitDoorsnede.js");
  const flat = profile.crossSection; // 67 x 114 with a flat wall side
  assert.equal(withWallSide(flat, "vlak"), flat);
  assert.equal(withWallSide(flat, "haaks"), flat);
  const kalk = withWallSide(flat, "kalksponning");
  assert.deepEqual(kalk.slice(-5), [[0, 114], [0, 94], [10, 94], [10, 20], [0, 20]]);
  const reno = withWallSide(flat, "renovatie");
  assert.deepEqual(reno.slice(-4), [[0, 114], [13, 114], [13, 30], [0, 30]]);
  // a section that has its own wall side keeps it, and a member too shallow for the figure is left
  const own = [[0, 0], [67, 0], [67, 114], [13, 114], [13, 30], [0, 30]];
  assert.equal(withWallSide(own, "kalksponning"), own);
  const shallow = [[0, 0], [67, 0], [67, 30], [0, 30]];
  assert.equal(withWallSide(shallow, "kalksponning"), shallow);
  // in the section of a side: the member has the groove, and a carrier over the lips stays at the face
  const k = kozijn();
  k.frame.edges = k.frame.edges.map((e) => ({ ...e, randsponningType: "kalksponning" }));
  const section = aansluitDoorsnede(k, 0, { profiles: [profile] });
  const member = section.shapes.find((s) => s.kind === "frame").points;
  assert.ok(member.some(([x, y]) => x === 10 && y === 94) && member.some(([x, y]) => x === 10 && y === 20));
  assert.deepEqual(bounds(section.shapes.find((s) => s.kind === "carrier").points).x0, -38);
  // a carrier lying wholly in the groove sits in it
  const inGroove = aansluitDoorsnede(k, 0, { profiles: [profile], carrier: { kind: "strook", width: 50, height: 10, material: "vuren", offsetMm: 30 }, overig: [] });
  assert.deepEqual([bounds(inGroove.shapes.find((s) => s.kind === "carrier").points).x0, bounds(inGroove.shapes.find((s) => s.kind === "carrier").points).x1], [0, 10]);
});
