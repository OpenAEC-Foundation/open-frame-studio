import test from "node:test";
import assert from "node:assert/strict";
import { cellsOf } from "./ifcxCells.js";

const part = (x, y, z, X, Y, Z, more = {}) => ({ box: [x, y, z, X, Y, Z], class: "", name: "", glass: false, ...more });
const glass = (...b) => part(...b, { glass: true });
const fit = (width, height, parts, cells = []) => ({ width, height, depth: 114, parts, cells });
const door = { kind: "Deur", name: "", typeName: "", operation: "" };
const window = { ...door, kind: "Raam" };

test("a leaf turns to the side it lies against; the hinge side is not guessed", () => {
  const m = cellsOf(fit(1015, 2358, [part(0, 0, 0, 1015, 114, 2358), part(43, 66, 0, 973, 106, 2315)]), door);
  assert.deepEqual(m.panels, ["door::inward"]);
  assert.match(m.note, /afgeleid.*Scharnierzijde staat niet/);
  const out = cellsOf(fit(1015, 2358, [part(0, 0, 0, 1015, 114, 2358), part(43, 8, 0, 973, 48, 2315)]), { ...door, operation: "SINGLE_SWING_LEFT" });
  assert.deepEqual(out.panels, ["door:left:outward"]);
  // in the middle it says nothing
  assert.deepEqual(cellsOf(fit(1015, 2358, [part(0, 0, 0, 1015, 114, 2358), part(43, 37, 0, 973, 77, 2315)]), door).panels, ["door:"]);
});

test("a door with a side light and a light over it", () => {
  const m = cellsOf(fit(1800, 2700, [
    part(0, 0, 0, 1800, 114, 2700),
    part(60, 60, 0, 1000, 114, 2200),
    glass(200, 80, 1000, 860, 100, 2000),
    glass(1060, 40, 60, 1740, 64, 2200),
    part(1000, 0, 0, 1060, 114, 2200),
  ]), door);
  assert.deepEqual([m.columns, m.columnWidths, m.panels], [[1030], [60], ["door::inward", "fixed:"]]);
  const over = cellsOf(fit(1000, 2700, [part(0, 0, 0, 1000, 114, 2700), part(60, 60, 0, 940, 114, 2200), glass(60, 40, 2260, 940, 64, 2640)]), door);
  assert.deepEqual([over.rows, over.panels], [[470], ["fixed:", "door::inward"]]);
});

test("a sash with its glass opens, glass alone does not", () => {
  const m = cellsOf(fit(1600, 1400, [
    part(0, 0, 0, 1600, 114, 1400), part(60, 50, 60, 770, 114, 1340), glass(130, 70, 130, 700, 94, 1270), glass(830, 40, 60, 1540, 64, 1340),
  ]), window);
  assert.deepEqual([m.columns, m.panels], [[800], ["turn::inward", "fixed:"]]);
  // the name of the whole says more about its only sash
  const named = cellsOf(fit(800, 1400, [part(0, 0, 0, 800, 114, 1400), part(60, 50, 60, 740, 114, 1340), glass(130, 70, 130, 670, 94, 1270)]), { ...window, typeName: "Draaikiep rechts" });
  assert.deepEqual(named.panels, ["turn_tilt:right:inward"]);
});

test("timber round glass is a sash, a frame at the edge is not", () => {
  const member = { class: "IfcMember" };
  const m = cellsOf(fit(1600, 1400, [
    part(0, 0, 0, 834, 114, 1400, member), part(766, 0, 0, 1600, 114, 1400, member),
    part(60, 50, 60, 770, 114, 1340, member), glass(130, 70, 130, 700, 94, 1270), glass(830, 40, 60, 1540, 64, 1340),
  ]), window);
  assert.deepEqual([m.columns, m.panels], [[800], ["turn::inward", "fixed:"]]);
});

test("glass within the outline of other glass is told", () => {
  const m = cellsOf(fit(1800, 1900, [part(0, 0, 0, 1800, 114, 1900), glass(67, 40, 67, 1733, 64, 1833), glass(430, 40, 67, 1370, 64, 1470)]), window);
  assert.match(m.note, /binnen een ander vak/);
});

test("two leaves without a post are one double door", () => {
  const leaves = [part(60, 70, 0, 1000, 114, 2300), part(1002, 70, 0, 1940, 114, 2300)];
  const m = cellsOf(fit(2000, 2360, [part(0, 0, 0, 2000, 114, 2360), ...leaves]), door);
  assert.deepEqual(m.layout.vulling, { type: "deur", doorKind: "dubbel", opensOutward: false });
  assert.deepEqual(m.panels, []);
  // with a post between them they are two doors
  const two = cellsOf(fit(2060, 2360, [part(0, 0, 0, 2060, 114, 2360), part(60, 70, 0, 1000, 114, 2300), part(1060, 70, 0, 2000, 114, 2300), part(1000, 0, 0, 1060, 114, 2300)]), door);
  assert.deepEqual(two.panels, ["door::inward", "door::inward"]);
});

test("staggered lights become a free layout", () => {
  const m = cellsOf(fit(2000, 2000, [glass(60, 40, 60, 960, 64, 1940), glass(1020, 40, 60, 1940, 64, 760), glass(1020, 40, 820, 1940, 64, 1940)]), window);
  assert.equal(m.layout.direction, "row");
  assert.deepEqual(m.layout.children.map((c) => Math.round(c.size)), [900, 920]);
  assert.deepEqual(m.layout.children[1].node.children.map((c) => Math.round(c.size)), [1120, 700]);
});

