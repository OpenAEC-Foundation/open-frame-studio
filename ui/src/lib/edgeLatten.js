// The connection of a frame to the wall, per side: one carrier (a spouwlat, a
// rekje, a stelkozijn, what is already in the wall), a water-shedding line, a
// seal per plane, loose timber and parts. The core keeps the rules; this file
// keeps the choices the panel offers and the usual sizes.

export const SPONNINGEN = ["vlak", "kalksponning", "renovatie"];
export const CARRIER_KINDS = ["spouwlat", "rekje", "stelkozijn", "bestaande_lat", "bestaand_kozijn", "strook", "stalen_hoek"];
/** The carriers the maker saws: they have a timber, a finish and a joint. */
export const MADE_CARRIERS = ["spouwlat", "rekje", "stelkozijn", "strook"];
export const JOINTS = ["vlak_verlijmd", "nok_in_groef", "vlak_geschroefd", "los"];
export const FINISHES = ["gegrond", "ongegrond", "verduurzaamd"];
export const WATER_MATERIALS = ["dpc", "epdm", "pvc", "lood", "loodvervanger", "geen"];
export const FIXINGS = ["geniet", "gelijmd", "zelfklevend", "keder", "geklemd", "los"];
export const SEAL_TYPES = ["compriband", "kit", "pur", "tape", "geen"];
export const SEAL_PLANES = ["buiten", "midden", "binnen"];
export const FOLIE_TYPES = ["dampremmend", "dampopen", "vochtvariabel", "geen"];
export const LAT_KINDS = ["aftimmerlat", "stellat", "overig"];
export const PART_KINDS = ["waterslag", "raamdorpelsteen", "dorpelafdekker", "kopschot", "slabbe", "lood", "overig"];
export const LOOD_WIDTHS = [100, 150, 225, 300];
export const LOOD_PONDS = [15, 18];
export const DELIVERIES = ["fabriek", "los", "derden", "nvt"];
export const SUPPLY_CLASSES = ["drager", "folie", "afdichting", "ankers", "waterslag", "lood"];
export const BUILD_KINDS = ["nieuwbouw", "renovatie"];
export const INNER_LEAVES = ["steen", "beton", "hout", "bestaand"];
export const MAX_LATTEN = 6;
export const MAX_PARTS = 12;
/** A batten wider than this is a rekje. */
export const REKJE_FROM = 100;

const USUAL = {
  spouwlat: [100, 38],
  rekje: [140, 44],
  stelkozijn: [83, 39],
  bestaande_lat: [100, 27],
  bestaand_kozijn: [114, 67],
  strook: [79, 18],
  stalen_hoek: [60, 40],
};

// A side as an older project wrote it: battens in a list, or one `spouwlat`.
// The first spouwlat (or else the first batten) carries, as the core reads it.
function older(edge) {
  const latten = Array.isArray(edge?.latten) ? edge.latten : [];
  if (!latten.length) {
    return { carrier: edge?.spouwlat ? { kind: "spouwlat", ...edge.spouwlat } : null, overig: [] };
  }
  const isSpouwlat = (lat) => (lat.kind || "spouwlat") === "spouwlat";
  const at = Math.max(0, latten.findIndex(isSpouwlat));
  return {
    carrier: { ...latten[at], kind: isSpouwlat(latten[at]) ? "spouwlat" : "strook" },
    overig: latten.filter((_, index) => index !== at),
  };
}

/** What carries a side; also of a project from when a side had battens in a list. */
export function carrierOf(edge) {
  return edge?.carrier || older(edge).carrier;
}

/** The loose timber of a side beside its carrier. */
export function overigOf(edge) {
  return edge?.carrier || edge?.overig?.length ? edge.overig || [] : older(edge).overig;
}

/** How far the timber of a side stands out from the frame: the thickest part. */
export function outwardOf(edge) {
  const sizes = [carrierOf(edge), ...overigOf(edge)].map((part) => Number(part?.height) || 0);
  return Math.max(0, ...sizes);
}

/** A new carrier of `kind` with the sizes that are usual for it. */
export function defaultCarrier(kind = "spouwlat") {
  const [width, height] = USUAL[kind] || USUAL.spouwlat;
  return { kind, width, height, material: "vuren", finish: "gegrond", joint: "vlak_verlijmd", nailSpacingMm: 300, offsetMm: 0 };
}

/**
 * The carrier as another kind: its sizes stay when the maker already gave
 * them, a batten that grows past 100 mm is called what it is.
 */
export function asKind(carrier, kind) {
  return carrier ? { ...carrier, kind } : defaultCarrier(kind);
}

/** A spouwlat wider than 100 mm is a rekje; anything else keeps its name. */
export function nameForWidth(carrier) {
  return carrier?.kind === "spouwlat" && Number(carrier.width) > REKJE_FROM ? "rekje" : carrier?.kind;
}

/** A new loose batten of `kind`. */
export function defaultLat(kind = "overig") {
  const sizes = { aftimmerlat: [56, 12], stellat: [45, 18], overig: [45, 22] }[kind] || [45, 22];
  return { kind, width: sizes[0], height: sizes[1], material: "vuren", glued: true, nailSpacingMm: 300, offsetMm: 0 };
}

/** A new part of `kind`; lead comes in fixed widths and weights. */
export function defaultPart(kind = "overig") {
  return kind === "lood" ? { kind, widthMm: LOOD_WIDTHS[0], ponds: 18 } : { kind };
}

/**
 * A carrier or batten with the section of `profile`: its thickness is the
 * profile's width and its width into the wall the profile's depth, as the
 * library writes a batten. `null` takes the profile away and keeps the sizes.
 */
export function withProfile(part, profile) {
  if (!profile) {
    const { profile: _gone, ...plain } = part;
    return plain;
  }
  return {
    ...part,
    profile: { id: profile.id, name: profile.name },
    width: Number(profile.depth) || part.width,
    height: Number(profile.width) || part.height,
    material: profile.materialSubtype || part.material,
  };
}

/** The profiles that are battens: marked as spouwlat in the library or the editor. */
export function latProfiles(profiles) {
  return (profiles || []).filter((p) => (p.applicableAs || []).includes("spouwlat"));
}

const sized = (value, most) => Number.isFinite(value) && value > 0 && value <= most;

/** Why a loose batten cannot be made, as a translation key; `null` when it can. */
export function latProblem(lat) {
  if (!sized(lat.width, 600) || !sized(lat.height, 300)) return "edge.errSize";
  if (!String(lat.material || "").trim()) return "edge.errMaterial";
  return null;
}

/** Why a carrier cannot be made or pointed at; `null` when it can. */
export function carrierProblem(carrier) {
  if (!carrier) return null;
  if (!sized(carrier.width, 1000) || !sized(carrier.height, 400)) return "edge.errSize";
  if (MADE_CARRIERS.includes(carrier.kind) && !String(carrier.material || "").trim()) return "edge.errMaterial";
  return null;
}

/** The connection of one side, for copying to the other sides. */
export function copyOfSide(edge) {
  return JSON.parse(JSON.stringify(edge || {}));
}
