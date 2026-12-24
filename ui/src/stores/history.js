/**
 * Undo/redo history for kozijnen and vliesgevels, in the order they were made.
 *
 * Stores a snapshot of the state before each mutation.
 * Ctrl+Z = undo, Ctrl+Y / Ctrl+Shift+Z = redo.
 */
import { writable, get } from "svelte/store";
import { currentKozijn, currentGeometry } from "./kozijn.js";
import { invoke } from "../lib/tauri.js";
import { refreshProject, markDirty } from "./project.js";

const MAX_HISTORY = 50;

// Internal state
let undoStack = [];
let redoStack = [];

// How to find and put back a vliesgevel; set by stores/vliesgevel.js, which
// this module cannot import without going round in a circle.
let facade = null;
export function keepFacades(access) { facade = access; }
const isFacade = (k) => Array.isArray(k?.mullions);

export const visuals=writable([]);
export const canUndo = writable(false);
export const canRedo = writable(false);

function updateFlags() {
  const frames=stack=>stack.filter(k=>!isFacade(k)).slice(-8);
  visuals.set([...frames(undoStack).map(k=>({k,side:"Terug"})),...frames(redoStack).reverse().map(k=>({k,side:"Vooruit"}))]);
  canUndo.set(undoStack.length > 0);
  canRedo.set(redoStack.length > 0);
}

/**
 * Deep-clone a kozijn snapshot. structuredClone is fast but throws on values it
 * can't clone (e.g. a Svelte $state proxy that reached `kozijn.layout`); the
 * JSON fallback reads through proxies and always yields plain data, so taking a
 * snapshot never crashes a mutation.
 */
function snapshot(k) {
  try {
    return structuredClone(k);
  } catch {
    return JSON.parse(JSON.stringify(k));
  }
}

/**
 * Push a snapshot of the current kozijn onto the undo stack.
 * Call this BEFORE making a mutation.
 */
export function pushSnapshot() {
  const k = get(currentKozijn);
  if (k) pushState(k);
}

/** The state of a kozijn or vliesgevel as it was before a change. */
export function pushState(k) {
  undoStack.push(snapshot(k));
  if (undoStack.length > MAX_HISTORY) {
    undoStack.shift();
  }

  // Clear redo stack on new action
  redoStack = [];
  updateFlags();
  markDirty();
}

/** A vliesgevel that is gone cannot be put back. */
export function forgetState(id) {
  undoStack = undoStack.filter((k) => k.id !== id);
  redoStack = redoStack.filter((k) => k.id !== id);
  updateFlags();
}

async function step(from, to) {
  if (from.length === 0) return;
  const next = from.pop();
  const now = isFacade(next) ? facade?.find(next.id) : get(currentKozijn);
  if (now) to.push(snapshot(now));
  if (isFacade(next)) {
    try {
      await facade.restore(next);
      markDirty();
    } catch (e) {
      console.error("Undo/redo mislukt:", e);
    }
  } else {
    await restoreKozijn(next);
    facade?.leave();
  }
  updateFlags();
}

/**
 * Undo: restore the previous state.
 */
export async function undo() {
  await step(undoStack, redoStack);
}

/**
 * Redo: re-apply the undone state.
 */
export async function redo() {
  await step(redoStack, undoStack);
}

/**
 * Restore a kozijn snapshot to the backend and update stores.
 */
async function restoreKozijn(snapshot) {
  try {
    await invoke("edit_frames",{data:JSON.stringify([snapshot])});
    const final = await invoke("get_kozijn", { id: snapshot.id });
    currentKozijn.set({ ...final, layout: snapshot.layout ?? null });

    const geom = await invoke("get_kozijn_geometry", { id: snapshot.id });
    currentGeometry.set(geom);

    await refreshProject();
    markDirty();
  } catch (e) {
    console.error("Undo/redo mislukt:", e);
  }
}

/**
 * Clear history (e.g., when switching kozijnen or creating new project).
 */
export function clearHistory() {
  undoStack = [];
  redoStack = [];
  updateFlags();
}

/**
 * Register keyboard shortcuts. Call once on mount.
 */
export function registerUndoRedoShortcuts() {
  function handler(e) {
    if ((e.ctrlKey || e.metaKey) && e.key === "z" && !e.shiftKey) {
      e.preventDefault();
      undo();
    } else if (
      ((e.ctrlKey || e.metaKey) && e.key === "y") ||
      ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key === "z") ||
      ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key === "Z")
    ) {
      e.preventDefault();
      redo();
    }
  }

  window.addEventListener("keydown", handler);
  return () => window.removeEventListener("keydown", handler);
}
