import { panelLabel } from "./labels.js";

const layoutTypes = { glas: "fixed_glass", deur: "door", paneel: "panel", rooster: "ventilation" };
const openings = { draai: "turn", draaikiep: "turn_tilt", valraam: "tilt", uitzet: "top_hung",
  tuimel: "bottom_hung", taats: "pivot", schuif: "sliding", hefschuif: "lift_slide", verticaalschuif: "sash_window" };

function fields(node) {
  if (node.kind === "split") return node.children.flatMap(child => fields(child.node));
  const v = node.vulling;
  if (v.type === "buiten") return [];
  return [v.type === "raam" ? openings[v.openType] || "turn" : layoutTypes[v.type]];
}

function materialName(t, material) {
  const key = typeof material === "string" ? material : material?.wood || Object.keys(material || {})[0];
  return key ? t("material." + (key === "wood_aluminum" ? "woodAluminum" : key)) : "";
}

const unique = values => [...new Set(values.filter(Boolean))].join(", ");
const positive = value => Number.isFinite(value) && value > 0;
const qty = items => items.reduce((sum, item) => sum + item.quantity, 0);

// Both backends return one production record per frame in project order.
// Never join on mark alone (copied frames can share a mark).
import {glassCheck} from "./sectionAudit.js";
import {routingCheck,berduLeaf} from "./supplierSections.js";
export function scheduleRows(frames, data, t) {
  const marks = new Map();
  const normalized = frames.map(k => k.mark.trim().toLowerCase());
  normalized.forEach(key => marks.set(key, (marks.get(key) || 0) + 1));
  return frames.map((k, i) => {
    const p = data?.[i];
    const valid = data?.length === frames.length && p?.kozijnMark === k.mark && p.kozijnName === k.name
      && (!p.kozijnId || p.kozijnId === k.id);
    const production = valid ? p : null;
    const glass = production?.glassList || [];
    const panels = production?.panelList || [];
    const cuts = production?.cutList || [];
    const types = k.layout ? fields(k.layout) : k.cells.map(c => c.panelType);
    const counts = new Map();
    for (const type of types) counts.set(type, (counts.get(type) || 0) + 1);
    const summary = [...counts].map(([type,n]) => n + "× " + panelLabel(t,type)).join(", ");
    const material = materialName(t, k.frame.material);
    const issues = new Set();
    const routing=routingCheck(k),leaf=berduLeaf(k);
    if(k.frame.profile?.id==="provix-bu-4"||k.frame.profile?.id==="ofs-vast-stijl")
      for(const check of glassCheck(k))if(!check.ok)issues.add(check.what);
    if(routing.issue)issues.add(routing.issue);
    for(const note of routing.notes??[])issues.add(note);
    if(leaf&&!leaf.standard)issues.add("Berdu · deurmaat buiten maattabel");
    if(k.frame.profile?.id?.startsWith("berdu-")&&!leaf)issues.add("Berdu · controleer binnenkozijn en enkel deurvak");
    if (!normalized[i]) issues.add(t("schedule.noMark"));
    else if (marks.get(normalized[i]) > 1) issues.add(t("schedule.duplicate"));
    if (k.frame.sillProfile?.id==="ofs-vast-voet" && !k.frame.bottomProfile) {
      const stop=k.frame.frameDepth-(k.frame.profileSnapshot?.sponningDiepte??51);
      const exceeds=k.cells?.some(cell=>stop+4+(cell.glazing?.thicknessMm??24)+
        (cell.glaslat?.widthMm||k.frame.profileSnapshot?.glaslatBreedte||15)>106);
      if(exceeds)issues.add("Controleer de onderdorpel · glas, rubbers en glaslat raken de opstand");
    }
    if (!positive(k.frame.outerWidth) || !positive(k.frame.outerHeight)) issues.add(t("schedule.size"));
    if (!types.length || (!k.layout && types.length !== k.grid.columns.length * k.grid.rows.length))
      issues.add(t("schedule.layout"));
    if (k.recoveredFromIfc) issues.add(t("schedule.ifc"));
    if (k.ornaments?.length) issues.add(t("schedule.decor"));
    if (!production) issues.add(t(data == null ? "schedule.busy" : "schedule.failed"));
    if (cuts.some(item => !positive(item.grossLengthMm))) issues.add(t("schedule.blank"));
    for (const item of glass) {
      if (item.productionReady === false || item.productionIssue)
        issues.add(item.pieceId + " · " + (item.productionIssue || t("schedule.glass")));
      if (!item.glassType?.trim() || !positive(item.ugValue)) issues.add(t("schedule.spec"));
    }
    const fillings = unique([...glass.map(g => g.glassType), ...panels.map(a => a.panelType)]);
    const ug = [...new Set(glass.map(g => g.ugValue).filter(positive))];
    const details = [k.mark, k.name, k.interior?"binnenkozijn":"buitenkozijn", material, summary, fillings, k.frame.profile?.name,
      ...cuts.map(c => c.profileName), ...issues].join(" ").toLowerCase();
    return { k, material, summary, fillings, ug, issues: [...issues], details, production,
      cells: types.length, panes: production ? qty(glass) : null, panels: production ? qty(panels) : null,
      cuts: production ? qty(cuts) : null,
      area: production ? glass.reduce((sum,g) => sum + g.areaM2 * g.quantity, 0) : null };
  });
}

export function scheduleCsv(headers, rows) {
  const quote = value => {
    let text = String(value ?? "");
    if (typeof value === "string" && /^\s*[=+\-@]/.test(text)) text = "'" + text;
    return '"' + text.replaceAll('"', '""') + '"';
  };
  return "\uFEFF" + [headers, ...rows].map(row => row.map(quote).join(";")).join("\r\n");
}
