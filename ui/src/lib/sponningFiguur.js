// Sponningfiguren: a timber member as the workshop composes it — a figure on
// the daylight side, a figure on the wall side, and a thickness between them.
//
// A figure is a line across the depth of the member: points { y, d, r } with
// y from the outside face (0) to the inside face (the depth), d how much
// timber is taken away there, and r the radius of that corner. Two points at
// the same y make a step, two at different y and d a slope. A template
// writes such a line from a few sizes; "vrij" keeps the points as typed.
//
// The section this gives is the one the rest of the program reads: x from
// the wall side (0) to the daylight side (the thickness), y across the depth.

const mm = (value) => Math.round(value * 100) / 100 || 0;
const num = (value, fallback) => (Number.isFinite(Number(value)) ? Number(value) : fallback);
const P = (y, d, r = 0) => ({ y, d, r });

/** A rebate of `diep` over `breed`, from the inside or the outside face. */
function rebate(D, { kant, diep, breed, r }) {
  const b = Math.min(breed, D);
  return kant === "buiten"
    ? [P(0, diep), P(b, diep, r), P(b, 0), P(D, 0)]
    : [P(0, 0), P(D - b, 0), P(D - b, diep, r), P(D, diep)];
}

/** `points` with a groove cut into the flat run that holds [from, to]. */
function withGroove(points, from, to, groove) {
  const at = points.findIndex((p, i) => i + 1 < points.length
    && p.y <= from && points[i + 1].y >= to && p.d === points[i + 1].d);
  if (at < 0 || !(to > from)) return points;
  const base = points[at].d;
  return [...points.slice(0, at + 1), ...groove(base), ...points.slice(at + 1)];
}

const DAG = {
  vlak: { params: {}, build: (D) => [P(0, 0), P(D, 0)] },
  // one rebate for sash, door or glass: BI 17x51, BU 17x67
  sponning: {
    params: { kant: "binnen", diep: 17, breed: 51, r: 2 },
    build: rebate,
  },
  // a fore-rebate and the rebate behind it: two steps from one face
  dubbel: {
    params: { kant: "binnen", diep: 17, breed: 57, diep2: 29, breed2: 35, r: 2 },
    build: (D, { kant, diep, breed, diep2, breed2, r }) => {
      const b = Math.min(breed, D), b2 = Math.min(breed2, b);
      return kant === "buiten"
        ? [P(0, diep2), P(b2, diep2, r), P(b2, diep), P(b, diep, r), P(b, 0), P(D, 0)]
        : [P(0, 0), P(D - b, 0), P(D - b, diep, r), P(D - b2, diep), P(D - b2, diep2, r), P(D, diep2)];
    },
  },
  // head: a rebate, and a waterhol near the outside face with a sloped flank
  bovendorpel: {
    params: { kant: "binnen", diep: 17, breed: 51, r: 2, holUit: 5, holFlank: 4, holDiep: 6, holBodem: 10 },
    build: (D, p) => {
      const from = p.holUit, to = p.holUit + p.holFlank + p.holBodem;
      return withGroove(rebate(D, p), from, to, (base) => [
        P(from, base), P(from + p.holFlank, base + p.holDiep), P(to, base + p.holDiep, 1), P(to, base),
      ]);
    },
  },
  // sill: the top falls to the outside, an upstand, a flat part inside
  onderdorpel: {
    params: { diep: 17, breed: 45, afschot: 10, r: 2 },
    build: (D, { diep, breed, afschot, r }) => {
      const at = Math.max(0, D - Math.min(breed, D));
      const fall = Math.tan((afschot * Math.PI) / 180) * at;
      return [P(0, diep + fall), P(at, diep, r), P(at, 0), P(D, 0)];
    },
  },
};

