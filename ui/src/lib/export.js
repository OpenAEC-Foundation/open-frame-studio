/**
 * Export/import service — handles file dialogs and Tauri commands.
 * Keeps business logic out of UI components.
 */
import { get } from "svelte/store";
import { _, locale } from "svelte-i18n";
import { isTauri, isWeb } from "./tauri.js";
import { api } from "./api.js";
import { toast } from "../stores/toast.js";
import { currentKozijn, selectKozijn } from "../stores/kozijn.js";
import { project, refreshProject, markDirty } from "../stores/project.js";
import { refreshCustomProfiles } from "../stores/profiles.js";
import {projectWarnings} from "./orderControl.js";
import { ifcPreflight } from "./ifcSupport.js";
import { desktopDialogs } from "./desktopDialogs.js";
import { getSetting } from "./settings.js";
import { priceTableJson } from "./priceTable.js";

// In web mode file export/import commands resolve to null (no filesystem);
// be honest about it instead of showing a success toast. In Tauri mode
// failures throw, so a null result never means this there.
function exportUnavailable(result) {
  if (!isWeb || result !== null) return false;
  toast.warning(get(_)("alert.exportDesktopOnly"));
  return true;
}

function importUnavailable(result) {
  if (!isWeb || result !== null) return false;
  toast.warning(get(_)("alert.importDesktopOnly"));
  return true;
}

async function getSaveDialog() {
  if (isTauri) return desktopDialogs();
  return { save: async (opts) => prompt("Save path:", opts?.defaultPath || "file") };
}

async function getOpenDialog() {
  if (isTauri) return desktopDialogs();
  return { open: async () => prompt("File path:") };
}

// ── Export functions ────────────────────────────────────────

export async function exportIfc() {
  const k = get(currentKozijn);
  if (!k) return;
  const { save } = await getSaveDialog();
  const path = await save({
    filters: [{ name: "IFC", extensions: ["ifc"] }],
    defaultPath: `${k.mark}.ifc`,
  });
  if (!path) return;
  const result = await api("export_ifc", { id: k.id, outputPath: path });
  if (exportUnavailable(result)) return;
  toast.success(get(_)("alert.exportSuccess", { values: { type: "IFC", path } }));
}

export async function exportDxf() {
  const k = get(currentKozijn);
  if (!k) return;
  const { save } = await getSaveDialog();
  const path = await save({
    filters: [{ name: "DXF", extensions: ["dxf"] }],
    defaultPath: `${k.mark}.dxf`,
  });
  if (!path) return;
  const result = await api("export_dxf", { id: k.id, outputPath: path });
  if (exportUnavailable(result)) return;
  toast.success(get(_)("alert.exportSuccess", { values: { type: "DXF", path } }));
}

/** The bent and shaped pieces, 1:1 on their boards. */
export const exportShapedDxf = () => exportPieceDxf("vormstukken", "shaped_pieces_dxf", "export_shaped_dxf");
/** The centre lines of the carvings, a layer per depth. */
export const exportCarvingDxf = () => exportPieceDxf("freesbanen", "carving_dxf", "export_carving_dxf");

async function exportPieceDxf(what, textCommand, fileCommand) {
  const k = get(currentKozijn);
  if (!k) return;
  const name = `${k.mark}-${what}.dxf`;
  try {
    let path = name;
    if (isWeb) {
      const text = await api(textCommand, { id: k.id });
      const url = URL.createObjectURL(new Blob([text], { type: "application/dxf" }));
      Object.assign(document.createElement("a"), { href: url, download: name }).click();
      setTimeout(() => URL.revokeObjectURL(url), 10_000);
    } else {
      const { save } = await getSaveDialog();
      path = await save({ filters: [{ name: "DXF", extensions: ["dxf"] }], defaultPath: name });
      if (!path) return;
      await api(fileCommand, { id: k.id, outputPath: path });
    }
    toast.success(get(_)("alert.exportSuccess", { values: { type: "DXF", path } }));
  } catch (e) {
    toast.warning(String(e?.message ?? e));
  }
}

export async function exportKozijnstaat(format) {
  const ext = format === "xlsx" ? "xlsx" : "pdf";
  const { save } = await getSaveDialog();
  const path = await save({
    filters: [{ name: format.toUpperCase(), extensions: [ext] }],
    defaultPath: `kozijnstaat.${ext}`,
  });
  if (!path) return;
  const result = await api("export_kozijnstaat", { outputPath: path, format });
  if (exportUnavailable(result)) return;
  toast.success(get(_)("alert.exportSuccess", { values: { type: `Kozijnstaat ${format.toUpperCase()}`, path } }));
}

