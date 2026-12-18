import test from "node:test";
import assert from "node:assert/strict";
import { scheduleRows, scheduleCsv } from "./frameSchedule.js";
import { melkmeisje1 } from "./layout.js";

const frame = {
  mark: "A", name: "Entree", frame: { outerWidth: 1400, outerHeight: 2200, material: "pvc" },
  grid: { columns: [1], rows: [1] },
  cells: [{ panelType: "panel", glazing: { glassType: "HR++", ugValue: 1.1 } }],
};
const parts = {
  kozijnMark: "A", kozijnName: "Entree", glassList: [], cutList: [],
  panelList: [{ panelType: "Massief", quantity: 1 }],
};
const t = key => key;

test("A closed panel does not inherit glass or Ug from the grid default", () => {
  const [r] = scheduleRows([frame], [parts], t);
  assert.equal(r.material, "material.pvc");
  assert.deepEqual([r.fillings, r.ug, r.panes, r.panels, r.area], ["Massief", [], 0, 1, 0]);
});

test("Stepped layout overrides the grid, excludes masonry and counts production quantities", () => {
  const glass = { pieceId: "A-V1", glassType: "HR++", ugValue: 1, areaM2: 0.75,
    quantity: 2, productionReady: false, productionIssue: "Glasdikte" };
  const [r] = scheduleRows([{ ...frame, layout: melkmeisje1() }],
    [{ ...parts, glassList: [glass], panelList: [] }], t);
  assert.deepEqual([r.cells, r.panes, r.panels, r.area], [2, 2, 0, 1.5]);
  assert.deepEqual(r.issues, ["A-V1 · Glasdikte"]);
});

test("Duplicate marks stay distinct and missing records never look like zero quantities", () => {
  const [a,b] = scheduleRows([frame, { ...frame, mark: " a " }], [parts, parts], t);
  assert.deepEqual(a.issues, ["schedule.duplicate"]);
  assert.deepEqual(b.issues, ["schedule.duplicate", "schedule.failed"]);
  assert.equal(b.panels, null);
  assert.equal(a.panels, 1);
});

test("CSV escapes quotes, separators and formula prefixes", () => {
  assert.equal(scheduleCsv(["A","B"], [['=1+1','a;"b"']]),
    '\uFEFF"A";"B"\r\n"\'=1+1";"a;""b"""');
});

test("fixed light flags a bead or glazing package crossing the 106 mm sill shoulder",()=>{
  const k=structuredClone(frame);
  Object.assign(k.frame,{frameDepth:114,profileSnapshot:{sponningDiepte:51,glaslatBreedte:15},sillProfile:{id:"ofs-vast-voet"}});
  k.cells[0].panelType="fixed_glass";
  const clash=()=>scheduleRows([k],[parts],t)[0].issues.some(s=>s.includes("opstand"));
  k.cells[0].glazing.thicknessMm=24;
  assert.equal(clash(),false);
  k.cells[0].glazing.thicknessMm=28;
  assert.equal(clash(),true);
  k.cells[0].glazing.thicknessMm=24;
  k.cells[0].glaslat={widthMm:17};
  assert.equal(clash(),true);
});
