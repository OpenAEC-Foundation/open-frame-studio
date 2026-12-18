import {ifcScene} from "./ifcSession.js";
import {activeWorkspaceView,activeRibbonTab} from "../stores/ui.js";
import {clearVliesgevelSelection,vliesgevels} from "../stores/vliesgevel.js";
/**
 * Project file actions — New, Open, Save, Save As.
 * Includes unsaved changes protection.
 */
import { get } from "svelte/store";
import { _ } from "svelte-i18n";
import {
  newProject, openProject, openProjectJson, saveProject,
  projectPath, hostFileRef, isDirty, projectSaveToken, isProjectTokenCurrent, finishHostSave,
} from "../stores/project.js";
import { clearHistory } from "../stores/history.js";
import {
  currentKozijn, currentGeometry, selectedCellIndex, selectedMember, selectedLayoutLeafId,
} from "../stores/kozijn.js";
import { invoke, isTauri } from "./tauri.js";
import { getOpenAecHost, listHostProjects, openHostProjectIfCurrent, writeHostProject } from "./platformHost.js";
import { toast } from "../stores/toast.js";
import { chooseDocsFile } from "./docsDialog.js";
import { desktopDialogs } from "./desktopDialogs.js";

function clearKozijnSelection() {
  currentKozijn.set(null);
  currentGeometry.set(null);
  selectedCellIndex.set(null);
  selectedMember.set(null);
  selectedLayoutLeafId.set(null);
}

async function getDialogs() {
  if (isTauri) return desktopDialogs();
  return {
    open: async () => prompt("File path:"),
    save: async () => prompt("Save path:", "project.ofs"),
  };
}

/**
 * Check for unsaved changes and prompt user.
 * Returns true if it's safe to proceed, false if user cancelled.
 */
let confirming;
export async function confirmUnsavedChanges(){
  if(!get(isDirty))return true;
  if(confirming)return false;
  confirming=true;
  try {
    const action=await new Promise(resolve=>{
      const dialog=document.createElement("dialog");
      dialog.style.cssText="margin:auto;border:1px solid #888;border-radius:8px;padding:24px;color:var(--text-primary,CanvasText);background:var(--bg-surface,Canvas);max-width:460px";
      const title=document.createElement("h3");
      title.textContent="Niet-opgeslagen wijzigingen";
      const message=document.createElement("p");
      message.textContent="Wil je het huidige project eerst opslaan?";
      dialog.append(title,message);
      for(const [label,value] of [["Opslaan","save"],["Niet opslaan","discard"],["Annuleren","cancel"]]){
        const b=document.createElement("button");
        b.textContent=label;b.style.cssText="margin:18px 6px 0 0;padding:8px 12px;border:1px solid #d97706;border-radius:4px;color:inherit";
        b.onclick=()=>dialog.close(value);dialog.append(b);
      }
      dialog.onclose=()=>{dialog.remove();resolve(dialog.returnValue)};
      document.body.append(dialog);dialog.showModal();
    });
    return action==="discard"||action==="save"&&await fileSave()&&!get(isDirty);
  } finally {confirming=false}
}

let creating=false;
export async function fileNew(){
  if(creating)return false;
  creating=true;
  try{
    if(!(await confirmUnsavedChanges()))return false;
    await newProject("Nieuw project","");
    clearHistory();clearKozijnSelection();
    ifcScene.set(null);clearVliesgevelSelection();vliesgevels.set([]);
    activeWorkspaceView.set("editor");activeRibbonTab.set("home");
    window.dispatchEvent(new Event("ofs-project-reset"));
    return true;
  }catch(e){toast.error("Nieuw project mislukt. "+String(e));return false}
  finally{creating=false}
}

