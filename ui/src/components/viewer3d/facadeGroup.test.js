import { test } from "node:test";
import assert from "node:assert/strict";
import * as THREE from "three";
import { buildFacadeGroup, explodeFacade, facadeLayers, markCells } from "./facadeGroup.js";
import { assembledPoint } from "./explodeGroup.js";
import { sectionCapsAt } from "./systemSection.js";

const profile = { id: "wood-meranti-67x114", name: "Meranti 67x114mm" };
const panel = (col, row, panelType, more) => ({ col, row, panelType, glazing: { thicknessMm: 30 }, openingDirection: null, ...more });
const facade = (more) => ({
  id: "vg", mark: "VG01", overallWidth: 3000, overallHeight: 3000, material: "aluminum",
  mullionProfile: profile, transomProfile: profile, mullionWidth: 50, transomWidth: 50,
  mullions: [{ xPosition: 1000 }], transoms: [{ yPosition: 2200 }],
  panels: [panel(0, 0, "door", { openingDirection: "left" }), panel(1, 0, "glass"), panel(0, 1, "ventilation"), panel(1, 1, "spandrel_panel")],
  ...more,
});
const box = (o) => new THREE.Box3().setFromObject(o);
const of = (group, role, test = () => true) => group.children.filter((o) => o.userData.role === role && test(o.userData));
const near = (a, b) => assert.ok(Math.abs(a - b) < 0.01, `${a} is geen ${b}`);

test("the facade fills its own size, handles aside", () => {
  const group = buildFacadeGroup(THREE, facade(), []);
  const all = new THREE.Box3();
  for (const o of group.children) if (o.userData.role !== "facade-hardware") all.union(box(o));
  [[all.min.x, 0], [all.max.x, 3000], [all.min.y, -3000], [all.max.y, 0], [all.min.z, -57], [all.max.z, 57]].forEach(([a, b]) => near(a, b));
});

test("mullions run through and transoms fit between them, where they are drawn", () => {
  const group = buildFacadeGroup(THREE, facade(), []);
  const [m] = of(group, "facade-member", (d) => d.axis === "mullion" && d.index === 0);
  near(box(m).min.x, 975); near(box(m).max.x, 1025); near(box(m).min.y, -3000); near(box(m).max.y, 0);
  const ts = of(group, "facade-member", (d) => d.axis === "transom" && d.index === 0);
  assert.equal(ts.length, 2);
  // 2200 from the bottom of 3000
  near(box(ts[0]).max.y, -775); near(box(ts[0]).min.y, -825); near(box(ts[0]).min.x, 50); near(box(ts[0]).max.x, 975);
});

test("the glass is clamped on all four sides and touches neither cap nor member", () => {
  const vg = facade(), at = facadeLayers(vg, []), group = buildFacadeGroup(THREE, vg, []);
  const [glass] = of(group, "facade-glass"), b = box(glass);
  near(b.min.x, 1012); near(b.max.x, 2963); near(b.min.y, -2963); near(b.max.y, -812);
  near(b.max.z - b.min.z, 30);
  assert.ok(at.plate < at.glass && at.back < at.member && at.member < at.depth);
});

test("thin profiles and thick glass keep every layer in order", () => {
  for (const name of ["50x40", "50x60", "50x200"]) {
    const own = { id: "x", name };
    const at = facadeLayers(facade({ mullionProfile: own, transomProfile: own, panels: [panel(0, 0, "glass", { glazing: { thicknessMm: 60 } })] }), []);
    assert.ok(0 < at.cap && at.cap < at.plate && at.plate < at.glass && at.glass < at.back && at.back < at.member && at.member < at.depth, name);
  }
});

test("the handle is opposite the hinges", () => {
  for (const [side, x] of [["left", 800], ["right", 200]]) {
    const vg = facade();
    vg.panels[0].openingDirection = side;
    const handles = of(buildFacadeGroup(THREE, vg, []), "facade-hardware").map(box).filter((b) => b.max.x - b.min.x > 100);
    assert.equal(handles.length, 2);
    for (const b of handles) assert.ok(Math.abs((b.min.x + b.max.x) / 2 - x) < 120, side);
  }
});

