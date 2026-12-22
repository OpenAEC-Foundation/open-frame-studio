// Frames for what the IFCX reader (ofs-core/src/import/ifcx.rs) found. All in mm.
import { cellsOf } from "./ifcxCells.js";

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
  return {
    ...cells,
    width: fit.width - 2 * g,
    height: fit.height - 2 * g,
    depth,
    // from the lower left corner on the outside, along the wall, inwards and up
    offset: [g, depth + (fit.opening ? reveal : 0), g],
    // equal frames become one mark with several places
    signature: "ifcx" + (cells.layout ? JSON.stringify(cells.layout) : ""),
    note: [fit.note, cells.note].filter(Boolean).join(" · "),
  };
}

export const frameMeasures = (candidates, fits, options) =>
  Object.fromEntries(candidates.map((c) => [c.guid, frameMeasure(fits[c.guid], options, c)]));

/** What the viewer needs, out of the plain numbers from the reader. */
export const sceneParts = (parts) =>
  parts.map((p) => ({ guid: p.guid, role: p.glass ? "glass" : "frame", xyz: Float32Array.from(p.xyz), idx: Uint32Array.from(p.idx) }));
