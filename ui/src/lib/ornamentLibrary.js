// The library of ornamental elements (#17): a small set to start with, which
// the user adds to. An entry is a motif (lines to carve) or an element (an
// ornamental part with its size and timber, and the carving on it, if any).
// The user's own entries are kept with the app's settings, so they are there
// in every project; a library can be saved to a file and read from one.

import { BUILTIN_MOTIFS, MAX_PATHS, builtinMotif, normalizeMotif } from "./carvingMotifs.js";
import { TRIM_KINDS, defaultTrimPart, trimPartProblem } from "./trimParts.js";

export const LIBRARY_VERSION = 1;
/** The most entries of the user's own, and the most points a kept motif has. */
export const MAX_ENTRIES = 40;
export const MAX_ENTRY_POINTS = 1500;

const TECHNIQUES = ["relief", "cut_out"];
const clean = (text, fallback) => String(text ?? "").trim().slice(0, 60) || fallback;
const newId = () => `own-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`;

const inTile = (points) => Array.isArray(points) && points.every((p) => Array.isArray(p) && p.length === 2 && p.every((v) => Number.isFinite(v) && v >= -0.001 && v <= 1.001));

/** A motif as the library keeps it: within its tile and not finer than needed. */
function keptMotif(source) {
  const paths = (source?.paths || []).filter((line) => Array.isArray(line) && line.length >= 2);
  if (!paths.length || paths.length > MAX_PATHS || !paths.every(inTile)) return null;
  const aspect = Number(source.aspect);
  if (!(aspect >= 0.05 && aspect <= 50)) return null;
  let lines = paths.map((line) => line.map(([x, y]) => [Math.min(1, Math.max(0, x)), Math.min(1, Math.max(0, y))]));
  const total = lines.reduce((sum, line) => sum + line.length, 0);
  if (total > MAX_ENTRY_POINTS) {
    const keep = Math.ceil(total / Math.max(1, MAX_ENTRY_POINTS - 2 * lines.length));
    lines = lines.map((line) => line.filter((_, i) => i === 0 || i === line.length - 1 || i % keep === 0));
  }
  return { paths: lines, aspect };
}

/** What a carving keeps besides its motif. */
function keptCarving(carving) {
  const motif = keptMotif(carving);
  if (!motif) return null;
  const depthMm = Number(carving.depthMm ?? 4), marginMm = Number(carving.marginMm ?? 8), repeat = Number(carving.repeat ?? 0), toolMm = Number(carving.toolMm ?? 3);
  if (!(depthMm > 0 && depthMm <= 60) || !(toolMm >= 0.5 && toolMm <= 60) || !(marginMm >= 0 && marginMm <= 200) || !(Number.isInteger(repeat) && repeat >= 0 && repeat <= 200)) return null;
  return { ...motif, name: clean(carving.name, ""), technique: TECHNIQUES.includes(carving.technique) ? carving.technique : "relief", depthMm, toolMm, marginMm, repeat };
}

/**
 * An entry as the library takes it, or `null` when it is not one: a motif
 * with lines, or an element whose part can be made. Unknown fields are left
 * out, so a file from elsewhere cannot bring anything else in.
 */
export function cleanEntry(entry) {
  if (!entry || typeof entry !== "object") return null;
  const id = typeof entry.id === "string" && /^[\w-]{1,80}$/.test(entry.id) ? entry.id : newId();
  if (entry.kind === "motif") {
    const motif = keptMotif(entry);
    return motif ? { kind: "motif", id, name: clean(entry.name, "Motief"), ...motif } : null;
  }
  if (entry.kind === "element") {
    const p = entry.part || {};
    if (!TRIM_KINDS.includes(p.kind)) return null;
    const part = {
      kind: p.kind, name: clean(p.name, ""), material: clean(p.material, "hout"),
      widthMm: Number(p.widthMm), heightMm: Number(p.heightMm), thicknessMm: Number(p.thicknessMm),
      quantity: Number.isInteger(p.quantity) && p.quantity >= 1 ? Math.min(p.quantity, 20) : 1,
      ...(inTile(p.outline) && p.outline.length >= 3 && p.outline.length <= 2000 ? { outline: p.outline.map((q) => [...q]) } : {}),
    };
    if (trimPartProblem({ ...part, x: 0, y: 0 })) return null;
    const carving = entry.carving ? keptCarving(entry.carving) : null;
    return { kind: "element", id, name: clean(entry.name, "Sierdeel"), part, ...(carving ? { carving } : {}) };
  }
  return null;
}