const MUUR = {
  vlak: { params: {}, build: (D) => [P(0, 0), P(D, 0)] },
  // a recess in the middle, both edges full: takes plaster, and the carrier
  kalksponning: {
    params: { diep: 10, randVoor: 20, randAchter: 20 },
    build: (D, { diep, randVoor, randAchter }) =>
      [P(0, 0), P(randVoor, 0), P(randVoor, diep), P(D - randAchter, diep), P(D - randAchter, 0), P(D, 0)],
  },
  // one step: a lip stays at the front (or the back) for the old opening
  renovatie: {
    params: { kant: "voor", diep: 13, lip: 30 },
    build: (D, { kant, diep, lip }) => (kant === "achter"
      ? [P(0, diep), P(D - lip, diep), P(D - lip, 0), P(D, 0)]
      : [P(0, 0), P(lip, 0), P(lip, diep), P(D, diep)]),
  },
  // a groove, measured from the front or from the back
  groef: {
    params: { kant: "voor", diep: 10, breed: 15, uit: 24 },
    build: (D, { kant, diep, breed, uit }) => {
      const from = kant === "achter" ? D - uit - breed : uit;
      return [P(0, 0), P(from, 0), P(from, diep), P(from + breed, diep), P(from + breed, 0), P(D, 0)];
    },
  },
  tweeGroeven: {
    params: { diep: 5, breed: 15, voor: 24, achter: 18 },
    build: (D, { diep, breed, voor, achter }) => {
      const back = D - achter - breed;
      return [P(0, 0), P(voor, 0), P(voor, diep), P(voor + breed, diep), P(voor + breed, 0),
        P(back, 0), P(back, diep), P(back + breed, diep), P(back + breed, 0), P(D, 0)];
    },
  },
  // a sloped cut that takes the waterslag, then a recess
  waterslag: {
    params: { uit: 14, schuinDiep: 14, schuinOver: 8, lang: 45 },
    build: (D, { uit, schuinDiep, schuinOver, lang }) => {
      const foot = uit + schuinOver, end = Math.min(D, foot + lang);
      return [P(0, 0), P(uit, 0), P(foot, schuinDiep), P(end, schuinDiep), P(end, 0), P(D, 0)];
    },
  },
  sponningAchter: {
    params: { diep: 15, breed: 27 },
    build: (D, p) => rebate(D, { kant: "binnen", r: 0, ...p }),
  },
};

export const TEMPLATES = { dag: DAG, muur: MUUR };
export const DAG_TEMPLATES = [...Object.keys(DAG), "vrij"];
export const MUUR_TEMPLATES = [...Object.keys(MUUR), "vrij"];

/** The usual sizes of a template, for a new figure. */
export function defaultFigure(side, template = "vlak") {
  const known = TEMPLATES[side]?.[template];
  return known ? { template, params: { ...known.params } } : { template: "vlak", params: {} };
}

/** The three members of a frame as the standard sheets draw them. */
export const MEMBER_PRESETS = {
  stijl: { dag: defaultFigure("dag", "sponning"), muur: defaultFigure("muur", "vlak") },
  bovendorpel: { dag: defaultFigure("dag", "bovendorpel"), muur: defaultFigure("muur", "vlak") },
  onderdorpel: { dag: defaultFigure("dag", "onderdorpel"), muur: defaultFigure("muur", "vlak") },
};

function tidy(points, depth, most) {
  const clean = (points || [])
    .map((p) => ({ y: mm(Math.min(depth, Math.max(0, num(p.y, 0)))), d: mm(Math.min(most, Math.max(0, num(p.d, 0)))), r: Math.max(0, num(p.r, 0)) }))
    .sort((a, b) => a.y - b.y);
  // the line runs from the outside face to the inside face
  if (!clean.length) return [P(0, 0), P(depth, 0)];
  if (clean[0].y > 0) clean.unshift(P(0, clean[0].d));
  if (clean[clean.length - 1].y < depth) clean.push(P(depth, clean[clean.length - 1].d));
  // a point that repeats its neighbour says nothing
  return clean.filter((p, i) => i === 0 || p.y !== clean[i - 1].y || p.d !== clean[i - 1].d);
}

/**
 * The line of a figure across a member `depth` deep, as points { y, d, r }.
 * `most` is the most timber it may take away (the thickness of the member).
 */
export function figurePoints(side, figure, depth, most = Infinity) {
  const known = TEMPLATES[side]?.[figure?.template];
  const raw = known
    ? known.build(depth, { ...known.params, ...numbers(figure.params, known.params) })
    : figure?.points;
  return tidy(raw, depth, most);
}

// Sizes as numbers; the choice of a face stays a word.
function numbers(given = {}, usual = {}) {
  const out = {};
  for (const key of Object.keys(usual)) {
    if (!(key in given)) continue;
    out[key] = typeof usual[key] === "number" ? Math.max(0, num(given[key], usual[key])) : given[key];
  }
  return out;
}

/** A figure as free points, to go on by hand from what a template gave. */
export function asFree(side, figure, depth) {
  return { template: "vrij", points: figurePoints(side, figure, depth) };
}

/**
 * The section of a member: `width` thick between the wall side (x = 0) and
 * the daylight side, `depth` deep, as vertices { x, y, radius } going round
 * once. The four outer corners take `corner` unless a figure says otherwise.
 */