export async function exportWorkshop() {
  const k = get(currentKozijn);
  if (!k) return;
  const { save } = await getSaveDialog();
  const path = await save({
    filters: [{ name: "PDF", extensions: ["pdf"] }],
    defaultPath: `${k.mark}_werkplaats.pdf`,
  });
  if (!path) return;
  const result = await api("export_workshop_drawing", { id: k.id, outputPath: path, locale: get(locale) });
  if (exportUnavailable(result)) return;
  toast.success(get(_)("alert.exportSuccess", { values: { type: "PDF", path } }));
}

export async function exportGltf() {
  const k = get(currentKozijn);
  if (!k) return;
  const { save } = await getSaveDialog();
  const path = await save({
    filters: [{ name: "glTF Binary", extensions: ["glb"] }],
    defaultPath: `${k.mark}.glb`,
  });
  if (!path) return;
  const result = await api("export_gltf", { id: k.id, outputPath: path });
  if (exportUnavailable(result)) return;
  toast.success(get(_)("alert.exportSuccess", { values: { type: "glTF", path } }));
}

export async function exportProduction(format) {
  const extMap = { pdf: "pdf", xlsx: "xlsx", csv: "csv" };
  const ext = extMap[format] || "pdf";
  const defaultName = format === "csv" ? "productiestaten" : `productiestaten.${ext}`;
  const { save } = await getSaveDialog();
  const path = await save({
    filters: [{ name: format.toUpperCase(), extensions: [ext] }],
    defaultPath: defaultName,
  });
  if (!path) return;
  const result = await api("export_production_lists", { outputPath: path, format });
  if (exportUnavailable(result)) return;
  toast.success(get(_)("alert.exportSuccess", { values: { type: `Production ${format.toUpperCase()}`, path } }));
}

export async function exportQuotationPdf() {
  const { save } = await getSaveDialog();
  const path = await save({
    filters: [{ name: "PDF", extensions: ["pdf"] }],
    defaultPath: "offerte.pdf",
  });
  if (!path) return;
  // The quotation is priced at the rates that apply, like the calculation.
  const rates = priceTableJson(get(project)?.priceTable, getSetting("price_table"));
  const result = await api("export_quotation_pdf", { outputPath: path, priceTableJson: rates });
  if (exportUnavailable(result)) return;
  toast.success(get(_)("alert.exportSuccess", { values: { type: "Offerte PDF", path } }));
}

export async function sendToBlender() {
  const k = get(currentKozijn);
  if (!k) return;
  const result = await api("send_to_blender", { id: k.id });
  toast.success(get(_)("alert.blenderSuccess", { values: { result } }));
}

// ── CNC & Labels ───────────────────────────────────────────

export async function exportCncGcode() {
  const k = get(currentKozijn);
  if (!k) return;
  const { save } = await getSaveDialog();
  const path = await save({
    filters: [{ name: "G-code", extensions: ["nc", "gcode"] }],
    defaultPath: `${k.mark}_cnc`,
  });
  if (!path) return;
  const result = await api("export_cnc_gcode", { id: k.id, outputDir: path });
  if (exportUnavailable(result)) return;
  toast.success(get(_)("alert.exportSuccess", { values: { type: "CNC G-code", path } }));
}

export async function exportLabels() {
  const { save } = await getSaveDialog();
  const path = await save({
    filters: [{ name: "PDF", extensions: ["pdf"] }],
    defaultPath: "labels.pdf",
  });
  if (!path) return;
  const result = await api("export_labels_pdf", { outputPath: path });
  if (exportUnavailable(result)) return;
  toast.success(get(_)("alert.exportSuccess", { values: { type: "Labels PDF", path } }));
}

// Explain a refusal up front (before the save dialog) instead of a red toast
// after the user already picked a file name. The Rust side stays fail-closed.
function ifcRefused(check) {
  if (check.ok) return false;
  toast.warning(check.message);
  return true;
}

export async function exportIfcWithLod(lod) {
  const k = get(currentKozijn);
  if (!k) return;
  const check = ifcPreflight([k], lod, { allowLodFallback: true });
  if (ifcRefused(check)) return;
  lod = check.lod;
  const { save } = await getSaveDialog();
  const path = await save({
    filters: [{ name: "IFC", extensions: ["ifc"] }],
    defaultPath: `${k.mark}_lod${lod}.ifc`,
  });
  if (!path) return;
  // Rust expects lod as Option<String> — always pass a string.
  const result = await api("export_ifc", { id: k.id, outputPath: path, lod: String(lod) });
  if (exportUnavailable(result)) return;
  toast.success(get(_)("alert.exportSuccess", { values: { type: `IFC LOD${lod}`, path } }));
  if (check.downgraded) toast.warning(check.message);
}

