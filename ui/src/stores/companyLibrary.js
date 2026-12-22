// The shared company library of this computer: where it is, and one round of
// synchronising the lists the app keeps here.
import { get, writable } from "svelte/store";
import { invoke, isTauri } from "../lib/tauri.js";
import { getSetting, saveSetting } from "../lib/settings.js";
import { mark, mergeLibrary, parseLibrary, syncLibrary } from "../lib/companyLibrary.js";
import { reloadOrnaments } from "./ornamentLibrary.js";

const STORED = { profileSets: "ofs.profileSets", finishes: "ofs.finishes", edgeSets: "ofs.edgeSets.v1", articles: "ofs.inkoop.v1" };

export const libraryState = writable({ busy: false, conflicts: [], taken: 0, given: 0, error: "", time: null });

function readLocal() {
  const local = { ornaments: getSetting("ornament_library") ?? [], prices: getSetting("price_table") ?? null };
  for (const [kind, key] of Object.entries(STORED)) {
    const list = JSON.parse(localStorage.getItem(key) || "[]");
    if (!Array.isArray(list)) throw new Error("Lokale lijst onleesbaar: " + key);
    local[kind] = list;
  }
  return local;
}

async function writeLocal(local, before) {
  for (const [kind, key] of Object.entries(STORED))
    if (mark(local[kind]) !== mark(before[kind])) localStorage.setItem(key, JSON.stringify(local[kind]));
  if (mark(local.prices) !== mark(before.prices)) await saveSetting("price_table", local.prices);
  if (mark(local.ornaments) !== mark(before.ornaments)) {
    await saveSetting("ornament_library", local.ornaments);
    reloadOrnaments();
  }
}

async function round(io, choices, readOnly) {
  if (get(libraryState).busy) return;
  libraryState.update((s) => ({ ...s, busy: true, error: "" }));
  try {
    for (let attempt = 0; ; attempt++) {
      const before = readLocal();
      const merged = await syncLibrary(io, { local: before, base: getSetting("library_base") ?? {}, choices, readOnly });
      // an entry made while the file was read counts in the next round
      if (mark(readLocal()) !== mark(before) && attempt < 3) continue;
      await writeLocal(merged.local, before);
      await saveSetting("library_base", merged.base);
      libraryState.set({ busy: false, conflicts: merged.conflicts, taken: merged.taken, given: merged.given, error: "", time: new Date() });
      return merged;
    }
  } catch (error) {
    libraryState.update((s) => ({ ...s, busy: false, error: String(error?.message ?? error) }));
  }
}

export const libraryPath = () => getSetting("library_path") ?? "";

export async function setLibraryPath(path) {
  if (path === libraryPath()) return;
  // another file has another history: nothing was shared with it before
  await saveSetting("library_base", {});
  await saveSetting("library_path", path);
  libraryState.set({ busy: false, conflicts: [], taken: 0, given: 0, error: "", time: null });
}

export function syncCompanyLibrary(choices = {}) {
  const path = libraryPath();
  if (!isTauri || !path) return Promise.resolve();
  return round({
    read: () => invoke("read_company_library", { path }),
    write: (json, expected) => invoke("write_company_library", { path, json, expected }),
  }, choices, getSetting("library_read_only") === true);
}

/** Without a shared folder (browser): merges a file and gives the result back. */
export async function mergeLibraryFile(text) {
  let result = text;
  if (text) parseLibrary(text);
  await round({ read: async () => result, write: async (json) => { result = json; } }, {}, false);
  if (get(libraryState).error) return null;
  return result ?? JSON.stringify(mergeLibrary({ local: readLocal(), base: {}, remote: null }).file);
}
