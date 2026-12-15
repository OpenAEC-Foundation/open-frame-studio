// The section of a connection, generated from the model: the member of the
// frame, its carrier and other timber, the water layer, the foils, the seal
// in each plane and the wall as far as it is known. Nothing is drawn by hand;
// the numbers of the legend are the lines of the lists.
//
// Local coordinates are those of a profile: x from the wall side of the
// member (0) to the daylight side, y from the outside face (0) to the inside
// face (the depth). A side is turned the way it is built: a left jamb has its
// wall on the left, a right jamb on the right, a head has the wall above it
// and a sill below it. In the plan sections outside is up, in the vertical
// ones it is left.

export const SIDE_NAMES = ["left", "right", "top", "bottom"];

const mm = (v) => Math.round(v * 100) / 100 || 0;
const num = (v, fallback = 0) => (Number.isFinite(Number(v)) ? Number(v) : fallback);

/** Where a point of the local section stands on the sheet. */
export function turn(side, [x, y]) {
  switch (side) {
    case 0: return [x, y];
    case 1: return [-x, y];
    case 2: return [y, x];
    default: return [y, -x];
  }
}

const rect = (x0, y0, x1, y1) => [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];

/** The member's section: the profile's outline, or a plain block of its size. */
export function memberOutline(kozijn, side, profiles = []) {
  const frame = kozijn.frame || {};
  const ref = [frame.leftProfile, frame.rightProfile, frame.topProfile, frame.bottomProfile ?? frame.sillProfile][side] || frame.profile;
  const found = ref && profiles.find((p) => p.id === ref.id);
  if (found?.crossSection?.length > 2) return { points: found.crossSection.map(([x, y]) => [x, y]), name: found.name };
  const w = num(found?.width, num(frame.frameWidth, 67)), d = num(found?.depth, num(frame.frameDepth, 114));
  return { points: rect(0, 0, w, d), name: ref?.name || null };
}

const DELIVERY = { fabriek: "fabriek", los: "los", derden: "derden", nvt: "nvt" };

/**
 * The drawing of one side as shapes and a legend.
 * shape: { kind, n, line, points, dash } — `line` is an open line, otherwise a
 * closed outline; `n` the number in the legend, or null.
 */
