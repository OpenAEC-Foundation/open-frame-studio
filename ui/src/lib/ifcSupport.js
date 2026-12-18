/**
 * IFC export preflight — tells the user BEFORE the save dialog why a kozijn
 * cannot be exported, instead of a red toast after choosing a file name.
 *
 * Mirrors the structural rules of `validate_ifc_export`
 * (ofs-core/src/export/ifc.rs): the Rust side stays the authority (fail-closed,
 * no file is written on a refusal); this only front-runs the rules a user can
 * actually run into so the app can explain them or pick a workable LOD.
 */

import { get } from "svelte/store";
import { _ } from "svelte-i18n";

// Translated message; the Dutch text is the fallback when no locale is loaded
// (e.g. in the node tests).
function tr(key, fallback, values) {
  try {
    return get(_)(key, { default: fallback, values }) || fallback;
  } catch {
    return fallback;
  }
}

/** Structural reason a kozijn can never be exported to IFC (any LOD), or null. */
export function ifcStructuralBlocker(k) {
  if (!k) return null;
  if (k.layout) {
    return tr("ifc.freeLayout", "vrije indeling wordt nog niet naar IFC geëxporteerd — gebruik 'Terug naar raster' in de eigenschappen om dit kozijn te exporteren");
  }
  if (Array.isArray(k.extensions) && k.extensions.length) {
    return tr("ifc.extensions", "kozijnaanbouw (uitbreidingen) wordt nog niet naar IFC geëxporteerd");
  }
  return null;
}

/**
 * Preflight for one or more kozijnen.
 * @param {object[]} kozijnen
 * @param {string|number} lod requested LOD ("200" | "300")
 * @returns {{ ok: boolean, lod: string, downgraded: boolean, message: string|null }}
 */
export function ifcPreflight(kozijnen, lod) {
  const list = (kozijnen || []).filter(Boolean);
  const blocked = list
    .map((k) => ({ mark: k.mark || k.name || "?", reason: ifcStructuralBlocker(k) }))
    .filter((b) => b.reason);
  if (blocked.length) {
    const lines = blocked.map((b) => `${b.mark}: ${b.reason}`);
    return {
      ok: false,
      lod: String(lod),
      downgraded: false,
      message: tr("ifc.blocked", `IFC-export niet mogelijk — ${lines.join("; ")}.`, { lines: lines.join("; ") }),
    };
  }
  return {ok:true,lod:String(lod),downgraded:false,message:null};
}