export async function exportIfcProjectWithLod(lod,ids=null) {
  const p = get(project);
  if(p&&projectWarnings(p.kozijnen).length){toast.error(projectWarnings(p.kozijnen)[0]);return}
  if (!p?.kozijnen?.length) return;
  const check = ifcPreflight(ids?p.kozijnen.filter(k=>ids.includes(k.id)):p.kozijnen, lod, { allowLodFallback: true });
  if (ifcRefused(check)) return;
  lod = check.lod;
  const { save } = await getSaveDialog();
  const path = await save({
    filters: [{ name: "IFC", extensions: ["ifc"] }],
    defaultPath: "project.ifc",
  });
  if (!path) return;
  const result = await api("export_ifc_project", { outputPath: path, lod: String(lod),ids });
  if (exportUnavailable(result)) return;
  toast.success(get(_)("alert.exportSuccess", { values: { type: `Project IFC LOD${lod}`, path } }));
  if (check.downgraded) toast.warning(check.message);
}

export async function exportIfcLibrary() {
  const p = get(project);
  if (!p?.kozijnen?.length) return;
  if (ifcRefused(ifcPreflight(p.kozijnen, "200"))) return;
  const { save } = await getSaveDialog();
  const path = await save({
    filters: [{ name: "IFC", extensions: ["ifc"] }],
    defaultPath: "kozijnbibliotheek.ifc",
  });
  if (!path) return;
  const result = await api("export_ifc_library", { outputPath: path });
  if (exportUnavailable(result)) return;
  toast.success(get(_)("alert.exportSuccess", { values: { type: "IFC typebibliotheek", path } }));
}

export async function exportIfcPartsProject(ids=null) {
  const p = get(project);
  if(p&&projectWarnings(p.kozijnen).length){toast.error(projectWarnings(p.kozijnen)[0]);return}
  if (!p?.kozijnen?.length) return;
  if(!Array.isArray(ids))ids=null;
  const { save } = await getSaveDialog();
  const path = await save({
    filters: [{ name: "IFC", extensions: ["ifc"] }],
    defaultPath: "project_onderdelen.ifc",
  });
  if (!path) return;
  const result = await api("export_ifc_parts_project", { outputPath: path, ids });
  if (exportUnavailable(result)) return;
  toast.success(get(_)("alert.exportSuccess", { values: { type: "IFC onderdelenmodel", path } }));
}

export async function exportIfcx() {
  const p = get(project);
  if (!p?.kozijnen?.length && !p?.vliesgevels?.length) return;
  const warning = projectWarnings(p.kozijnen)[0];
  if (warning) return toast.error(warning);
  const { save } = await getSaveDialog();
  const path = await save({
    filters: [{ name: "IFCX", extensions: ["ifcx"] }],
    defaultPath: "project.ifcx",
  });
  if (!path) return;
  const schema = await api("export_ifcx", { outputPath: path });
  if (exportUnavailable(schema)) return;
  toast.success(get(_)("alert.exportSuccess", { values: { type: `IFCX (schema ${schema})`, path } }));
}

export async function exportManufacturerHandoff() {
  const p = get(project);
  if (!p?.kozijnen?.length) return;
  if (ifcRefused(ifcPreflight(p.kozijnen, "200"))) return;
  const { open } = await getOpenDialog();
  const parent = await open({ directory: true, multiple: false, title: get(_)("export.handoffFolder") });
  if (!parent) return;
  const result = await api("export_manufacturer_handoff", { outputDir: parent });
  if (exportUnavailable(result)) return;
  toast.success(get(_)("export.handoffDone", { values: { result: String(result) } }));
}

// ── IFC Import & Compare ───────────────────────────────────

export async function returnIfcModel(ids) {
  if (!isTauri) throw new Error("Open de desktopapp voor een gebouwretour.");
  const { open, save } = await desktopDialogs();
  const filters = [{ name: "IFC", extensions: ["ifc"] }];
  const sourcePath = await open({ title: "Kies het oorspronkelijke Revit-IFC", filters, multiple: false });
  if (!sourcePath) return;
  const outputPath = await save({
    title: "Bewaar het volledige gebouw onder een nieuwe naam",
    defaultPath: sourcePath.replace(/\.ifc$/i, "-retour.ifc"),
    filters,
  });
  if (!outputPath) return;
  const count = await api("return_ifc_model", { ids, sourcePath, outputPath });
  toast.success(`Gebouwkopie met ${count} gewijzigde kozijnen en behouden IFC-typekoppelingen opgeslagen in ${outputPath}`);
}

