import test from "node:test";
import assert from "node:assert/strict";
import { LAT_KINDS, defaultLat, latProblem, latProfiles, lattenOf, outwardOf, withProfile } from "./edgeLatten.js";

test("lattenOf: the battens of a side, also of a project from before", () => {
  assert.deepEqual(lattenOf(undefined), []);
  assert.deepEqual(lattenOf({ randsponningType: "haaks" }), []);
  const two = [defaultLat("spouwlat"), defaultLat("stellat")];
  assert.equal(lattenOf({ latten: two }), two);
  const [old] = lattenOf({ spouwlat: { width: 140, height: 27, material: "vuren" } });
  assert.deepEqual([old.kind, old.width, old.height, old.glued], ["spouwlat", 140, 27, true]);
});

test("outwardOf: battens stand beside each other, so the thickest shows in elevation", () => {
  assert.equal(outwardOf(null), 0);
  assert.equal(outwardOf({ latten: [{ height: 27 }, { height: 33 }, { height: 18 }] }), 33);
  assert.equal(outwardOf({ spouwlat: { height: 29 } }), 29);
});

test("defaultLat: every kind gives a batten that can be made", () => {
  for (const kind of LAT_KINDS) assert.equal(latProblem(defaultLat(kind)), null, kind);
  assert.deepEqual([defaultLat().width, defaultLat().height], [100, 27]);
});

test("withProfile: a drawn batten gives its sizes, and taking it away keeps them", () => {
  const drawn = { id: "custom-spouwlat-33x121", name: "Spouwlat 33x121 met nok", width: 33, depth: 121, materialSubtype: "grenen" };
  const lat = withProfile(defaultLat(), drawn);
  assert.deepEqual(lat.profile, { id: "custom-spouwlat-33x121", name: "Spouwlat 33x121 met nok" });
  assert.deepEqual([lat.width, lat.height, lat.material], [121, 33, "grenen"]);
  const plain = withProfile(lat, null);
  assert.ok(!("profile" in plain));
  assert.deepEqual([plain.width, plain.height], [121, 33]);
});

test("latProfiles: only what the library or the editor marks as a batten", () => {
  const profiles = [{ id: "a", applicableAs: ["frame"] }, { id: "b", applicableAs: ["spouwlat"] }, { id: "c" }];
  assert.deepEqual(latProfiles(profiles).map((p) => p.id), ["b"]);
  assert.deepEqual(latProfiles(undefined), []);
});

test("latProblem: names what is missing", () => {
  assert.equal(latProblem({ ...defaultLat(), width: 0 }), "edge.errSize");
  assert.equal(latProblem({ ...defaultLat(), height: NaN }), "edge.errSize");
  assert.equal(latProblem({ ...defaultLat(), material: " " }), "edge.errMaterial");
});