export function composeMember({ width, depth, dag, muur, corner = 3 }) {
  const W = Math.max(1, num(width, 67)), D = Math.max(1, num(depth, 114));
  // the two figures may not meet: each takes at most what the other leaves
  const wall = figurePoints("muur", muur || defaultFigure("muur"), D, W - 1);
  const leftAt = (y) => depthAt(wall, y);
  const day = figurePoints("dag", dag || defaultFigure("dag"), D, W - 1)
    .map((p) => ({ ...p, d: Math.min(p.d, Math.max(0, W - 1 - leftAt(p.y))) }));
  const outer = (points) => points.map((p, i) => ({ ...p, r: p.r || (i === 0 || i === points.length - 1 ? corner : 0) }));
  const ring = [
    ...outer(wall).map((p) => ({ x: mm(p.d), y: p.y, radius: p.r })),
    ...outer(day).reverse().map((p) => ({ x: mm(W - p.d), y: p.y, radius: p.r })),
  ];
  return ring.filter((v, i) => {
    const prev = ring[(i - 1 + ring.length) % ring.length];
    return v.x !== prev.x || v.y !== prev.y;
  });
}

/** How much a figure takes away at `y` (the deepest where it steps). */
function depthAt(points, y) {
  let most = 0;
  for (let i = 0; i + 1 < points.length; i += 1) {
    const a = points[i], b = points[i + 1];
    if (y < a.y || y > b.y) continue;
    const t = b.y === a.y ? 0 : (y - a.y) / (b.y - a.y);
    most = Math.max(most, a.d + (b.d - a.d) * t, b.y === a.y ? Math.max(a.d, b.d) : 0);
  }
  return most;
}

/**
 * The outline with its rounded corners drawn: each vertex with a radius
 * becomes a true arc between the two edges it joins, as points [x, y]. A
 * radius that does not fit takes what the shorter edge allows.
 */
export function roundedOutline(vertices) {
  const n = vertices.length;
  if (n < 3) return vertices.map((v) => [v.x, v.y]);
  const out = [];
  for (let i = 0; i < n; i += 1) {
    const prev = vertices[(i - 1 + n) % n], at = vertices[i], next = vertices[(i + 1) % n];
    const ax = prev.x - at.x, ay = prev.y - at.y, bx = next.x - at.x, by = next.y - at.y;
    const la = Math.hypot(ax, ay), lb = Math.hypot(bx, by);
    const want = Math.max(0, num(at.radius, 0));
    const turn = la && lb ? Math.acos(Math.max(-1, Math.min(1, (ax * bx + ay * by) / (la * lb)))) : Math.PI;
    if (!want || !la || !lb || turn > Math.PI - 1e-6 || turn < 1e-6) {
      out.push([at.x, at.y]);
      continue;
    }
    // the arc touches both edges at `reach` from the corner
    const reach = Math.min(want / Math.tan(turn / 2), la / 2, lb / 2);
    const radius = reach * Math.tan(turn / 2);
    const ua = [ax / la, ay / la], ub = [bx / lb, by / lb];
    const start = [at.x + ua[0] * reach, at.y + ua[1] * reach], end = [at.x + ub[0] * reach, at.y + ub[1] * reach];
    const bis = [ua[0] + ub[0], ua[1] + ub[1]], lbis = Math.hypot(bis[0], bis[1]);
    const away = radius / Math.sin(turn / 2);
    const centre = [at.x + (bis[0] / lbis) * away, at.y + (bis[1] / lbis) * away];
    const a0 = Math.atan2(start[1] - centre[1], start[0] - centre[0]);
    let sweep = Math.atan2(end[1] - centre[1], end[0] - centre[0]) - a0;
    while (sweep > Math.PI) sweep -= 2 * Math.PI;
    while (sweep < -Math.PI) sweep += 2 * Math.PI;
    const parts = Math.max(2, Math.min(24, Math.ceil((Math.abs(sweep) * radius) / 0.6)));
    for (let k = 0; k <= parts; k += 1) {
      const a = a0 + (sweep * k) / parts;
      out.push([mm(centre[0] + Math.cos(a) * radius), mm(centre[1] + Math.sin(a) * radius)]);
    }
  }
  return out;
}

/** What a daylight figure says about the rebate the frame reads from a profile. */
export function rebateOf(figure) {
  const p = figure?.params || {};
  if (!["sponning", "dubbel", "bovendorpel"].includes(figure?.template)) return null;
  const usual = DAG[figure.template].params;
  const kant = p.kant || usual.kant;
  return {
    width: num(p.breed, usual.breed),
    depth: num(p.diep, usual.diep),
    position: kant === "buiten" ? "buiten" : "binnen",
    sponningType: kant === "buiten" ? "buitensponning" : "binnensponning",
  };
}
