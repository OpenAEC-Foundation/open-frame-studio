// The library a company shares between its computers. Every computer keeps its
// own lists and the state of the last time it synchronised (the base); with the
// shared file those three say what was changed here, there, or in both places.
// Nothing is thrown away without a choice of the user: a change on both sides
// and an entry removed here are put to them.

export const SCHEMA = "ofs-bedrijfsbibliotheek/1";
export const CHANGED = "bibliotheek_gewijzigd";

const named = (entry) => String(entry?.name ?? "").trim();
/** What is shared: lists with a key per entry, or one value for everybody. */
export const KINDS = {
  profileSets: { id: named },
  finishes: { id: named },
  edgeSets: { id: named },
  ornaments: { id: (entry) => String(entry?.id ?? "") },
  articles: { id: (entry) => (entry?.type && entry?.product ? `${entry.type}|${entry.product}` : "") },
  prices: { single: true },
};

const stable = (value) => Array.isArray(value) ? `[${value.map((v) => stable(v === undefined ? null : v)).join(",")}]`
  : value && typeof value === "object"
    ? `{${Object.keys(value).filter((k) => value[k] !== undefined).sort().map((k) => JSON.stringify(k) + ":" + stable(value[k])).join(",")}}`
    : JSON.stringify(value);

/** A short mark of a value, equal for the same content. */
export function mark(value) {
  let a = 0xdeadbeef, b = 0x41c6ce57;
  for (const char of stable(value)) {
    const code = char.codePointAt(0);
    a = Math.imul(a ^ code, 2654435761);
    b = Math.imul(b ^ code, 1597334677);
  }
  a = Math.imul(a ^ (a >>> 16), 2246822507) ^ Math.imul(b ^ (b >>> 13), 3266489909);
  b = Math.imul(b ^ (b >>> 16), 2246822507) ^ Math.imul(a ^ (a >>> 13), 3266489909);
  return (4294967296 * (2097151 & b) + (a >>> 0)).toString(36);
}

const own = (object, key) => (object && Object.hasOwn(object, key) ? object[key] : undefined);
const record = () => Object.create(null);

/** The lists of this computer, by their key. */
function indexed(kind, value) {
  const out = record();
  if (KINDS[kind].single) {
    if (value !== null && value !== undefined) out.value = value;
    return out;
  }
  for (const entry of Array.isArray(value) ? value : []) {
    const id = KINDS[kind].id(entry);
    if (id) out[id] = entry;
  }
  return out;
}

export function parseLibrary(text) {
  const file = typeof text === "string" ? JSON.parse(text) : text;
  if (file?.schema !== SCHEMA || !Number.isSafeInteger(file.rev) || file.rev < 1 || typeof file.items !== "object" || !file.items)
    throw new Error("Dit bestand is geen OFS-bedrijfsbibliotheek");
  return file;
}

/**
 * Brings the lists of this computer (`local`), the base of the last time and
 * the shared file (`remote`, or null for none) together.
 * `choices` holds "company" or "own" per "kind/id" the user decided on;
 * `readOnly` only takes over.
 */
export function mergeLibrary({ local, base, remote, choices = {}, readOnly = false }) {
  const nextLocal = {}, nextBase = {}, items = {}, conflicts = [];
  const counts = { taken: 0, given: 0 };
  let changed = false;
  for (const kind of Object.keys(KINDS)) {
    const here = indexed(kind, local[kind]);
    const there = own(remote?.items, kind) ?? {};
    const last = own(base, kind) ?? {};
    const result = record(), marks = record(), shared = Object.assign(record(), there);
    const order = [...new Set([...Object.keys(here), ...Object.keys(there)])];
    for (const id of [...order, ...Object.keys(last).filter((k) => !order.includes(k))]) {
      const mine = own(here, id), theirs = own(there, id), before = own(last, id);
      const gone = !theirs || theirs.deleted === true;
      const mineMark = mine === undefined ? null : mark(mine);
      const theirMark = gone ? null : mark(theirs.data);
      const keep = () => { if (mine !== undefined) result[id] = mine; if (before !== undefined) marks[id] = before; };
      const take = () => {
        if (!gone) { result[id] = theirs.data; marks[id] = theirMark; }
        counts.taken += 1;
      };
      const give = () => {
        if (readOnly) { keep(); return; }
        shared[id] = mine === undefined ? { deleted: true } : { data: mine };
        if (mine !== undefined) { result[id] = mine; marks[id] = mineMark; }
        counts.given += 1;
        changed = true;
      };
      if (mineMark === theirMark) {
        if (mine !== undefined) { result[id] = mine; marks[id] = mineMark; }
        continue;
      }
      const changedHere = mineMark !== (before ?? null);
      const changedThere = theirMark !== (before ?? null);
      const choice = own(choices, `${kind}/${id}`);
      if (choice === "company") take();
      else if (choice === "own") give();
      else if (!changedHere) take();
      // removed here only: the user says whether that holds for everybody
      else if (!changedThere && mine !== undefined) give();
      else if (!changedThere && readOnly) keep();
      else {
        keep();
        conflicts.push({ kind, id, here: mine !== undefined, there: !gone });
      }
    }
    // the order of this computer stays, what is new comes after it
    nextLocal[kind] = KINDS[kind].single ? (result.value ?? null)
      : order.filter((id) => id in result).map((id) => result[id]);
    nextBase[kind] = { ...marks };
    if (Object.keys(shared).length) items[kind] = shared;
  }
  const file = changed ? { schema: SCHEMA, rev: (remote?.rev ?? 0) + 1, items } : null;
  return { local: nextLocal, base: nextBase, file, conflicts, ...counts };
}

/**
 * One full round: read, merge, write, and read again when another computer was
 * first. `io` has `read()` (text or null) and `write(text, expectedRev)`.
 */
export async function syncLibrary(io, state) {
  for (let attempt = 0; attempt < 5; attempt++) {
    const text = await io.read();
    const remote = text ? parseLibrary(text) : null;
    const merged = mergeLibrary({ ...state, remote });
    if (!merged.file) return merged;
    try {
      await io.write(JSON.stringify(merged.file), remote?.rev ?? null);
      return merged;
    } catch (error) {
      if (!String(error?.message ?? error).includes(CHANGED)) throw error;
    }
  }
  throw new Error("De bedrijfsbibliotheek is druk in gebruik. Probeer het zo weer.");
}