test("a known system has its own layers, sections and glass bite", () => {
  const vg = facade({ system: { id: "reynaers-cw50", mullionDepth: 105, transomDepth: 62.5 } });
  for (const p of vg.panels) p.glazing.thicknessMm = 24;
  const at = facadeLayers(vg, []);
  // the same numbers as in ofs-core/src/vliesgevel/system.rs
  near(at.glass, 23.5); near(at.member, 53.9); near(at.depth, 158.9);
  const group = buildFacadeGroup(THREE, vg, []), front = -at.depth / 2;
  const pane = box(of(group, "facade-glass")[0]);
  near(pane.min.x, 1010); near(pane.max.x, 2965); near(pane.min.z, front + 23.5);
  const [cap] = of(group, "facade-cap", (d) => d.axis === "mullion" && d.index === 0);
  near(box(cap).min.x, 975); near(box(cap).max.x, 1025); near(box(cap).min.z, front);
  const transom = box(of(group, "facade-member", (d) => d.axis === "transom")[0]);
  near(transom.max.z - transom.min.z, 62.5);
  // plate, channel and pane do not run into each other
  const plate = box(of(group, "facade-plate")[0]);
  assert.ok(plate.max.z <= pane.min.z);
  const channel = box(of(group, "facade-base", (d) => d.axis === "mullion" && d.index === 0)[0]);
  near(channel.min.z, front + 53.9 - 14);
});

test("a wooden system has solid timber behind its aluminium base profile", () => {
  const vg = facade({ material: { wood: "meranti" }, system: { id: "raico-therm-hi-50", mullionDepth: 160, transomDepth: 120 } });
  const at = facadeLayers(vg, []), group = buildFacadeGroup(THREE, vg, []);
  const base = box(of(group, "facade-base")[0]), timber = box(of(group, "facade-member")[0]);
  near(base.max.z, timber.min.z); near(base.max.z - base.min.z, 21); near(timber.max.z, at.depth / 2);
});

test("exploding brings the layers forward in order, and exactly back", () => {
  const group = buildFacadeGroup(THREE, facade(), []);
  const front = (role) => box(of(group, role)[0]).min.z;
  explodeFacade(group, 0.5); explodeFacade(group, 1);
  const order = ["facade-cap", "facade-plate", "facade-gasket", "facade-glass", "facade-insulator", "facade-member"].map(front);
  assert.deepEqual(order, [...order].sort((a, b) => a - b));
  const [cap] = of(group, "facade-cap");
  near(assembledPoint(group, cap, new THREE.Vector3(1, 2, cap.position.z)).z, 0);
  explodeFacade(group, 0);
  for (const o of group.children) { assert.equal(o.position.z, 0); assert.equal(o.userData.exploded, undefined); }
});

test("a horizontal cut shows hollow aluminium and solid timber", () => {
  const area = (material) => {
    const group = buildFacadeGroup(THREE, facade({ material }), []);
    for (const o of [...group.children]) if (o.userData.role !== "facade-member") group.remove(o);
    let sum = 0;
    for (const cap of sectionCapsAt(THREE, group, 1500).children) {
      const p = cap.geometry.toNonIndexed().getAttribute("position"), [a, b, c] = [0, 1, 2].map(() => new THREE.Vector3());
      for (let i = 0; i < p.count; i += 3) sum += b.fromBufferAttribute(p, i + 1).sub(a.fromBufferAttribute(p, i)).cross(c.fromBufferAttribute(p, i + 2).sub(a)).length() / 2;
    }
    return sum;
  };
  const vg = facade(), { member, depth } = facadeLayers(vg, []);
  assert.ok(Math.abs(area({ wood: "meranti" }) - 3 * 50 * (depth - member)) < 5);
  assert.ok(area("aluminum") < 0.35 * area({ wood: "meranti" }));
});

test("chosen cells get a line around them, and lose it", () => {
  const vg = facade(), group = buildFacadeGroup(THREE, vg, []);
  const count = group.children.length;
  markCells(THREE, group, vg, [{ col: 1, row: 0 }]);
  const line = group.children.at(-1);
  near(box(line).min.x, 1025); near(box(line).max.y, -825);
  markCells(THREE, group, vg, []);
  assert.equal(group.children.length, count);
});
