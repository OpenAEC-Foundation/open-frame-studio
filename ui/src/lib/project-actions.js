import { saveNews } from "./saveNews.js";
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
import { ensureOfsName, isIfcx, getOpenAecHost, listHostProjects, openHostProjectIfCurrent, writeHostProject } from "./platformHost.js";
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

/** The two formats of a project, with that of the open file first. */
function saveOptions(path) {
  const formats = [{ name: "Open Frame Studio", extensions: ["ofs"] }, { name: "IFCX", extensions: ["ifcx"] }];
  if (isIfcx(path)) formats.reverse();
  return { filters: formats, defaultPath: "project." + formats[0].extensions[0] };
}
/** The project as text, in the format that goes with the name. */
const contentFor = (name) => invoke(isIfcx(name) ? "save_project_ifcx" : "save_project");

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
        toast.error(get(_)("docs.noProjects"));
        return false;
      }
      const id = await chooseDocsFile({ mode: "open", files });
      return id ? await openHostFileById(id) : false;
    } catch (error) {
      toast.error(get(_)("docs.openFailed", { values: { error: error?.message || String(error) } }));
      return false;
    }
  }
  if (!isTauri) {
    toast.error(get(_)("docs.openBrowserOnly"));
    return false;
  }
  const { open } = await getDialogs();
  const path = await open({
    filters: [{ name: "Open Frame Studio", extensions: ["ofs", "ifcx"] }],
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
      toast.error(get(_)("docs.changedMeanwhile"));
      return false;
    }
    clearHistory();
    clearKozijnSelection();
    return true;
  } catch (error) {
    toast.error(get(_)("docs.projectOpenFailed", { values: { error: error?.message || String(error) } }));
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
      const json = await contentFor(current.name);
      const saved = await writeHostProject(host, json, { current });
      reportHostSave(token, saved);
      await tellAfterSave(saved.name);
      return true;
    } catch (error) {
      toast.error(get(_)("docs.saveFailed", { values: { error: error?.message || String(error) } }));
      return false;
    }
  }
  if (!isTauri) {
    toast.error(get(_)("docs.saveBrowserOnly"));
    return false;
  }
  let path = get(projectPath);
  if (!path) {
    const { save } = await getDialogs();
    path = await save(saveOptions());
  }
  if (path) {
    let others;
    try { others = await saveProject(path); } catch (error) { toast.error(String(error)); return false; }
    toast.success(get(_)("alert.saved"));
    await tellAfterSave(path, others);
    return true;
  }
  return false;
}

let told = "";
/** What someone should know after saving. The same news is told once. */
async function tellAfterSave(name, others) {
  if (!isIfcx(name)) return;
  const say = get(_);
  let shapeless = [];
  try { shapeless = (await invoke("get_shapeless")) ?? []; } catch { /* the file itself is saved */ }
  const news = saveNews(others, shapeless).map(({ key, values }) => say(key, { values }));
  const all = news.join("\n");
  if (all !== told) news.forEach((text) => toast.warning(text));
  told = all;
}

function reportHostSave(token, saved) {
  const stillOpen = finishHostSave(token, saved.id ? saved : null);
  if (!saved.id) toast.success(get(_)("docs.downloaded", { values: { name: saved.name } }));
  else if (stillOpen) toast.success(get(_)("docs.savedIn", { values: { name: saved.name } }));
  else toast.success(get(_)("docs.copySaved", { values: { name: saved.name } }));
}

export async function fileSaveAs() {
  const host = getOpenAecHost();
  if (host) {
    const name = await chooseDocsFile({ mode: "save", name: get(hostFileRef)?.name || "project.ofs" });
    if (name === null) return false;
    try {
      const token = projectSaveToken();
      const json = await contentFor(ensureOfsName(name));
      const saved = await writeHostProject(host, json, { name });
      reportHostSave(token, saved);
      await tellAfterSave(saved.name);
      return true;
    } catch (error) {
      toast.error(get(_)("docs.saveAsFailed", { values: { error: error?.message || String(error) } }));
      return false;
    }
  }
  if (!isTauri) {
    toast.error(get(_)("docs.saveBrowserOnly"));
    return false;
  }
  const { save } = await getDialogs();
  const path = await save(saveOptions(get(projectPath)));
  if (path) {
    let others;
    try { others = await saveProject(path); } catch (error) { toast.error(String(error)); return false; }
    toast.success(get(_)("alert.saved"));
    await tellAfterSave(path, others);
    return true;
  }
  return false;
}
