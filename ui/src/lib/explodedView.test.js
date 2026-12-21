import { test } from "node:test";
import assert from "node:assert/strict";
import { explodeOffset, explodeClass, explodeUnit, nearestCell, movesWithCell, IN_PLANE, LEVELS } from "./explodedView.js";

// 1000 × 1500 frame, 114 deep; y up from −1500 to 0 as in the viewer.
const frame = { cx: 500, cy: -750, width: 1000, height: 1500, depth: 114 };
const roles = ["frame-member", "divider", "timber-joint", "system-stop", "glass", "panel", "bead", "seal",
  "roede", "sash", "door", "hardware", "hs-sliding", "hs-fixed", "sash-seal", "trim-part", "carving",
  "ornament", "dts-sill", "masonry", "wall", "carrier", "finish", "folie", "section", "onbekend", undefined];
const cell = { x: 300, y: -400 };
const at = (role, centre, factor, more = {}) => explodeOffset({ role, centre, frame, factor, ...more });

test("factor 0 verplaatst geen enkele rol", () => {
  for (const role of roles) for (const leaf of [-1, 0, 1]) {
    assert.deepEqual(at(role, { x: 33, y: -100, z: 20 }, 0, { anchor: cell, leaf, side: 1, zRef: 0 }),
      { x: 0, y: 0, z: 0 }, String(role));
  }
});

test("kozijnhout schuift in het vlak van het midden af, evenredig met de afstand", () => {
  const left = at("frame-member", { x: 33, y: -750, z: 0 }, 1);
  const right = at("frame-member", { x: 967, y: -750, z: 0 }, 1);
  const top = at("frame-member", { x: 500, y: -33, z: 0 }, 1);
  const bottom = at("frame-member", { x: 500, y: -1467, z: 0 }, 1);
  assert.ok(left.x < 0 && right.x > 0);
  assert.equal(left.x, -right.x);
  assert.ok(top.y > 0 && bottom.y < 0);
  assert.deepEqual([left.y, left.z, top.x, top.z], [0, 0, 0, 0]);
  assert.equal(right.x, IN_PLANE * (967 - 500));
  const mullion = at("divider", { x: 700, y: -750, z: 0 }, 1);
  assert.ok(mullion.x > 0 && mullion.x < right.x);
  assert.equal(mullion.z, 0);
});

test("glas, rubbers en glaslat gaan elk een andere afstand uit het vlak", () => {
  const unit = explodeUnit(frame);
  for (const side of [-1, 1]) {
    const more = { anchor: cell, side, zRef: 0 };
    const glass = at("glass", { x: 300, y: -400, z: 0 }, 1, more);
    const behind = at("seal", { x: 300, y: -400, z: -side * 14 }, 1, more);
    const front = at("seal", { x: 300, y: -400, z: side * 14 }, 1, more);
    const bead = at("bead", { x: 100, y: -400, z: side * 25 }, 1, more);
    const order = [behind.z, glass.z, front.z, bead.z].map(z => z * side);
    assert.deepEqual(order, [LEVELS.sealBehind, LEVELS.glass, LEVELS.sealFront, LEVELS.bead].map(n => n * unit));
    assert.ok(order.every((z, i) => !i || z > order[i - 1]));
    // Alles in het vak schuift in het vlak als één geheel met het vak mee.
    for (const part of [glass, behind, front, bead]) {
      assert.equal(part.x, IN_PLANE * (cell.x - frame.cx));
      assert.equal(part.y, IN_PLANE * (cell.y - frame.cy));
    }
  }
  // Het glas komt vrij van de kozijndiepte.
  assert.ok(LEVELS.glass * unit > frame.depth / 2 + 12);
});

test("raamhout en beslag komen als geheel naar de openingszijde en nemen de beglazing mee", () => {
  const unit = explodeUnit(frame);
  for (const leaf of [-1, 1]) {
    const more = { anchor: cell, leaf, side: -1, zRef: 10 };
    const stile = at("sash", { x: 80, y: -400, z: 10 }, 1, more);
    const rail = at("sash", { x: 300, y: -90, z: 10 }, 1, more);
    const hinge = at("hardware", { x: 70, y: -200, z: 40 }, 1, more);
    assert.deepEqual(stile, rail);
    assert.deepEqual(stile, hinge);
    assert.equal(stile.z, leaf * LEVELS.leaf * unit);
    const seal = at("sash-seal", { x: 300, y: -400, z: 30 }, 1, more);
    assert.ok(Math.abs(seal.z) > 0 && Math.abs(seal.z) < Math.abs(stile.z) && Math.sign(seal.z) === leaf);
    const glass = at("glass", { x: 300, y: -400, z: 10 }, 1, more);
    const bead = at("bead", { x: 300, y: -400, z: -5 }, 1, more);
    assert.equal(glass.z, (leaf * LEVELS.leaf - LEVELS.glass) * unit);
    assert.equal(bead.z, (leaf * LEVELS.leaf - LEVELS.bead) * unit);
    // Een glaslat aan de andere kant dan het raam blijft aan de raamkant van het kozijn.
    assert.equal(Math.sign(bead.z), leaf);
  }
  assert.equal(at("sash-seal", { x: 300, y: -400, z: 30 }, 1, { anchor: cell }).z, 0);
});

