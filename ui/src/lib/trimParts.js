// Ornamental parts of a frame (#17): a cap, a cornice, consoles, rosettes,
// mouldings and an apron. Each is a part of its own outside the daylight
// opening, with a blank size, a timber and a place in the front elevation
// (mm from the top-left of the frame; above the frame is a negative y).

import { trimShape } from "./trimShapes.js";

export const TRIM_KINDS = ["cap", "cornice", "console", "rosette", "moulding", "apron"];

const round = (value) => Math.round(value);

/** The timber a frame is made of, as a word the workshop reads. */
export function frameTimber(frame) {
  const material = frame?.material;
  if (material && typeof material === "object") return String(Object.values(material)[0] ?? "hout");
  return "hout";
}

/**
 * A new part of `kind` for `frame`, with a size and a place that suit the
 * frame: the cap and the cornice reach over its sides, the consoles stand
 * under its sill, the rosette sits on the middle of its head.
 */
export function defaultTrimPart(kind, frame) {
  const { outerWidth: w, outerHeight: h, frameWidth: fw = 67 } = frame;
  const material = frameTimber(frame);
  const outline = trimShape({ cap: "arch", console: "console", rosette: "disc", apron: "scallop" }[kind]);
  const part = (widthMm, heightMm, thicknessMm, x, y, quantity = 1) => ({
    kind, name: "", material,
    widthMm: round(widthMm), heightMm: round(heightMm), thicknessMm: round(thicknessMm),
    x: round(x), y: round(y), quantity, ...(outline.length ? { outline } : {}),
  });
  switch (kind) {
    case "cap": {
      const height = Math.max(120, Math.min(320, w * 0.18));
      return part(w + 120, height, 28, -60, -height);
    }
    case "cornice":
      return part(w + 180, 60, 70, -90, -60);
    case "console":
      return part(80, 160, 70, 0, h, 2);
    case "rosette": {
      const size = Math.max(40, Math.min(120, fw * 1.2));
      return part(size, size, 20, w / 2 - size / 2, fw / 2 - size / 2);
    }
    case "moulding":
      return part(w, 30, 18, 0, -30);
    case "apron":
      return part(w, 180, 28, 0, h);
    default:
      throw new Error(`Onbekend sierdeel: ${kind}`);
  }
}

/**
 * Where a part is drawn: its own rectangle and, when there are two or more of
 * it, the second one mirrored about the centre line of the frame. Further
 * copies are counted but not drawn.
 */
export function trimRects(part, frame) {
  const first = { x: part.x, y: part.y, width: part.widthMm, height: part.heightMm };
  if (!(part.quantity >= 2)) return [first];
  const mirrored = { ...first, x: frame.outerWidth - part.x - part.widthMm };
  return Math.abs(mirrored.x - first.x) < 0.5 ? [first] : [first, mirrored];
}

/**
 * The box of the frame with its ornamental parts, in the frame's coordinates:
 * the frame alone is 0, 0 to its width and height.
 */
export function trimExtents(kozijn) {
  const frame = kozijn?.frame;
  const box = { left: 0, top: 0, right: frame?.outerWidth ?? 0, bottom: frame?.outerHeight ?? 0 };
  for (const part of kozijn?.trimParts || []) {
    for (const r of trimRects(part, frame)) {
      if (![r.x, r.y, r.width, r.height].every(Number.isFinite)) continue;
      box.left = Math.min(box.left, r.x);
      box.top = Math.min(box.top, r.y);
      box.right = Math.max(box.right, r.x + r.width);
      box.bottom = Math.max(box.bottom, r.y + r.height);
    }
  }
  return box;
}

/** Why a part cannot be made, as a translation key; `null` when it can. */
export function trimPartProblem(part) {
  const positive = (value) => Number.isFinite(value) && value > 0;
  if (![part.widthMm, part.heightMm, part.thicknessMm].every(positive)) return "trim.errSize";
  if (!Number.isFinite(part.x) || !Number.isFinite(part.y)) return "trim.errPlace";
  if (!String(part.material || "").trim()) return "trim.errMaterial";
  if (!(Number.isInteger(part.quantity) && part.quantity >= 1)) return "trim.errQuantity";
  return null;
}
