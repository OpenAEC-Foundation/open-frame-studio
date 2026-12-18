/**
 * Profielbibliotheek store.
 *
 * Laadt alle profieldefinities uit de /profiles directory en
 * biedt ze aan als een doorzoekbare lijst.
 */
import { writable, derived } from "svelte/store";
import { invoke } from "../lib/tauri.js";
import profileIndex from "../../../profiles/index.json" with { type: "json" };
// The battens are the same list in the desktop app and in the web build.
import battenProfiles from "../../../profiles/wood/latten.json" with { type: "json" };
import { generateProfileGeometry } from "../lib/profileContour.js";

// Statische bibliotheek uit de profiles/ directory (of embedded fallback)
const libraryCategories = writable([]);

// Eigen/geïmporteerde profielen uit project.custom_profiles
const customProfiles = writable([]);

// Alle profielen, gegroepeerd per categorie — bibliotheek + eigen profielen
export const profileCategories = derived(
  [libraryCategories, customProfiles],
  ([$library, $custom]) => {
    if (!$custom.length) return $library;
    const customIds = new Set($custom.map(p => p.id));
    const categories = $library.map(category => ({
      ...category, profiles: category.profiles.filter(p => !customIds.has(p.id)),
    })).filter(category => category.profiles.length);
    return [...categories, { id: "custom", label: "Eigen / geïmporteerd", profiles: $custom }];
  }
);

// Platte lijst van alle profielen
export const allProfiles = derived(profileCategories, ($cats) =>
  $cats.flatMap((cat) =>
    cat.profiles.map((p) => ({ ...p, category: cat.id, categoryLabel: cat.label }))
  )
);

// Zoekfilter
export const profileFilter = writable("");

// Gefilterde profielen
export const filteredProfiles = derived(
  [allProfiles, profileFilter],
  ([$all, $filter]) => {
    if (!$filter) return $all;
    const q = $filter.toLowerCase();
    return $all.filter(
      (p) =>
        p.name.toLowerCase().includes(q) ||
        (p.manufacturer || "").toLowerCase().includes(q) ||
        (p.series || "").toLowerCase().includes(q) ||
        p.material.toLowerCase().includes(q)
    );
  }
);

/**
 * Laad de profielbibliotheek.
 * In de browser mock laden we inline data; in Tauri lezen we JSON bestanden.
 */
export async function loadProfiles(rebuildGeometry = false) {
  try {
    // Embedded profile data for browser preview
    const categories = await fetchProfileData();
    libraryCategories.set(categories);
  } catch (e) {
    console.error("Profielen laden mislukt:", e);
  }
  await refreshCustomProfiles(rebuildGeometry);
}

/**
 * Ververs de eigen/geïmporteerde profielen uit project.custom_profiles.
 * Aanroepen na add_custom_profile-flows en bij project openen/nieuw.
 */
export async function refreshCustomProfiles(rebuildGeometry = false) {
  try {
    const result = await invoke("get_custom_profiles");
    const list = typeof result === "string" ? JSON.parse(result) : result;
    // Oudere projectbestanden kunnen meerdere versies van hetzelfde profiel bevatten.
    const byId = new Map((Array.isArray(list) ? list : []).map((p) => [p.id, p]));
    customProfiles.set([...byId.values()]);
    if (rebuildGeometry) {
      const { refreshGeometry } = await import("./kozijn.js");
      await refreshGeometry();
    }
  } catch (e) {
    console.error("Eigen profielen laden mislukt:", e);
  }
}

async function fetchProfileData() {
  const isTauri = typeof window !== "undefined" && !!window.__TAURI_INTERNALS__;

  if (isTauri) {
    try {
      const { invoke } = await import("@tauri-apps/api/core");
      const json = await invoke("load_profile_library");
      return JSON.parse(json);
    } catch (e) {
      console.warn("Profielen laden via command mislukt, gebruik fallback:", e);
    }
  }

  return getEmbeddedProfiles();
}

/**
 * Verrijk een profielspec met een doorsnede uit de parametrische generator
 * (ui/src/lib/profileContour.js): buitencontour + innerWalls (kamers, staal,
 * isolatoren, alu-schaal). Hout krijgt de massieve KVT-contour.
 *
 * Conventie (identiek aan profiles/*.json en Viewer3D): u 0=muurzijde ..
 * w=vakzijde, v 0=buitenzijde .. d=binnenzijde. Sponningmaatketen hout per
 * KVT: sponninghoogte (sponning.depth) 17 mm vast, sponningbreedte
 * (sponning.width/glazingRebate) 51 mm bij vast glas, aanslagsponning 29 mm
 * met 6 mm lucht bij draaiende delen (bron: KVT 12.2/14.01, DTS,
 * TO-binnendetaillering 2024 — zie docs/profielmaten-onderzoek.md).
 */
