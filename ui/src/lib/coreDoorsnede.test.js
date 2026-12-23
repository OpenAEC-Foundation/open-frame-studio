import test from "node:test";
import assert from "node:assert/strict";
import { aansluitSvg, centreOf, legendRow, pathOf } from "./coreDoorsnede.js";

// a section as the core sends it
const section = {
  side: 0,
  bounds: [-60, -20, 140, 140],
  notes: [],
  legend: [
    { n: 1, text: "Kozijnhout Meranti 67x114mm", delivery: null, deliveryCode: null },
    { n: 2, text: "Spouwlat 38 × 100 vuren & meer", delivery: "Af fabriek", deliveryCode: "fabriek" },
    { n: 3, text: "Folie dampopen, buiten", delivery: "Af fabriek", deliveryCode: "fabriek" },
  ],
  shapes: [
    { kind: "frame", n: 1, line: false, dash: null, points: [[0, 0], [67, 0], [67, 114], [0, 114]] },
    { kind: "carrier", n: 2, line: false, dash: null, points: [[-38, 10], [0, 10], [0, 110], [-38, 110]] },
    { kind: "sash", n: null, line: false, dash: null, points: [[53, 57], [131, 57], [131, 113], [53, 113]] },
    { kind: "folie", n: 3, line: true, dash: [4, 2], points: [[-60, -2], [0, -2]] },
  ],
};

test("a shape is a path, open or closed, and a number stands in its middle", () => {
  assert.equal(pathOf([[0, 0], [10, 0], [10, 5]], true), "M 0 0 L 10 0 L 10 5 Z");
  assert.equal(pathOf([[0, 0], [10, 0]], false), "M 0 0 L 10 0");
  assert.deepEqual(centreOf([[0, 0], [10, 0], [10, 10], [0, 10]]), [5, 5]);
});

test("a legend row says the number, what it is and who delivers it", () => {
  assert.equal(legendRow(section.legend[0]), "1  Kozijnhout Meranti 67x114mm");
  assert.equal(legendRow(section.legend[1]), "2  Spouwlat 38 × 100 vuren & meer (Af fabriek)");
});

test("the section as an SVG for print: 1:5 on paper, with a title and the legend under it", () => {
  const rows = section.legend.map(legendRow);
  const svg = aansluitSvg(section, { title: "K01 links <jamb>", outside: "buiten", rows });
  assert.ok(svg.startsWith("<svg xmlns=") && svg.trimEnd().endsWith("</svg>"));
  assert.ok(svg.includes("K01 links &lt;jamb&gt;") && svg.includes("vuren &amp; meer"), "text is escaped");
  // a number for each numbered shape, a path for each shape
  assert.equal(svg.match(/<circle/g).length, 3);
  // every part once, and over it a layer for each family of lines of its hatch
  const layers = (svg.match(/fill="url\(#arcering-/g) || []).length;
  assert.ok(layers > 0, "the materials are hatched");
  assert.equal(svg.match(/<path/g).length - layers, section.shapes.length);
  const mmWide = Number(svg.match(/width="([\d.]+)mm"/)[1]);
  assert.equal(mmWide, 40, "200 units wide at 1:5");
  assert.ok(svg.includes('stroke-dasharray="4 2"'), "the dampopen foil is dashed");
  // hardwood where the frame's wood is not given, vuren for the carrier: the colours of the detail model
  assert.ok(svg.includes('fill="rgb(210,175,135)"') && svg.includes('fill="rgb(240,220,185)"'), "the member and the carrier have their colours");
  const meranti = aansluitSvg(section, { material: { wood: "meranti" } });
  assert.ok(meranti.includes('fill="rgb(180,115,75)"') && meranti.includes('id="arcering-loofhout_meranti-1"'), "meranti is crossed");
  assert.ok(svg.includes("↑"), "outside is up in a plan section");
  assert.ok(!svg.includes("NaN") && !svg.includes("undefined"));
  // a vertical section has outside on the left
  assert.ok(aansluitSvg({ ...section, side: 2 }, { outside: "buiten" }).includes("←"));
});
