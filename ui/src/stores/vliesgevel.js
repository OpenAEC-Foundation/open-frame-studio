import { writable, derived, get } from "svelte/store";
import { _ } from "svelte-i18n";
import { invoke, isWeb } from "../lib/tauri.js";
import { widestGap } from "../lib/facade.js";
import { refreshProject, project, markDirty } from "./project.js";
import { currentKozijn } from "./kozijn.js";
import { forgetState, keepFacades, pushState } from "./history.js";
import { toast } from "./toast.js";

const NOTHING = { cells: [], line: null };

/** All vliesgevels in the current project. */
export const vliesgevels = writable([]);
const currentId = writable(null);
/** The vliesgevel in the editor, always as the project has it. */
export const currentVliesgevel = derived([vliesgevels, currentId], ([list, id]) => list.find((v) => v.id === id) ?? null);
/** What is chosen in the editor: cells ({ col, row }), or one line ({ axis, index }). */
export const facadeSelection = writable(NOTHING);
/** What the core finds outside the usual limits. */
export const facadeWarnings = writable([]);

project.subscribe(($project) => vliesgevels.set($project?.vliesgevels || []));

let warned = 0;
currentVliesgevel.subscribe(async (vg) => {
  const turn = ++warned;
  if (!vg) return facadeWarnings.set([]);
  try {
    const found = (await invoke("get_vliesgevel_geometry", { id: vg.id }))?.warnings ?? [];
    if (turn === warned) facadeWarnings.set(found);
  } catch (e) {
    console.error("Vliesgevel controleren mislukt:", e);
  }
});

// Another kozijn chosen or made: the editor shows that one.
let kozijnId = null;
currentKozijn.subscribe((k) => {
  if (k && k.id !== kozijnId) clearVliesgevelSelection();
  kozijnId = k?.id ?? null;
});

keepFacades({
  find: (id) => get(vliesgevels).find((v) => v.id === id),
  leave: clearVliesgevelSelection,
  async restore(earlier) {
    await invoke("restore_vliesgevel", { json: JSON.stringify(earlier) });
    await refreshProject();
    selectVliesgevel(earlier.id);
  },
});

export function loadVliesgevels() {
  return refreshProject();
}

export function clearVliesgevelSelection() {
  selectVliesgevel(null);
}

export function selectVliesgevel(id) {
  facadeSelection.set(NOTHING);
  currentId.set(id);
}

export async function createVliesgevel(template, width, height) {
  try {
    const vg = await invoke("create_vliesgevel_from_template", { template, width, height });
    // the UI preview has no core behind it and answers with nothing
    if (!vg && isWeb) return toast.warning(get(_)("alert.vliesgevelWebUnavailable"));
    await refreshProject();
    markDirty();
    selectVliesgevel(vg.id);
  } catch (e) {
    toast.error(String(e));
  }
}

export async function removeVliesgevel(id) {
  await invoke("remove_vliesgevel", { id });
  forgetState(id);
  await refreshProject();
  markDirty();
}

/**
 * Change the vliesgevel in the editor (see FacadeEdit in ofs-core). What does
 * not fit is refused by the core and told to the user. True when it is done.
 */
export async function editFacade(edit) {
  const before = get(currentVliesgevel);
  if (!before) return false;
  try {
    const after = await invoke("edit_vliesgevel", { id: before.id, edit });
    if (JSON.stringify(after) === JSON.stringify(before)) return true;
    // members came or went, so the numbers of what was chosen shifted
    if (["add", "remove", "divide"].includes(edit.op)) facadeSelection.set(NOTHING);
    pushState(before);
    await refreshProject();
    return true;
  } catch (e) {
    toast.error(String(e));
    return false;
  }
}

/** A new line in the middle of the chosen cell, or else of the widest bay. */
export function addLine(axis) {
  const vg = get(currentVliesgevel);
  if (!vg) return;
  const [cell] = get(facadeSelection).cells;
  return editFacade({ op: "add", axis, at: widestGap(vg, axis, axis === "mullion" ? cell?.col : cell?.row) });
}

export function removeLine() {
  const { line } = get(facadeSelection);
  if (line) return editFacade({ op: "remove", ...line });
}
