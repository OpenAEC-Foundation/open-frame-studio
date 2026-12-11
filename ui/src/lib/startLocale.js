// The language the app starts in (#20).
//
// Every install has a locale stored, but until the user picks one in Settings
// it is only the default the app wrote itself. So a stored locale counts only
// when it was chosen; otherwise the app follows the languages of the system,
// in the user's order, and starts in English when it has none of them.

const primary = (value) => (typeof value === "string" ? value.toLowerCase().split("-")[0] : null);

export function startLocale({ stored, chosen, languages, supported }) {
  const has = (language) => supported.includes(language);
  if (chosen === true && has(primary(stored))) return primary(stored);
  const system = (Array.isArray(languages) ? languages : []).map(primary).find(has);
  return system || "en";
}

/** The languages the system asks for, most wanted first. */
export function systemLanguages() {
  if (typeof navigator === "undefined") return [];
  return navigator.languages?.length ? [...navigator.languages] : [navigator.language].filter(Boolean);
}