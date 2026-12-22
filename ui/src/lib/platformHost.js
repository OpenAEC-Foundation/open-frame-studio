import { tr } from "./tr.js";
/** OpenAEC SuperCloud Docs bridge for the browser build.
 *
 * The host owns permissions, version conflicts, and storage. OFS only handles
 * IFCX projects and legacy .ofs imports. This module has no browser storage fallback.
 */

const encoder = new TextEncoder();
const decoder = new TextDecoder("utf-8", { fatal: true });

export function getOpenAecHost(target = globalThis.window) {
  const host = target?.openaecHost;
  return host && typeof host.open === "function" && typeof host.save === "function"
    ? host
    : null;
}

export function ensureOfsName(name) {
  const trimmed = String(name || "").trim();
  if (!trimmed) throw new Error(tr("docs.err.nameRequired", "Geef een naam voor het .ifcx-project op"));
  return /\.ifcx$/i.test(trimmed) ? trimmed : trimmed.replace(/\.(?:ofs|ifcx)$/i, "") + ".ifcx";
}

export function decodeOfsBytes(bytes) {
  if (bytes instanceof ArrayBuffer) return decoder.decode(new Uint8Array(bytes));
  if (ArrayBuffer.isView(bytes)) {
    return decoder.decode(new Uint8Array(bytes.buffer, bytes.byteOffset, bytes.byteLength));
  }
  throw new Error(tr("docs.err.unreadable", "Docs leverde geen leesbare .ifcx-bestandsinhoud"));
}

function fileRef(value, readOnly = false) {
  if (!value || typeof value.id !== "string" || !value.id || typeof value.name !== "string" || !value.name) {
    throw new Error(tr("docs.err.badId", "Docs leverde geen geldig bestandskenmerk"));
  }
  return { id: value.id, name: value.name, version: value.version, readOnly: !!readOnly };
}

export async function readHostProject(host, id, version) {
  const file = await host.open(id, version);
  const ref = fileRef(file, file?.readOnly);
  if (!/\.(?:ofs|ifcx)$/i.test(ref.name)) throw new Error(tr("docs.err.onlyOfs", "Alleen .ifcx-projecten kunnen worden geopend"));
  const json = decodeOfsBytes(file.bytes);
  if (/[.]ifcx$/i.test(ref.name) && !JSON.parse(json)?.header?.ifcxVersion) throw new Error("Geen IFCX-project");
  return { json, ref };
}

/** Ignore a late Docs response if the local project changed while it loaded. */
export async function openHostProjectIfCurrent(host, id, version, { captureState, isStateCurrent, apply }) {
  const state = await captureState();
  const file = await readHostProject(host, id, version);
  if (!await isStateCurrent(state)) return false;
  await apply(file);
  return true;
}

export async function listHostProjects(host) {
  if (typeof host.list !== "function") throw new Error(tr("docs.err.noList", "Docs ondersteunt de bestandslijst niet"));
  const files = await host.list();
  if (!Array.isArray(files)) throw new Error(tr("docs.err.badList", "Docs leverde geen geldige bestandslijst"));
  return files.filter((file) => typeof file?.id === "string" && file.id && typeof file.name === "string" && /\.(?:ofs|ifcx)$/i.test(file.name));
}

export async function writeHostProject(host, json, { current = null, name = null } = {}) {
  if (typeof json !== "string") throw new Error(tr("docs.err.noContent", "Projectinhoud ontbreekt"));
  if (current?.readOnly && !name) throw new Error(tr("docs.err.readOnlyVersion", "Deze projectversie is alleen-lezen. Gebruik Opslaan als."));
  if (current && !name && (current.version === undefined || current.version === null)) {
    throw new Error(tr("docs.err.noVersion", "Docs leverde geen versie voor veilig opslaan; gebruik Opslaan als"));
  }
  if (current && !name && !/[.]ifcx$/i.test(current.name)) throw new Error("Gebruik Opslaan als voor dit oude project.");
  const layer = JSON.parse(json);
  if (!layer?.header?.ifcxVersion || !Array.isArray(layer.data) ||
      !layer.data.some(n => n?.attributes?.["openaec::frame::project"])) throw new Error("Geen IFCX-project");
  const options = name
    ? { name: ensureOfsName(name) }
    : current
      ? { id: current.id, expectedVersion: current.version }
      : { name: "project.ifcx" };
  const saved = await host.save(encoder.encode(json), options);
  if (saved?.id === "" && typeof saved.name === "string" && saved.name) {
    // A host without a Docs folder delivers a download with an empty identifier.
    return { id: "", name: saved.name, version: saved.version, readOnly: false };
  }
  return fileRef(saved, false);
}
