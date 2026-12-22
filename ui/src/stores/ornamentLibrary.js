// The user's own ornamental elements and motifs (#17), kept with the app's
// settings so they are there in every project.
import { writable, get } from "svelte/store";
import { _ } from "svelte-i18n";
import { getSetting, saveSetting } from "../lib/settings.js";
import { toast } from "./toast.js";
import { addEntry, cleanEntry, mergeLibrary, removeEntry } from "../lib/ornamentLibrary.js";

const KEY = "ornament_library";

function stored() {
  const kept = getSetting(KEY);
  return Array.isArray(kept) ? kept.map(cleanEntry).filter(Boolean) : [];
}

export const ornamentLibrary = writable(stored());

async function keep(next) {
  ornamentLibrary.set(next);
  if (!(await saveSetting(KEY, next))) toast.warning(get(_)("library.notKept"));
}

/** Reads the library again after the settings came from elsewhere. */
export const reloadOrnaments = () => ornamentLibrary.set(stored());
if (typeof window !== "undefined") window.addEventListener("ofs-workspace-settings-loaded", reloadOrnaments);

/** Adds an entry; returns whether the library took it (it is full, or the entry is none). */
export async function keepEntry(entry) {
  const before = get(ornamentLibrary);
  const next = addEntry(before, entry);
  if (next === before) return false;
  await keep(next);
  return true;
}

export const dropEntry = (id) => keep(removeEntry(get(ornamentLibrary), id));

/** Adds the entries of a library file; returns how many were taken. */
export async function keepEntries(entries) {
  const before = get(ornamentLibrary);
  const next = mergeLibrary(before, entries);
  if (next.length !== before.length) await keep(next);
  return next.length - before.length;
}
