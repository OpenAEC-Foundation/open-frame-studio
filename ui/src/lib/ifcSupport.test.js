import test from "node:test";
import assert from "node:assert/strict";
import { ifcPreflight, ifcStructuralBlocker } from "./ifcSupport.js";

const fixed = { mark: "K01", frame: { shape: { shapeType: "rectangular" } }, cells: [{ panelType: "fixed_glass" }] };
const turn = { mark: "K02", frame: { shape: { shapeType: "rectangular" } }, cells: [{ panelType: "turn_tilt" }] };
const free = { mark: "K03", frame: { shape: { shapeType: "rectangular" } }, cells: [], layout: { kind: "leaf" } };
const arched = { mark: "K04", frame: { shape: { shapeType: "arched" } }, cells: [{ panelType: "fixed_glass" }] };

test("fixed glass passes at LOD 300 unchanged", () => {
  const r = ifcPreflight([fixed], "300");
  assert.deepEqual([r.ok, r.lod, r.downgraded, r.message], [true, "300", false, null]);
});

test("vrije indeling is blocked before the dialog and names the way out", () => {
  const r = ifcPreflight([fixed, free], "200");
  assert.equal(r.ok, false);
  assert.match(r.message, /K03/);
  assert.match(r.message, /Terug naar raster/);
});

test("modeluitvoer behoudt de boog en LOD 300 bij draaiende delen",()=>{
  assert.equal(ifcStructuralBlocker(arched),null);
  for (const shapeType of ["arched","round","elliptical","polygon","triangle","trapezoid","arched_trapezoid"]){
    const r=ifcPreflight([{...arched,frame:{shape:{shapeType}}},turn,{...turn,cells:[{panelType:"door"}]}],"300");
    assert.deepEqual([r.ok,r.lod,r.downgraded],[true,"300",false]);
  }
});
test("een aanbouw blijft geblokkeerd",()=>assert.equal(ifcPreflight([{...fixed,extensions:[{}]}],"300").ok,false));
test("LOD 200 blijft beschikbaar",()=>assert.equal(ifcPreflight([turn],"200").lod,"200"));
