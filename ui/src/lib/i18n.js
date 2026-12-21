import { register, init, locale, locales } from "svelte-i18n";
import { get } from "svelte/store";
import { saveSetting, getSetting } from "./settings.js";
import { startLocale, systemLanguages } from "./startLocale.js";
import nl from "../locales/nl.json";

// Register Dutch synchronously (default), others lazy
register("nl", () => Promise.resolve(nl));
register("en", () => import("../locales/en.json"));
register("de", () => import("../locales/de.json"));
register("tr", () => import("../locales/tr.json"));
register("fi", () => import("../locales/fi.json"));
register("es", () => import("../locales/es.json"));

// The stored locale counts only when the user chose it; else the system's
// languages decide, and English when the app has none of them (#20).
const initial = startLocale({
  stored: getSetting("locale"),
  chosen: getSetting("locale_chosen"),
  languages: systemLanguages(),
  supported: get(locales),
});

init({
  fallbackLocale: "nl",
  initialLocale: initial,
});

// Persist locale choice to config file
locale.subscribe((val) => {
  if (val) saveSetting("locale", val);
});
