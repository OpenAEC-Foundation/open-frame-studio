import test from "node:test";
import assert from "node:assert/strict";
import {
  CARRIER_KINDS, LAT_KINDS, LOOD_WIDTHS, MADE_CARRIERS, asKind, carrierOf, carrierProblem, defaultCarrier, defaultLat,
  defaultPart, latProblem, latProfiles, nameForWidth, outwardOf, overigOf, withProfile,
} from "./edgeLatten.js";

test("carrierOf: one carrier per side, also of a project from before", () => {
  assert.equal(carrierOf(undefined), null);
  assert.equal(carrierOf({ randsponningType: "vlak" }), null);
  const carrier = defaultCarrier("rekje");
  assert.equal(carrierOf({ carrier }), carrier);
  // a list of battens: the spouwlat carries, the rest is loose timber
  const listed = { latten: [{ kind: "stellat", width: 45, height: 18 }, { kind: "spouwlat", width: 121, height: 33 }] };
  assert.deepEqual([carrierOf(listed).kind, carrierOf(listed).width], ["spouwlat", 121]);
  assert.deepEqual(overigOf(listed).map((lat) => lat.kind), ["stellat"]);
  // no spouwlat among them: the first carries, as a strip
  const strips = { latten: [{ kind: "stellat", width: 45, height: 18 }, { kind: "overig", width: 30, height: 10 }] };
  assert.equal(carrierOf(strips).kind, "strook");
  assert.equal(overigOf(strips).length, 1);
  // the first form: one spouwlat
  const first = carrierOf({ spouwlat: { width: 140, height: 27, material: "vuren" } });
  assert.deepEqual([first.kind, first.width, first.height], ["spouwlat", 140, 27]);
  assert.deepEqual(overigOf({ carrier, overig: [defaultLat()] }).length, 1);
});

test("outwardOf: the parts stand beside each other, so the thickest shows in elevation", () => {
  assert.equal(outwardOf(null), 0);
  assert.equal(outwardOf({ carrier: { height: 38 }, overig: [{ height: 12 }] }), 38);
  assert.equal(outwardOf({ carrier: { height: 18 }, overig: [{ height: 22 }] }), 22);
  assert.equal(outwardOf({ latten: [{ height: 27 }, { height: 33 }, { height: 18 }] }), 33);
  assert.equal(outwardOf({ spouwlat: { height: 29 } }), 29);
});

test("defaultCarrier: every kind can be made, a batten is 38 thick and vuren, gegrond", () => {
  for (const kind of CARRIER_KINDS) assert.equal(carrierProblem(defaultCarrier(kind)), null, kind);
  const lat = defaultCarrier();
  assert.deepEqual([lat.kind, lat.width, lat.height, lat.material, lat.finish], ["spouwlat", 100, 38, "vuren", "gegrond"]);
  for (const kind of LAT_KINDS) assert.equal(latProblem(defaultLat(kind)), null, kind);
  assert.deepEqual(defaultPart("lood"), { kind: "lood", widthMm: LOOD_WIDTHS[0], ponds: 18 });
  assert.deepEqual(defaultPart("waterslag"), { kind: "waterslag" });
});

test("a batten wider than 100 mm is a rekje", () => {
  assert.equal(nameForWidth({ kind: "spouwlat", width: 100 }), "spouwlat");
  assert.equal(nameForWidth({ kind: "spouwlat", width: 101 }), "rekje");
  assert.equal(nameForWidth({ kind: "stelkozijn", width: 250 }), "stelkozijn");
  // another kind keeps the sizes the maker gave
  const rekje = asKind({ ...defaultCarrier(), width: 141, height: 44 }, "rekje");
  assert.deepEqual([rekje.kind, rekje.width, rekje.height], ["rekje", 141, 44]);
  assert.equal(asKind(null, "stelkozijn").kind, "stelkozijn");
});

test("withProfile: a drawn section gives its sizes, and taking it away keeps them", () => {
  const drawn = { id: "custom-spouwlat-33x121", name: "Spouwlat 33x121 met nok", width: 33, depth: 121, materialSubtype: "grenen" };
  const carrier = withProfile(defaultCarrier(), drawn);
  assert.deepEqual(carrier.profile, { id: "custom-spouwlat-33x121", name: "Spouwlat 33x121 met nok" });
  assert.deepEqual([carrier.width, carrier.height, carrier.material], [121, 33, "grenen"]);
  const plain = withProfile(carrier, null);
  assert.ok(!("profile" in plain));
  assert.deepEqual([plain.width, plain.height], [121, 33]);
});

test("latProfiles: only what the library or the editor marks as a batten", () => {
  const profiles = [{ id: "a", applicableAs: ["frame"] }, { id: "b", applicableAs: ["spouwlat"] }, { id: "c" }];
  assert.deepEqual(latProfiles(profiles).map((p) => p.id), ["b"]);
  assert.deepEqual(latProfiles(undefined), []);
});

test("carrierProblem and latProblem name what is missing", () => {
  assert.equal(carrierProblem(null), null);
  assert.equal(carrierProblem({ ...defaultCarrier(), width: 0 }), "edge.errSize");
  assert.equal(carrierProblem({ ...defaultCarrier(), material: " " }), "edge.errMaterial");
  // what is already in the wall needs no timber of ours
  assert.ok(!MADE_CARRIERS.includes("bestaande_lat"));
  assert.equal(carrierProblem({ ...defaultCarrier("bestaande_lat"), material: "" }), null);
  assert.equal(latProblem({ ...defaultLat(), height: NaN }), "edge.errSize");
  assert.equal(latProblem({ ...defaultLat(), material: " " }), "edge.errMaterial");
});