export function aansluitDoorsnede(kozijn, side, { profiles = [], edge = kozijn.frame?.edges?.[side], carrier, overig } = {}) {
  const frame = kozijn.frame || {};
  const { wall = {}, supply = {} } = frame.aansluiting || {};
  const member = memberOutline(kozijn, side, profiles);
  const xs = member.points.map((p) => p[0]), ys = member.points.map((p) => p[1]);
  const W = Math.max(...xs), D = Math.max(...ys);
  const shapes = [], legend = [], notes = [];
  const push = (shape) => shapes.push({ n: null, line: false, dash: null, ...shape });
  const number = (entry) => { legend.push({ n: legend.length + 1, ...entry }); return legend.length; };
  const who = (cls) => DELIVERY[supply[cls]] || "derden";

  const c = carrier === undefined ? edge?.carrier : carrier;
  const loose = overig === undefined ? edge?.overig || [] : overig;
  const made = c && !["bestaande_lat", "bestaand_kozijn", "stalen_hoek"].includes(c.kind);
  const t = num(c?.height);
  const gap = Math.max(0, num(edge?.stelruimteMm, 5));
  // the opening face of the wall: beyond the carrier, and the setting room
  const reveal = -(t + gap);

  // ── the wall, as far as it is known ──
  const outer = num(wall.outerLeafMm), cavity = num(wall.cavityMm), insulation = num(wall.insulationMm), inner = num(wall.innerLeafMm);
  const negge = num(wall.neggeMm);
  const reach = 70;
  if (outer || cavity || inner) {
    if (outer) push({ kind: "outerLeaf", n: number({ kind: "outerLeaf", detail: `${outer} mm` }), points: rect(reveal - reach, -negge, reveal, -negge + outer) });
    const innerAt = -negge + outer + cavity;
    if (insulation && cavity) {
      push({ kind: "insulation", n: number({ kind: "insulation", detail: `${insulation} mm` }), points: rect(reveal - reach, innerAt - Math.min(insulation, cavity), reveal, innerAt) });
    }
    if (inner) push({ kind: "innerLeaf", n: number({ kind: "innerLeaf", detail: `${inner} mm` }), points: rect(reveal - reach, innerAt, reveal, innerAt + inner) });
    if (!wall.neggeMm && outer) notes.push("negge");
  } else {
    notes.push("noWall");
  }

  // ── the member ──
  push({ kind: "frame", n: number({ kind: "frame", detail: member.name || `${W}×${D}` }), points: member.points });

  // ── the carrier and the other timber ──
  if (c) {
    const width = num(c.width), off = num(c.offsetMm);
    const label = c.profile?.name || null;
    const detail = `${t} × ${width}${c.material ? ` ${c.material}` : ""}${label ? `, ${label}` : ""}`;
    if (made) {
      push({ kind: "carrier", n: number({ kind: "carrier." + c.kind, detail, delivery: who("drager") }), points: rect(-t, off, 0, off + width) });
    } else {
      push({ kind: "existing", n: number({ kind: "carrier." + c.kind, detail, delivery: "derden" }), points: rect(-t, off, 0, off + width), dash: "3 2" });
    }
  }
  loose.forEach((lat) => {
    const w = num(lat.width), h = num(lat.height), off = num(lat.offsetMm);
    push({
      kind: "lat",
      n: number({ kind: "lat." + (lat.kind || "overig"), detail: `${h} × ${w}${lat.material ? ` ${lat.material}` : ""}`, delivery: who("drager") }),
      points: rect(-t - h, off, -t, off + w),
    });
  });
  const base = -t - loose.reduce((most, lat) => Math.max(most, num(lat.height)), 0);

  // ── the seal in each plane of the joint ──
  const seals = edge?.seals || {};
  const planes = { buiten: [0, Math.min(12, D / 4)], midden: [D / 2 - 6, D / 2 + 6], binnen: [Math.max(0, D - Math.min(12, D / 4)), D] };
  for (const plane of ["buiten", "midden", "binnen"]) {
    const type = seals[plane];
    if (!type || type === "geen") continue;
    push({ kind: "seal", n: number({ kind: "seal." + type, detail: plane, delivery: who("afdichting") }), points: rect(base - gap, planes[plane][0], base, planes[plane][1]) });
  }

  // ── the water layer: along the face of the carrier, over its width ──
  const water = edge?.water;
  if (water && water.material && water.material !== "geen") {
    const along = c ? Math.min(num(water.widthMm, 150), num(c.width) || num(water.widthMm, 150)) : num(water.widthMm, 150);
    const start = c ? num(c.offsetMm) : 0;
    push({
      kind: "water", line: true,
      n: number({ kind: "water." + water.material, detail: `${num(water.widthMm, 150)} mm, ${water.fixing || "geniet"}`, delivery: water.material === "lood" ? who("lood") : who("folie") }),
      points: [[-t - 1.5, start + along], [-t - 1.5, start], [-0.5, start]],
    });
  }

  // ── the foils across the joint, on the inside and the outside plane ──
  const folies = [["folieBuiten", -2, "buiten"], ["folieBinnen", D + 2, "binnen"]];
  for (const [key, y, place] of folies) {
    const type = edge?.[key];
    if (!type || type === "geen") continue;
    push({
      kind: "folie", line: true,
      dash: type === "dampopen" ? "5 2" : type === "vochtvariabel" ? "1.5 2" : null,
      n: number({ kind: "folie." + type, detail: place, delivery: who("folie") }),
      points: [[reveal - 25, y], [0, y]],
    });
  }

  // ── what is put on the sheet ──
  const placed = shapes.map((shape) => ({ ...shape, points: shape.points.map((p) => turn(side, p).map(mm)) }));
  const all = placed.flatMap((shape) => shape.points);
  const box = {
    x0: Math.min(...all.map((p) => p[0])) - 12, y0: Math.min(...all.map((p) => p[1])) - 12,
    x1: Math.max(...all.map((p) => p[0])) + 12, y1: Math.max(...all.map((p) => p[1])) + 12,
  };
  return {
    side, name: SIDE_NAMES[side], shapes: placed, legend, notes,
    orientation: side < 2 ? "plan" : "vertical",
    box: { ...box, width: box.x1 - box.x0, height: box.y1 - box.y0 },
  };
}
