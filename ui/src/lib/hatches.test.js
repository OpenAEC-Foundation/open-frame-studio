import test from "node:test";
import assert from "node:assert/strict";
import { hatchOf, frameHatchKey, patternDefs, patternId, hatchTable } from "./hatches.js";

test("wood is hatched by its kind: softwood one way, hardwood crossed", () => {
  assert.equal(frameHatchKey({ wood: "vuren" }), "naaldhout_vuren");
  assert.equal(hatchOf("frame", { wood: "vuren" }).lines.length, 1);
  const meranti = hatchOf("frame", { wood: "meranti" });
  assert.deepEqual(meranti.lines.map((l) => l.angle), [45, 135]);
  assert.equal(meranti.background, "rgb(180,115,75)");
  assert.equal(frameHatchKey("pvc"), "kunststof");
  assert.equal(frameHatchKey("aluminum"), "aluminium");
});

test("a sash is told apart from its frame by the direction of its hatch", () => {
  const frame = hatchOf("frame", { wood: "vuren" }), sash = hatchOf("sash", { wood: "vuren" });
  assert.deepEqual([frame.lines[0].angle, sash.lines[0].angle], [45, 135]);
  assert.notEqual(frame.key, sash.key);
  assert.equal(frame.background, sash.background);
});

test("the wall, the glass and the insulation have their own hatch", () => {
  assert.equal(hatchOf("outerLeaf", "pvc").lines[0].spacing, 10.16);
  assert.equal(hatchOf("glass").lines.length, 0);
  assert.deepEqual(hatchOf("insulation").lines.map((l) => l.angle), [60, 120]);
  assert.equal(hatchOf("carrier.stelkozijn").key, "naaldhout_vuren");
  for (const kind of ["existing", "cavity", "water", "drawn", undefined]) assert.equal(hatchOf(kind), null);
});

test("a pattern per family of lines, once per hatch, at the scale of the drawing", () => {
  const meranti = hatchOf("frame", { wood: "meranti" });
  const defs = patternDefs([meranti, meranti, hatchOf("glass"), null]);
  assert.equal(defs.match(/<pattern /g).length, 2);
  assert.ok(defs.includes(`id="${patternId(meranti, 1)}"`));
  assert.ok(defs.includes('height="5"'), "1 mm on paper at 1:5 is 5 mm in the drawing");
  assert.ok(defs.includes("rotate(-135)"));
  const stone = patternDefs([hatchOf("threshold")], 2);
  assert.ok(stone.includes('height="12"'));
});

test("every hatch names the Revit type it was taken from", () => {
  const all = hatchTable();
  assert.ok(all.length >= 15);
  assert.ok(all.every((h) => h.label && h.revit.startsWith("FR_")));
});
