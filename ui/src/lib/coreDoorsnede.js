// The section of a connection is made in the core (connection_section.rs) and
// comes over as shapes and a numbered legend; the editor draws it and this file
// writes it as a standalone SVG for print.

import { hatchOf, patternDefs, patternId } from "./hatches.js";

const mm = (v) => Math.round(v * 100) / 100 || 0;
const esc = (text) => String(text).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
const FILL = {
  frame: "#d9b98a", sash: "#d9b98a", threshold: "#8fcdff", cavity: "#ffffff", glass: "#bde0f7", bead: "#b8864b", carrier: "#b8864b", lat: "#b8864b",
  outerLeaf: "#b5654a", innerLeaf: "#9a9a9a", insulation: "#e6d36a", seal: "#4a90d9", existing: "none",
  plaster: "#dcdbd6", mortar: "#ccc7ba", trim: "#dcc8a0", sillBrick: "#5b5b5b", sheet: "#8c99a6", floor: "#cccccc",
};
const LINE = { water: ["#2b6a3a", 2.4], folie: ["#c0392b", 1.4], drawn: ["#333333", 0.5] };

/** The shapes, in the plane of the sheet, as an open or a closed path. */
export const pathOf = (points, closed) => "M " + points.map(([x, y]) => `${x} ${y}`).join(" L ") + (closed ? " Z" : "");

/** The middle of a shape, for its number. */
export const centreOf = (points) => [
  points.reduce((sum, p) => sum + p[0], 0) / points.length,
  points.reduce((sum, p) => sum + p[1], 0) / points.length,
];

/** The numbers with their places, as the core spread them: the circle at `tag`, the part at `at`. */
export const tagsOf = (section) =>
  section.tags || section.shapes.filter((s) => s.n).map((s) => ({ n: s.n, at: centreOf(s.points), tag: centreOf(s.points) }));

/** One line of the legend as it is read: number, what, and who delivers it. */
export const legendRow = (item) => `${item.n}  ${item.text}${item.delivery ? ` (${item.delivery})` : ""}`;

/**
 * The section as a standalone SVG for print: drawn 1 unit = 1 mm, shown at
 * 1:`scale` on paper, with a title and the legend under it. `rows` are the
 * lines of the legend, already in the reader's language.
 */
export function aansluitSvg(section, { title = "", outside = "", rows = [], scale = 5, material = null } = {}) {
  const [x0, y0, x1, y1] = section.bounds;
  const [boxWidth, boxHeight] = [x1 - x0, y1 - y0];
  const rowHeight = 9, head = title ? 14 : 0, foot = rows.length * rowHeight + 8;
  // wide enough for the longest line under it: a letter is a little over half its size
  const width = mm(Math.max(boxWidth, 120, title.length * 5.2 + 4, ...rows.map((row) => row.length * 3.5 + 4))), total = head + boxHeight + foot;
  const hatches = section.shapes.map((shape) => (shape.line ? null : hatchOf(shape.kind, material)));
  const parts = section.shapes.map((shape, i) => {
    const dash = shape.dash ? ` stroke-dasharray="${shape.dash[0]} ${shape.dash[1]}"` : "";
    if (shape.line) {
      const [stroke, w] = LINE[shape.kind] || ["#1f2933", 1.6];
      return `<path d="${pathOf(shape.points, false)}" fill="none" stroke="${stroke}" stroke-width="${w}"${dash}/>`;
    }
    const hatch = hatches[i], d = pathOf(shape.points, true);
    const lines = (hatch?.lines || []).map((_, j) => `<path d="${d}" fill="url(#${patternId(hatch, j)})" stroke="none"/>`).join("");
    return `<path d="${d}" fill="${hatch?.background || FILL[shape.kind] || "none"}" stroke="#222" stroke-width="0.5"${dash}/>${lines}`;
  });
  const tags = tagsOf(section).map(({ n, at, tag }) => {
    const [cx, cy] = tag.map(mm), [ax, ay] = at.map(mm);
    const line = ax === cx && ay === cy ? "" : `<path d="M ${ax} ${ay} L ${cx} ${cy}" stroke="#d97706" stroke-width="0.8"/><circle cx="${ax}" cy="${ay}" r="1.1" fill="#d97706"/>`;
    return `${line}<circle cx="${cx}" cy="${cy}" r="5.5" fill="#fff" stroke="#d97706" stroke-width="0.8"/><text x="${cx}" y="${mm(cy + 2.4)}" font-size="6.5" text-anchor="middle">${n}</text>`;
  });
  const legend = rows.map((row, i) => `<text x="${x0 + 2}" y="${y1 + 8 + i * rowHeight}" font-size="6.5">${esc(row)}</text>`);
  const lines = [
    `<svg xmlns="http://www.w3.org/2000/svg" width="${mm(width / scale)}mm" height="${mm(total / scale)}mm" viewBox="${x0} ${y0 - head} ${width} ${total}" font-family="Inter, Arial, sans-serif">`,
    title ? `<text x="${x0 + 2}" y="${y0 - 4}" font-size="9" font-weight="bold">${esc(title)}</text>` : "",
    `<defs>${patternDefs(hatches, scale)}</defs>`,
    `<g>${parts.join("")}${tags.join("")}</g>`,
    outside ? `<text x="${x0 + 3}" y="${y0 + 8}" font-size="6.5" fill="#666">${esc(outside)}${section.side < 2 ? " ↑" : " ←"}</text>` : "",
    ...legend,
    "</svg>",
  ];
  return lines.filter(Boolean).join("\n");
}