test("sierdelen en roeden gaan naar buiten", () => {
  const trim = at("trim-part", { x: 500, y: 60, z: -80 }, 1, { anchor: cell });
  assert.ok(trim.z < 0 && trim.y > 0);
  assert.equal(trim.x, 0);
  assert.ok(at("ornament", { x: 500, y: -750, z: -58 }, 1).z < 0);
  assert.ok(at("carving", { x: 500, y: -750, z: -58 }, 1).z < 0);
  const glass = at("glass", { x: 300, y: -400, z: 0 }, 1, { anchor: cell, side: 1, zRef: 0 });
  const outer = at("roede", { x: 300, y: -400, z: -13 }, 1, { anchor: cell, side: 1, zRef: 0 });
  const inner = at("roede", { x: 300, y: -400, z: 13 }, 1, { anchor: cell, side: 1, zRef: 0 });
  assert.ok(outer.z < glass.z && inner.z > glass.z);
});

test("muur, wandopbouw, snedevlakken en onbekende rollen blijven staan", () => {
  for (const role of ["masonry", "wall", "carrier", "finish", "folie", "section", "hs-order-wheels", "onbekend", undefined, null]) {
    assert.equal(explodeClass(role), null, String(role));
    assert.deepEqual(at(role, { x: 10, y: -10, z: 90 }, 1, { anchor: cell, leaf: 1 }), { x: 0, y: 0, z: 0 });
  }
});

test("de onderdorpel met toebehoren zakt als één geheel", () => {
  const anchor = { x: 500, y: -1500 };
  const a = at("dts-sill", { x: 500, y: -1520, z: 0 }, 1, { anchor });
  const b = at("dts-bolt", { x: 120, y: -1490, z: 30 }, 1, { anchor });
  assert.deepEqual(a, b);
  assert.deepEqual(a, { x: 0, y: -IN_PLANE * 750, z: 0 });
});

test("de verplaatsing is lineair in de factor en begrensd op 0–100 %", () => {
  const cases = [["frame-member", {}], ["glass", { anchor: cell, zRef: 0 }], ["bead", { anchor: cell, leaf: 1 }],
    ["sash", { anchor: cell, leaf: -1 }], ["trim-part", {}], ["seal", { anchor: cell, zRef: 40 }]];
  for (const [role, more] of cases) {
    const centre = { x: 120, y: -300, z: 12 };
    const full = at(role, centre, 1, more);
    for (const f of [0.1, 0.25, 0.5, 0.8]) {
      const part = at(role, centre, f, more);
      for (const axis of ["x", "y", "z"]) assert.ok(Math.abs(part[axis] - f * full[axis]) < 1e-9, role + " " + axis);
    }
    assert.deepEqual(at(role, centre, 3, more), full);
    assert.deepEqual(at(role, centre, -1, more), { x: 0, y: 0, z: 0 });
    assert.deepEqual(at(role, centre, NaN, more), { x: 0, y: 0, z: 0 });
  }
});

test("de grootste afstand blijft een deel van de kozijnmaat", () => {
  assert.equal(explodeUnit(frame), 160);
  assert.equal(explodeUnit({ width: 3000, height: 2400, depth: 114 }), 384);
  // Een diep kozijn krijgt genoeg om het glas vrij te maken, een klein kozijn niet meer dan het aankan.
  assert.equal(explodeUnit({ width: 600, height: 600, depth: 114 }), 1.4 * 114);
  assert.equal(explodeUnit({ width: 300, height: 400, depth: 300 }), 240);
  const far = at("bead", { x: 300, y: -400, z: 30 }, 1, { anchor: cell, leaf: 1, side: 1 });
  assert.ok(far.z <= 0.5 * frame.width);
});

test("een onderdeel hoort bij het dichtstbijzijnde vak", () => {
  const cells = [{ index: 0, x0: 67, x1: 467, y0: -1433, y1: -67 }, { index: 1, x0: 534, x1: 933, y0: -1433, y1: -67 }];
  assert.equal(nearestCell(cells, { x: 200, y: -500 }).index, 0);
  assert.equal(nearestCell(cells, { x: 520, y: -500 }).index, 1);
  assert.equal(nearestCell(cells, { x: 40, y: -20 }).index, 0);
  assert.equal(nearestCell([], { x: 0, y: 0 }), null);
  assert.ok(movesWithCell("glass") && movesWithCell("leaf") && !movesWithCell("frame") && !movesWithCell("trim"));
});
