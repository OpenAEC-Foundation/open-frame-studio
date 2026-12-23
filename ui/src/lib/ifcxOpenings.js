// Frames for what the IFCX reader (ofs-core/src/import/ifcx.rs) found. All in mm.
import { cellsOf } from "./ifcxCells.js";
import { insetShape } from "./ifcxShape.js";

const DEPTH = 114;

/**
 * The size and place of a frame, the way `add_ifcx_frames` takes it.
 * A hole gets a frame that leaves `gap` free all round, its outside face
 * `reveal` behind the outside of the wall. A window or door keeps its size.
 */
export function frameMeasure(fit, { gap = 5, reveal = 0 } = {}, host = {}) {
  const g = fit.opening ? gap : 0;
  const depth = fit.opening || !(fit.depth >= 30 && fit.depth <= 500) ? DEPTH : fit.depth;
  const cells = fit.opening ? { columns: [], columnWidths: [], rows: [], panels: [], codes: [], note: "" } : cellsOf(fit, host);
  const { shape = null, width, height, x, z } = insetShape(fit, g);
  // a parapet is a shape that the cells tell
  const strange = fit.shapeKnown === false && !JSON.stringify(cells.layout ?? null).includes('"buiten"');
  return {
    ...cells,
    colors: fit.colors ?? null,
    profiles: fit.profiles ?? null,
    frame: fit.frame ?? null,
    shape,
    width,
    height,
    depth,
    // from the lower left corner on the outside, along the wall, inwards and up
    offset: [x, depth + (fit.opening ? reveal : 0), z],
    // equal frames become one mark with several places
    signature: "ifcx" + (cells.layout || cells.grid || shape || fit.colors || fit.profiles || fit.frame ? JSON.stringify([cells.layout, cells.grid, shape, cells.details, fit.colors, fit.profiles, fit.frame]) : ""),
    note: [fit.note, strange && "Vorm niet herkend: rechthoekig ingelezen", cells.note].filter(Boolean).join(" · "),
  };
}

export const frameMeasures = (candidates, fits, options) =>
  Object.fromEntries(candidates.map((c) => [c.guid, frameMeasure(fits[c.guid], options, c)]));

/** The curtain walls of a file as rows of the list, beside the frames. */
export const curtainRows = (walls = []) =>
  walls.map((w) => ({
    curtain: true, guid: w.guid, name: w.name, tag: w.mark, level: w.level, material: "", typeName: w.name, kind: "Vliesgevel", label: "Vliesgevel",
    width: Math.round(w.overallWidth), height: Math.round(w.overallHeight), panels: w.panels.length,
    movements: [], tags: [], layers: [], operation: "",
  }));

/** What the viewer needs, out of the plain numbers from the reader. */
export const sceneParts = (parts) =>
  parts.map((p) => ({ guid: p.guid, role: p.glass ? "glass" : "frame", xyz: Float32Array.from(p.xyz), idx: Uint32Array.from(p.idx) }));
