import { test } from "node:test";
import assert from "node:assert/strict";
import { sillProfiles } from "./sillProfiles.js";

test("the profiles on the sill and on a tussendorpel stand where they are", () => {
  const part = (x, lengthMm, low, high) => ({ x, lengthMm, outline: [[low, 40], [high, 40], [high, 42], [low, 42]] });
  const geometry = {
    outerRect: { x: 0, y: 0, width: 1000, height: 1200 },
    timberSill: { parts: [part(67, 400, 60, 84)] },
    timberRails: [{ rect: { x: 67, y: 500, width: 866, height: 67 }, section: { parts: [part(534, 399, 62, 100)] } }],
  };
  assert.deepEqual(sillProfiles(geometry), [
    { x: 67, y: 1116, width: 400, height: 24 },
    { x: 534, y: 467, width: 399, height: 38 },
  ]);
  assert.deepEqual(sillProfiles({ outerRect: { x: 0, y: 0, width: 1, height: 1 } }), []);
  assert.deepEqual(sillProfiles(null), []);
});