export async function fileOpen() {
  if (!(await confirmUnsavedChanges())) return false;
  const host = getOpenAecHost();
  if (host) {
    try {
      const files = await listHostProjects(host);
      if (files.length === 0) {
        toast.error("Geen .ofs-projecten in deze Docs-map gevonden");
        return false;
      }
      const id = await chooseDocsFile({ mode: "open", files });
      return id ? await openHostFileById(id) : false;
    } catch (error) {
      toast.error(`Docs openen mislukt: ${error?.message || error}`);
      return false;
    }
  }
  if (!isTauri) {
    toast.error("Projecten openen is in deze browser alleen via de SuperCloud Docs-koppeling beschikbaar");
    return false;
  }
  const { open } = await getDialogs();
  const path = await open({
    filters: [{ name: "Open Frame Studio", extensions: ["ofs"] }],
    multiple: false,
  });
  if (path) {
    await openProject(path);
    clearHistory();
    clearKozijnSelection();
    return true;
  }
  return false;
}

/** Called at startup for host.initialFileId and from the Docs file picker. */
export async function openHostFileById(id, version) {
  const host = getOpenAecHost();
  if (!host) return false;
  try {
    const opened = await openHostProjectIfCurrent(host, id, version, {
      captureState: async () => ({ token: projectSaveToken(), json: await invoke("save_project") }),
      isStateCurrent: async ({ token, json }) =>
        isProjectTokenCurrent(token) && (await invoke("save_project")) === json,
      apply: ({ json, ref }) => openProjectJson(json, ref),
    });
    if (!opened) {
      toast.error("Docs-project niet geopend: het huidige project is intussen gewijzigd");
      return false;
    }
    clearHistory();
    clearKozijnSelection();
    return true;
  } catch (error) {
    toast.error(`Docs-project openen mislukt: ${error?.message || error}`);
    return false;
  }
}

export async function fileSave() {
  const host = getOpenAecHost();
  if (host) {
    const current = get(hostFileRef);
    if (!current) return fileSaveAs();
    try {
      const token = projectSaveToken();
      const json = await invoke("save_project");
      const saved = await writeHostProject(host, json, { current });
      reportHostSave(token, saved);
      return true;
    } catch (error) {
      toast.error(`Docs opslaan mislukt: ${error?.message || error}`);
      return false;
    }
  }
  if (!isTauri) {
    toast.error("Projecten opslaan is in deze browser alleen via de SuperCloud Docs-koppeling beschikbaar");
    return false;
  }
  let path = get(projectPath);
  if (!path) {
    const { save } = await getDialogs();
    path = await save({
      filters: [{ name: "Open Frame Studio", extensions: ["ofs"] }],
      defaultPath: "project.ofs",
    });
  }
  if (path) {
    await saveProject(path);
    toast.success(get(_)("alert.saved"));
    return true;
  }
  return false;
}

function reportHostSave(token, saved) {
  const stillOpen = finishHostSave(token, saved.id ? saved : null);
  if (!saved.id) toast.success(`Gedownload: ${saved.name}`);
  else if (stillOpen) toast.success(`Opgeslagen in Docs: ${saved.name}`);
  else toast.success(`Docs-kopie opgeslagen: ${saved.name}`);
}

export async function fileSaveAs() {
  const host = getOpenAecHost();
  if (host) {
    const name = await chooseDocsFile({ mode: "save", name: get(hostFileRef)?.name || "project.ofs" });
    if (name === null) return false;
    try {
      const token = projectSaveToken();
      const json = await invoke("save_project");
      const saved = await writeHostProject(host, json, { name });
      reportHostSave(token, saved);
      return true;
    } catch (error) {
      toast.error(`Docs Opslaan als mislukt: ${error?.message || error}`);
      return false;
    }
  }
  if (!isTauri) {
    toast.error("Projecten opslaan is in deze browser alleen via de SuperCloud Docs-koppeling beschikbaar");
    return false;
  }
  const { save } = await getDialogs();
  const path = await save({
    filters: [{ name: "Open Frame Studio", extensions: ["ofs"] }],
    defaultPath: "project.ofs",
  });
  if (path) {
    await saveProject(path);
    toast.success(get(_)("alert.saved"));
    return true;
  }
  return false;
}
