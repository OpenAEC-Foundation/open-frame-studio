// The battens on the sides of a frame: a spouwlat, a stellat, more than one
// per side. A batten is plain (a width into the wall and a thickness out from
// the frame) or has the section of a profile drawn in the profile editor.

export const LAT_KINDS = ["spouwlat", "stellat", "overig"];
export const MAX_LATTEN = 6;
export const FOLIE_TYPES = ["dampremmend", "dampopen", "geen"];
export const SEAL_TYPES = ["compriband", "kit", "geen"];

/** The battens of a side, also of a project from when a side had one `spouwlat`. */
export function lattenOf(edge) {
  if (Array.isArray(edge?.latten) && edge.latten.length) return edge.latten;
  if (edge?.spouwlat) return [{ kind: "spouwlat", glued: true, nailSpacingMm: 300, offsetMm: 0, ...edge.spouwlat }];
  return [];
}

/** How far the battens of a side stand out from the frame: the thickest one. */
export function outwardOf(edge) {
  return lattenOf(edge).reduce((most, lat) => Math.max(most, Number(lat.height) || 0), 0);
}

/** A new batten of `kind` with the sizes that are usual for it. */
export function defaultLat(kind = "spouwlat") {
  const sizes = { spouwlat: [100, 27], stellat: [45, 18], overig: [45, 22] }[kind] || [45, 22];
  return { kind, width: sizes[0], height: sizes[1], material: "vuren", glued: true, nailSpacingMm: 300, offsetMm: 0 };
}

/**
 * A batten with the section of `profile`: its thickness is the profile's
 * width and its width into the wall the profile's depth, as the library
 * writes a batten. `null` takes the profile away and keeps the sizes.
 */
export function withProfile(lat, profile) {
  if (!profile) {
    const { profile: _gone, ...plain } = lat;
    return plain;
  }
  return {
    ...lat,
    profile: { id: profile.id, name: profile.name },
    width: Number(profile.depth) || lat.width,
    height: Number(profile.width) || lat.height,
    material: profile.materialSubtype || lat.material,
  };
}

/** The profiles that are battens: marked as spouwlat in the library or the editor. */
export function latProfiles(profiles) {
  return (profiles || []).filter((p) => (p.applicableAs || []).includes("spouwlat"));
}

/** Why a batten cannot be made, as a translation key; `null` when it can. */
export function latProblem(lat) {
  const sized = (value, most) => Number.isFinite(value) && value > 0 && value <= most;
  if (!sized(lat.width, 600) || !sized(lat.height, 300)) return "edge.errSize";
  if (!String(lat.material || "").trim()) return "edge.errMaterial";
  return null;
}
