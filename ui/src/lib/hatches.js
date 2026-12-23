// The hatch of each material in a section, as the detail model in Revit
// draws it (hatches.json): a background colour and families of parallel
// lines. The core reads the same table for the PDF (ofs-core/src/hatch.rs).
import table from "./hatches.json" with { type: "json" };

const rgb = ([r, g, b]) => `rgb(${r},${g},${b})`;

/** The wood, plastic or metal a frame is made of, as a hatch key. */
export function frameHatchKey(material) {
  if (material === "pvc") return "kunststof";
  if (material === "aluminum") return "aluminium";
  if (material === "wood_aluminum") return "naaldhout";
  const wood = typeof material === "object" && material ? material.wood : null;
  return table.wood[String(wood || "").toLowerCase()] || "loofhout";
}

/**
 * The hatch of a part of a section: by what the part is (`kind`, as the core
 * and the editor name it) and what the frame is made of. `null` where the
 * part has no material of its own (an existing wall, a cavity, a line).
 */
export function hatchOf(kind, material) {
  const base = String(kind || "").split(".")[0];
  const key = table.timberKinds.includes(base) ? frameHatchKey(material) : table.kinds[base];
  const hatch = key && table.hatches[key];
  if (!hatch) return null;
  // adjoining timber is told apart by its direction, as in the detail model
  const turned = table.turnedKinds.includes(base);
  return {
    key: key + (turned ? "-t" : ""),
    label: hatch.label,
    background: rgb(hatch.background),
    color: rgb(hatch.color),
    lines: hatch.lines.map((line) => ({ ...line, angle: turned ? (line.angle + 90) % 180 : line.angle })),
  };
}

/** The id of the pattern of line family `i` of a hatch. */
export const patternId = (hatch, i) => `arcering-${hatch.key}-${i}`;

/**
 * The SVG patterns of `hatches`, for a drawing in mm: one per family of
 * lines. `scale` is the scale of the drawing the spacing is meant for.
 */
export function patternDefs(hatches, scale = table.paperScale) {
  const seen = new Set();
  const out = [];
  for (const hatch of hatches) {
    if (!hatch || seen.has(hatch.key)) continue;
    seen.add(hatch.key);
    hatch.lines.forEach((line, i) => {
      const step = line.spacing * scale;
      const [on, off] = (line.dash || [0, 0]).map((v) => v * scale);
      const width = line.dash ? on + off : step;
      const shift = (line.offset || 0) * scale;
      out.push(
        `<pattern id="${patternId(hatch, i)}" patternUnits="userSpaceOnUse" width="${width}" height="${step}" patternTransform="rotate(${-line.angle}) translate(0 ${shift})">` +
        `<line x1="0" y1="${step / 2}" x2="${line.dash ? on : width}" y2="${step / 2}" stroke="${hatch.color}" stroke-width="${0.13 * scale}"/></pattern>`,
      );
    });
  }
  return out.join("");
}

/** Every material in the table, for a legend. */
export const hatchTable = () => Object.entries(table.hatches).map(([key, h]) => ({ key, label: h.label, revit: h.revit }));