/** The library with `entry` added; a full library, or no entry, stays as it is. */
export function addEntry(library, entry) {
  const kept = cleanEntry(entry);
  const own = library || [];
  if (!kept || own.length >= MAX_ENTRIES) return own;
  const id = own.some((e) => e.id === kept.id) ? newId() : kept.id;
  return [...own, { ...kept, id }];
}

export const removeEntry = (library, id) => (library || []).filter((entry) => entry.id !== id);

/** A carving as a motif for the library. */
export function motifEntry(carving, name) {
  return cleanEntry({ kind: "motif", name: name || carving?.name, paths: carving?.paths, aspect: carving?.aspect });
}

/**
 * An ornamental part of `kozijn` as an element for the library, with the
 * first carving that is on it.
 */
export function elementEntry(kozijn, partIndex, name) {
  const part = kozijn?.trimParts?.[partIndex];
  if (!part) return null;
  const carving = (kozijn.carvings || []).find((c) => c.on === "trim" && c.index === partIndex);
  return cleanEntry({ kind: "element", name: name || part.name || undefined, part, carving });
}

/**
 * The elements to start with, sized for `frame`: built from the default parts
 * and the built-in motifs, so they suit the frame they are placed on.
 */
export function builtinElements(frame) {
  const make = (id, kind, motifId, carving = {}) => {
    const { x, y, ...part } = defaultTrimPart(kind, frame);
    const motif = motifId ? builtinMotif(motifId) : null;
    return {
      kind: "element", id: `builtin-${id}`, builtin: true, part,
      ...(motif ? { carving: { technique: "relief", depthMm: 4, marginMm: 12, repeat: 0, name: motifId, ...carving, paths: motif.paths, aspect: motif.aspect } } : {}),
    };
  };
  return [
    make("capLeafScroll", "cap", "leafScroll", { marginMm: 30 }),
    make("capDiamondCutOut", "cap", "diamond", { technique: "cut_out", depthMm: 28, marginMm: 30 }),
    make("apronWave", "apron", "wave", { marginMm: 30 }),
    make("consoles", "console", null),
    make("rosette", "rosette", null),
  ];
}

/** The built-in motifs as entries of the library. */
export const builtinMotifEntries = () =>
  BUILTIN_MOTIFS.map((motif) => ({ kind: "motif", id: `builtin-${motif.id}`, builtin: true, motifId: motif.id, paths: motif.paths, aspect: motif.aspect }));

/**
 * The parts and carvings of `kozijn` with an element placed on it: the part
 * where its kind belongs on this frame, in its own size, and its carving on
 * that part. A motif is not placed; it is picked when a carving is added.
 */
export function placeElement(kozijn, entry) {
  if (entry?.kind !== "element") return null;
  const at = defaultTrimPart(entry.part.kind, kozijn.frame);
  const { widthMm, heightMm } = entry.part;
  // keep what the default place means: above the frame, centred on it, or under it
  const centred = at.x + at.widthMm / 2 === kozijn.frame.outerWidth / 2;
  const part = {
    ...entry.part,
    x: Math.round(centred ? kozijn.frame.outerWidth / 2 - widthMm / 2 : at.x),
    y: Math.round(at.y < 0 ? -heightMm : at.y),
  };
  const trimParts = [...(kozijn.trimParts || []), part];
  const carvings = [...(kozijn.carvings || [])];
  if (entry.carving) carvings.push({ on: "trim", index: trimParts.length - 1, ...entry.carving });
  return { trimParts, carvings };
}

/** The user's library as the text of a file. */
export function serializeLibrary(library) {
  return JSON.stringify({ format: "ofs-ornament-library", version: LIBRARY_VERSION, entries: (library || []).map(cleanEntry).filter(Boolean) }, null, 1);
}

/**
 * The entries of a library file that the library takes. Throws when the text
 * is not such a file; entries that are not entries are left out.
 */
export function parseLibrary(text) {
  let data;
  try {
    data = JSON.parse(text);
  } catch {
    throw new Error("not-json");
  }
  if (data?.format !== "ofs-ornament-library" || !Array.isArray(data.entries)) throw new Error("not-a-library");
  return data.entries.map(cleanEntry).filter(Boolean).slice(0, MAX_ENTRIES);
}

/** The library with the entries of a file added, as far as there is room; ids stay unique. */
export function mergeLibrary(library, entries) {
  return (entries || []).reduce((own, entry) => addEntry(own, { ...entry, id: undefined }), library || []);
}

// re-exported for the panel: a drawing read from a file becomes an entry through this
export { normalizeMotif };