export async function importIfcFile() {
  const { open } = await getOpenDialog();
  const path = await open({
    filters: [{ name: "IFC", extensions: ["ifc"] }],
    multiple: false,
  });
  if (!path) return;
  const result = await api("import_ifc_file", { filePath: path });
  if (importUnavailable(result)) return;
  const parsed = typeof result === "string" ? JSON.parse(result) : result;
  toast.success(get(_)("export.ifcReadMerged"));
  return {...parsed,filePath:path};
}

/** The files of one IFCX model: they can lie on top of each other as layers. */
export async function importIfcxFiles() {
  const { open } = await getOpenDialog();
  const picked = await open({ filters: [{ name: "IFCX", extensions: ["ifcx"] }], multiple: true });
  const filePaths = [picked ?? []].flat();
  if (!filePaths.length) return;
  const found = await api("import_ifcx_files", { filePaths });
  if (importUnavailable(found)) return;
  return { ...found, filePaths };
}

export async function restoreOwnIfcProject() {
  const { open } = await getOpenDialog();
  const path = await open({
    filters: [{ name: "IFC", extensions: ["ifc"] }],
    multiple: false,
    title: get(_)("export.chooseOwnIfc"),
  });
  if (!path) return;
  const restored = await api("restore_own_ifc_project", { filePath: path });
  if (importUnavailable(restored)) return;
  await refreshProject();
  if (restored.kozijnen?.length) await selectKozijn(restored.kozijnen[0].id);
  markDirty();
  toast.warning(get(_)("export.ifcRestored"));
}

function toastIfcDiffSummary(result) {
  let diff = null;
  try {
    diff = typeof result === "string" ? JSON.parse(result) : result;
  } catch {
    diff = null;
  }
  if (!diff) {
    toast.warning(get(_)("alert.ifcCompareNoResult"));
    return;
  }
  toast.success(
    get(_)("alert.ifcCompareSummary", {
      values: {
        added: diff.added?.length ?? 0,
        removed: diff.removed?.length ?? 0,
        modified: diff.modified?.length ?? 0,
        unchanged: diff.unchanged ?? 0,
      },
    })
  );
}

export async function compareIfcRoundtrip() {
  // The backend re-exports the project at LOD 300 to compare against.
  const p = get(project);
  if (p?.kozijnen?.length && ifcRefused(ifcPreflight(p.kozijnen, "300"))) return;
  const { open } = await getOpenDialog();
  const path = await open({
    filters: [{ name: "IFC", extensions: ["ifc"] }],
    multiple: false,
  });
  if (!path) return;
  const result = await api("compare_ifc_roundtrip", { filePath: path });
  toastIfcDiffSummary(result);
  return result;
}

export async function compareIfcFiles() {
  const { open } = await getOpenDialog();
  const oldPath = await open({
    title: get(_)("dialog.selectOldIfc"),
    filters: [{ name: "IFC", extensions: ["ifc"] }],
    multiple: false,
  });
  if (!oldPath) return;
  const newPath = await open({
    title: get(_)("dialog.selectNewIfc"),
    filters: [{ name: "IFC", extensions: ["ifc"] }],
    multiple: false,
  });
  if (!newPath) return;
  const result = await api("compare_ifc_files", { oldPath, newPath });
  toastIfcDiffSummary(result);
  return result;
}

// ── Import functions ────────────────────────────────────────

export async function importDxfProfile() {
  const { open } = await getOpenDialog();
  const path = await open({
    filters: [{ name: "DXF", extensions: ["dxf"] }],
    multiple: false,
  });
  if (!path) return;
  const result = await api("import_dxf_profile", { filePath: path });
  if (importUnavailable(result)) return;
  const profile = JSON.parse(result);
  await api("add_custom_profile", { profileJson: JSON.stringify(profile) });
  await refreshCustomProfiles(true);
  toast.success(
    get(_)("alert.profileImported", {
      values: { name: profile.name, width: profile.width, depth: profile.depth },
    })
  );
}

export async function importCatalog() {
  const { open } = await getOpenDialog();
  const path = await open({
    filters: [{ name: "Catalog", extensions: ["json", "xlsx", "xls", "csv"] }],
    multiple: false,
  });
  if (!path) return;
  const result = await api("import_catalog", { filePath: path, supplier: null });
  if (importUnavailable(result)) return;
  const profiles = JSON.parse(result);
  for (const profile of profiles) {
    await api("add_custom_profile", { profileJson: JSON.stringify(profile) });
  }
  await refreshCustomProfiles(true);
  toast.success(
    get(_)("alert.catalogImported", { values: { count: profiles.length } })
  );
}
