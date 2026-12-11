import test from "node:test";
import assert from "node:assert/strict";
import { TRIM_KINDS, defaultTrimPart, frameTimber, trimExtents, trimPartProblem, trimRects } from "./trimParts.js";

const frame = { outerWidth: 1000, outerHeight: 1400, frameWidth: 67, material: { wood: "meranti" } };

test("defaultTrimPart: every kind gives a part that can be made, in the frame's timber", () => {
  for (const kind of TRIM_KINDS) {
    const part = defaultTrimPart(kind, frame);
    assert.equal(part.kind, kind);
    assert.equal(part.material, "meranti");
    assert.equal(trimPartProblem(part), null, kind);
  }
  assert.throws(() => defaultTrimPart("gargoyle", frame));
});

test("defaultTrimPart: the parts stand outside the daylight opening where they belong", () => {
  const cap = defaultTrimPart("cap", frame);
  assert.equal(cap.y + cap.heightMm, 0, "de kap staat op de bovenkant van het kozijn");
  assert.ok(cap.x < 0 && cap.x + cap.widthMm > frame.outerWidth, "de kap steekt aan beide zijden over");
  const apron = defaultTrimPart("apron", frame);
  assert.equal(apron.y, frame.outerHeight, "het onderstuk hangt onder de onderdorpel");
  const consoles = defaultTrimPart("console", frame);
  assert.deepEqual([consoles.quantity, consoles.y], [2, frame.outerHeight]);
  const rosette = defaultTrimPart("rosette", frame);
  assert.equal(rosette.x + rosette.widthMm / 2, frame.outerWidth / 2, "de rozet zit in het midden");
});

test("frameTimber: the wood of a wooden frame, else just wood", () => {
  assert.equal(frameTimber({ material: { wood: "accoya" } }), "accoya");
  assert.equal(frameTimber({ material: "wood_aluminum" }), "hout");
  assert.equal(frameTimber(undefined), "hout");
});

test("trimRects: a pair is drawn mirrored about the centre line, one alone once", () => {
  const consoles = defaultTrimPart("console", frame);
  assert.deepEqual(trimRects(consoles, frame), [
    { x: 0, y: 1400, width: 80, height: 160 },
    { x: 920, y: 1400, width: 80, height: 160 },
  ]);
  assert.equal(trimRects({ ...consoles, quantity: 1 }, frame).length, 1);
  // a centred part mirrors onto itself and is drawn once
  const rosettes = { ...defaultTrimPart("rosette", frame), quantity: 2 };
  assert.equal(trimRects(rosettes, frame).length, 1);
});

test("trimExtents: the frame alone, and grown by what stands outside it", () => {
  assert.deepEqual(trimExtents({ frame }), { left: 0, top: 0, right: 1000, bottom: 1400 });
  const kozijn = { frame, trimParts: [defaultTrimPart("cap", frame), defaultTrimPart("console", frame)] };
  assert.deepEqual(trimExtents(kozijn), { left: -60, top: -180, right: 1060, bottom: 1560 });
});

test("trimPartProblem: names what is missing", () => {
  const good = defaultTrimPart("cap", frame);
  assert.equal(trimPartProblem({ ...good, heightMm: 0 }), "trim.errSize");
  assert.equal(trimPartProblem({ ...good, thicknessMm: NaN }), "trim.errSize");
  assert.equal(trimPartProblem({ ...good, x: NaN }), "trim.errPlace");
  assert.equal(trimPartProblem({ ...good, material: "  " }), "trim.errMaterial");
  assert.equal(trimPartProblem({ ...good, quantity: 0 }), "trim.errQuantity");
  assert.equal(trimPartProblem({ ...good, quantity: 1.5 }), "trim.errQuantity");
});