test("no frame below a side light is a parapet", () => {
  const cell = (panelType) => ({ panelType, openingDirection: "", hingeSide: "", isDouble: false, detail: { of: panelType } });
  const m = cellsOf(fit(2000, 2300, [
    part(0, 0, 0, 986, 114, 2300), part(919, 0, 926, 2000, 114, 2300),
    part(67, 24, 67, 919, 91, 2233, { cell: 0 }), part(986, 45, 993, 1933, 69, 2233, { cell: 1 }),
  ], [cell("door"), cell("fixed_glass")]), door);
  assert.deepEqual(m.details, [{ of: "door" }, { of: "fixed_glass" }, null]);
  const [left, right] = m.layout.children;
  assert.deepEqual([left.size, right.size, left.node.vulling.type], [852, 947, "deur"]);
  assert.deepEqual(right.node.children.map((c) => [c.size, c.node.vulling.type]), [[1240, "glas"], [859, "buiten"]]);
  assert.deepEqual(m.codes, ["door:", "fixed:"]);
});

test("cells that the file names are taken as they are", () => {
  const cell = (panelType, openingDirection = "", hingeSide = "") => ({ detail: { of: panelType }, panelType, openingDirection, hingeSide, isDouble: false });
  const parts = [
    part(0, 0, 0, 67, 114, 1500), part(1100, 0, 67, 1167, 114, 1433),
    // a sash lies over the rebate of its frame
    part(50, 30, 50, 1117, 100, 1450, { cell: 0 }),
    part(1150, 40, 50, 2350, 64, 1450, { cell: 1 }),
  ];
  const cells = [cell("turn_tilt", "inward", "right"), cell("fixed_glass")];
  const m = cellsOf(fit(2400, 1500, parts, cells), window);
  assert.deepEqual(m.details, [{ of: "turn_tilt" }, { of: "fixed_glass" }]);
  assert.deepEqual([m.columns, m.columnWidths, m.panels, m.face, m.note], [[1133.5], [67], ["turn_tilt:right:inward", "fixed:"], 67, ""]);
  // a cell without a shape: do not take half of them
  assert.match(cellsOf(fit(2400, 1500, parts, [...cells, cells[1]]), window).note, /Niet elk vak heeft een vorm/);
});

test("a grid that the file gives is taken whole", () => {
  const grid = { columns: [{ size: 500 }, { size: 600 }], rows: [{ size: 900 }], whiplash: 70 };
  const cells = [{ panelType: "turn", openingDirection: "outward", hingeSide: "left" }, { panelType: "fixed_glass", openingDirection: "", hingeSide: "" }];
  const m = cellsOf({ width: 1234, height: 1034, parts: [], cells, grid }, window);
  assert.deepEqual([m.grid, m.panels, m.columns, m.layout, m.note], [grid, ["turn:left:outward", "fixed:"], [], null, ""]);
});

test("without shapes the name decides", () => {
  assert.deepEqual(cellsOf(fit(900, 2300, []), { ...door, typeName: "Schuifdeur" }).panels, ["sliding:"]);
  assert.deepEqual(cellsOf(fit(900, 1200, []), window).panels, ["fixed:"]);
});

test("the words of IFC for the way a window opens", () => {
  const code = (operation) => cellsOf(fit(800, 1400, []), { ...window, operation }).panels[0];
  assert.deepEqual(["SIDEHUNGLEFTHAND", "TILTANDTURNRIGHTHAND", "BOTTOMHUNG", "TOPHUNG", "PIVOTVERTICAL", "SLIDINGHORIZONTAL", "FIXEDCASEMENT"].map(code),
    ["turn:left", "turn_tilt:right", "tilt:", "top_hung:", "pivot:", "sliding:", "fixed:"]);
});

test("the hinge side of IFC goes before that in a name", () => {
  // DIN counts the other way round: a DIN left door is a right one in IFC
  const side = (operation) => cellsOf(fit(1000, 2300, []), { ...door, name: "Deur links", operation }).panels[0];
  assert.deepEqual(["SINGLE_SWING_RIGHT", "SINGLE_SWING_LEFT", ""].map(side), ["door:right", "door:left", "door:left"]);
});

test("the way the placement tells goes for the only leaf, before its place in the frame", () => {
  const at = (swing, parts, host = door) => cellsOf({ ...fit(1015, 2358, parts), swing }, { ...host, operation: "SINGLE_SWING_RIGHT" }).panels;
  const frame = part(0, 0, 0, 1015, 114, 2358);
  const leaf = part(43, 66, 0, 973, 106, 2315);
  assert.deepEqual([at("outward", [frame, leaf]), at("inward", [frame, leaf]), at(null, [frame, leaf])], [["door:right:outward"], ["door:right:inward"], ["door:right:inward"]]);
  // without a shape, and a name that says otherwise
  assert.deepEqual(at("inward", [], { ...door, name: "Buitendraaiend" }), ["door:right:inward"]);
  const pair = [frame, part(43, 66, 0, 505, 106, 2315), part(510, 66, 0, 973, 106, 2315)];
  assert.ok(cellsOf({ ...fit(1015, 2358, pair), swing: "outward" }, { ...door, operation: "DOUBLE_DOOR_SINGLE_SWING" }).codes.includes("double::outward"));
});