function withRealSection(p) {
  return { ...p, ...(generateProfileGeometry(p) || {}) };
}

function getEmbeddedProfiles() {
  const filesByPath = import.meta.glob("../../../profiles/*/*.json", { eager:true, import:"default" });
  const catalog=profileIndex.categories.map(({id,label,files})=>({
    id,label,profiles:files.flatMap(file=>filesByPath[`../../../profiles/${file}`])
  }));
  const known=new Set(catalog.flatMap(c=>c.profiles.map(p=>p.id)));
  const extra=[
    {
      id: "raamhout",
      label: "Raamhout (draaidelen)",
      profiles: [
        { id: "raam-meranti-54x78", name: "Raamhout Meranti 54x78mm", manufacturer: "Generiek", series: "KVT 54mm", material: "wood", materialSubtype: "meranti", width: 54, depth: 78, sightline: 37, glazingRebate: 51, glaslatWidth: 17, glaslatHeight: 17, achterhout: 13, ufValue: 2.0, applicableAs: ["raam_stijl", "raam_dorpel", "sash"], sponning: { width: 51, depth: 17, position: "binnen", type: "binnensponning" } },
        { id: "raam-meranti-54x90", name: "Raamhout Meranti 54x90mm (triple)", manufacturer: "Generiek", series: "KVT 54mm", material: "wood", materialSubtype: "meranti", width: 54, depth: 90, sightline: 37, glazingRebate: 51, glaslatWidth: 17, glaslatHeight: 17, achterhout: 13, ufValue: 1.8, applicableAs: ["raam_stijl", "raam_dorpel", "sash"], sponning: { width: 51, depth: 17, position: "binnen", type: "binnensponning" } },
        { id: "raam-meranti-69x90", name: "Raamhout Meranti 69x90mm (draaikiep standaard)", manufacturer: "Generiek", series: "Draaikiep", material: "wood", materialSubtype: "meranti", width: 69, depth: 90, sightline: 52, glazingRebate: 51, glaslatWidth: 17, glaslatHeight: 17, achterhout: 13, ufValue: 1.8, applicableAs: ["raam_stijl", "raam_dorpel", "sash"], sponning: { width: 51, depth: 17, position: "binnen", type: "binnensponning" } },
        { id: "raam-accoya-54x78", name: "Raamhout Accoya 54x78mm", manufacturer: "Generiek", series: "KVT 54mm Accoya", material: "wood", materialSubtype: "accoya", width: 54, depth: 78, sightline: 37, glazingRebate: 51, glaslatWidth: 17, glaslatHeight: 17, achterhout: 13, ufValue: 1.8, applicableAs: ["raam_stijl", "raam_dorpel", "sash"], sponning: { width: 51, depth: 17, position: "binnen", type: "binnensponning" } },
      ].map(withRealSection),
    },
    {
      id: "deurhout",
      label: "Deurhout",
      profiles: [
        { id: "deur-meranti-67x114", name: "Deurhout Meranti 67x114mm", manufacturer: "Generiek", series: "67mm", material: "wood", materialSubtype: "meranti", width: 67, depth: 114, sightline: 50, glazingRebate: 51, glaslatWidth: 17, glaslatHeight: 17, achterhout: 13, ufValue: 1.8, applicableAs: ["deur_stijl", "deur_dorpel", "sash"], sponning: { width: 51, depth: 17, position: "binnen", type: "binnensponning" } },
        { id: "deur-meranti-67x130", name: "Deurhout Meranti 67x130mm (zwaar)", manufacturer: "Generiek", series: "67mm", material: "wood", materialSubtype: "meranti", width: 67, depth: 130, sightline: 50, glazingRebate: 51, glaslatWidth: 17, glaslatHeight: 17, achterhout: 13, ufValue: 1.7, applicableAs: ["deur_stijl", "deur_dorpel", "sash"], sponning: { width: 51, depth: 17, position: "binnen", type: "binnensponning" } },
      ].map(withRealSection),
    },
    {
      id: "glaslat-spouwlat",
      label: "Glaslatten & Spouwlatten",
      profiles: [
        // Glaslatten: notatie voet×hoogte (KVT 12.3.2: hoogte >= 17 en >=
        // sponninghoogte; voet >= 13 binnen / 15 buiten). width = hoogte
        // (aanzicht), depth = voetbreedte (bouwdiepte).
        { id: "glaslat-15x17", name: "Glaslat 15x17mm (norm-minimum)", manufacturer: "Generiek", series: "KVT", material: "wood", materialSubtype: "meranti", width: 17, depth: 15, sightline: 17, glazingRebate: 0, ufValue: 0, applicableAs: ["glaslat"] },
        { id: "glaslat-17x17", name: "Glaslat 17x17mm (fabrieksstandaard)", manufacturer: "Generiek", series: "KVT", material: "wood", materialSubtype: "meranti", width: 17, depth: 17, sightline: 17, glazingRebate: 0, ufValue: 0, applicableAs: ["glaslat"] },
        { id: "glaslat-15x28", name: "Glaslat 15x28mm (handelsmaat)", manufacturer: "Generiek", series: "Handel", material: "wood", materialSubtype: "hardhout", width: 28, depth: 15, sightline: 28, glazingRebate: 0, ufValue: 0, applicableAs: ["glaslat"] },
        { id: "glaslat-17x28", name: "Glaslat 17x28mm (handelsmaat)", manufacturer: "Generiek", series: "Handel", material: "wood", materialSubtype: "hardhout", width: 28, depth: 17, sightline: 28, glazingRebate: 0, ufValue: 0, applicableAs: ["glaslat"] },
        { id: "glaslat-20x34-5", name: "Glaslat 20x34,5mm (isolatie/triple)", manufacturer: "Generiek", series: "Handel", material: "wood", materialSubtype: "hardhout", width: 34.5, depth: 20, sightline: 34.5, glazingRebate: 0, ufValue: 0, applicableAs: ["glaslat"] },
        ...battenProfiles,
      ].map(withRealSection),
    },
    {
      id: "draaikiep",
      label: "Draaikiep (kozijn + raam)",
      profiles: [
        { id: "dk-kozijn-67x114", name: "DK Kozijn 67x114mm", manufacturer: "Generiek", series: "67mm DK", material: "wood", materialSubtype: "meranti", width: 67, depth: 114, sightline: 50, glazingRebate: 29, glaslatWidth: 17, glaslatHeight: 17, achterhout: 13, ufValue: 1.8, applicableAs: ["frame"], sponning: { width: 29, depth: 17, position: "binnen", type: "binnensponning", opdek_width: 13, rubber_count: 2 }, aanslagSponning: { depth: 29, clearance: 6 } },
        { id: "dk-raam-54x78", name: "DK Raamhout 54x78mm (opdek)", manufacturer: "Generiek", series: "54mm DK", material: "wood", materialSubtype: "meranti", width: 54, depth: 78, sightline: 37, glazingRebate: 51, glaslatWidth: 17, glaslatHeight: 17, achterhout: 13, ufValue: 2.0, applicableAs: ["sash"], sponning: { width: 51, depth: 17, position: "binnen", type: "draaikiep", opdek_width: 13, rubber_count: 2 } },
        { id: "dk-raam-54x90", name: "DK Raamhout 54x90mm Triple (opdek)", manufacturer: "Generiek", series: "54mm DK", material: "wood", materialSubtype: "meranti", width: 54, depth: 90, sightline: 37, glazingRebate: 51, glaslatWidth: 17, glaslatHeight: 17, achterhout: 13, ufValue: 1.8, applicableAs: ["sash"], sponning: { width: 51, depth: 17, position: "binnen", type: "draaikiep", opdek_width: 13, rubber_count: 2 } },
        { id: "dk-kozijn-78x114", name: "DK Kozijn 78x114mm (zwaar)", manufacturer: "Generiek", series: "78mm DK", material: "wood", materialSubtype: "meranti", width: 78, depth: 114, sightline: 61, glazingRebate: 29, glaslatWidth: 17, glaslatHeight: 17, achterhout: 13, ufValue: 1.6, applicableAs: ["frame"], sponning: { width: 29, depth: 17, position: "binnen", type: "binnensponning", opdek_width: 13, rubber_count: 2 }, aanslagSponning: { depth: 29, clearance: 6 } },
        { id: "dk-dubbel-67x114", name: "DK Dubbele sponning 67x114mm", manufacturer: "Generiek", series: "67mm Dubbel", material: "wood", materialSubtype: "meranti", width: 67, depth: 114, sightline: 50, glazingRebate: 29, glaslatWidth: 17, glaslatHeight: 17, achterhout: 13, ufValue: 1.7, applicableAs: ["frame"], sponning: { width: 29, depth: 17, position: "dubbel", type: "dubbele_sponning", second_width: 29, second_depth: 17, kernhout: 56 } },
      ].map(withRealSection),
    },
  ];
  return [...catalog,...extra.map(c=>({...c,profiles:c.profiles.filter(p=>!known.has(p.id))})).filter(c=>c.profiles.length)];
}
