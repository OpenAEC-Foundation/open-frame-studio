import { get } from "svelte/store";
import { _ } from "svelte-i18n";

/**
 * Translate outside a component. Returns the Dutch fallback when no locale is
 * loaded (the node tests) or the key is missing.
 */
export function tr(key, fallback, values) {
  try {
    return get(_)(key, { default: fallback, values }) || fallback;
  } catch {
    return fallback;
  }
}
