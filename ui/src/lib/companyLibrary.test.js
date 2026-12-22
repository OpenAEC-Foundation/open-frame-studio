import test from "node:test";
import assert from "node:assert/strict";
import { CHANGED, SCHEMA, mark, mergeLibrary, parseLibrary, syncLibrary } from "./companyLibrary.js";

const set = (name, width) => ({ name, width });
const names = (list) => list.map((s) => `${s.name}:${s.width}`);

/** A shared file two computers use. */
function share() {
  let text = null;
  return {
    get file() { return text && JSON.parse(text); },
    read: async () => text,
    write: async (next, expected) => {
      if ((text ? JSON.parse(text).rev : null) !== expected) throw new Error(CHANGED);
      text = next;
    },
  };
}
async function round(io, computer, options = {}) {
  const merged = await syncLibrary(io, { ...computer, ...options });
  Object.assign(computer, { local: merged.local, base: merged.base });
  return merged;
}

test("two computers get each other's entries, changes and prices", async () => {
  const io = share();
  const a = { local: { profileSets: [set("67", 67)], prices: { glass: 60 } }, base: {} };
  const b = { local: { profileSets: [set("90", 90)] }, base: {} };
  assert.equal((await round(io, a)).given, 2);
  const first = await round(io, b);
  assert.deepEqual([first.taken, first.given], [2, 1]);
  assert.deepEqual(names(b.local.profileSets), ["90:90", "67:67"]);
  assert.deepEqual(b.local.prices, { glass: 60 });
  await round(io, a);
  assert.deepEqual(names(a.local.profileSets), ["67:67", "90:90"]);
  // a change on one side goes over, nothing is asked
  b.local.profileSets[1] = set("67", 68);
  assert.deepEqual((await round(io, b)).conflicts, []);
  await round(io, a);
  assert.deepEqual(names(a.local.profileSets), ["67:68", "90:90"]);
  // nothing new: the file is left alone
  const rev = io.file.rev;
  assert.equal((await round(io, a)).file, null);
  assert.equal(io.file.rev, rev);
});

test("a change on both sides is put to the user and loses nothing", async () => {
  const io = share();
  const a = { local: { finishes: [set("RAL", 1)] }, base: {} }, b = { local: {}, base: {} };
  await round(io, a);
  await round(io, b);
  a.local.finishes[0] = set("RAL", 2);
  b.local.finishes[0] = set("RAL", 3);
  await round(io, a);
  const clash = await round(io, b);
  assert.deepEqual(clash.conflicts, [{ kind: "finishes", id: "RAL", here: true, there: true }]);
  assert.deepEqual(names(b.local.finishes), ["RAL:3"]);
  assert.equal((await round(io, b)).conflicts.length, 1, "it stays until there is a choice");
  await round(io, b, { choices: { "finishes/RAL": "own" } });
  await round(io, a);
  assert.deepEqual(names(a.local.finishes), ["RAL:3"]);
});

test("an entry removed here goes away for everybody only when the user says so", async () => {
  const io = share();
  const a = { local: { edgeSets: [set("spouw", 1), set("negge", 2)] }, base: {} }, b = { local: {}, base: {} };
  await round(io, a);
  await round(io, b);
  a.local.edgeSets = [];
  const asked = await round(io, a);
  assert.deepEqual(asked.conflicts.map((c) => [c.id, c.here, c.there]), [["spouw", false, true], ["negge", false, true]]);
  await round(io, a, { choices: { "edgeSets/spouw": "own", "edgeSets/negge": "company" } });
  assert.deepEqual(names(a.local.edgeSets), ["negge:2"]);
  await round(io, b);
  assert.deepEqual(names(b.local.edgeSets), ["negge:2"]);
  // the same name can be made again later
  b.local.edgeSets.push(set("spouw", 5));
  await round(io, b);
  await round(io, a);
  assert.deepEqual(names(a.local.edgeSets), ["negge:2", "spouw:5"]);
});

test("a computer that only takes over never writes, and keeps its own entries", async () => {
  const io = share();
  const a = { local: { profileSets: [set("67", 67)] }, base: {} }, b = { local: { profileSets: [set("eigen", 1)] }, base: {} };
  await round(io, a);
  const rev = io.file.rev;
  await round(io, b, { readOnly: true });
  assert.equal(io.file.rev, rev);
  assert.deepEqual(names(b.local.profileSets), ["eigen:1", "67:67"]);
});

test("when another computer is first, the merge starts again from its file", async () => {
  const io = share();
  const a = { local: { profileSets: [set("a", 1)] }, base: {} }, b = { local: { profileSets: [set("b", 1)] }, base: {} };
  let raced = false;
  const busy = { read: io.read, write: async (text, expected) => {
    if (!raced) { raced = true; await round(io, b); }
    return io.write(text, expected);
  } };
  await round(busy, a);
  assert.deepEqual(Object.keys(io.file.items.profileSets).sort(), ["a", "b"]);
  await assert.rejects(syncLibrary({ read: io.read, write: async () => { throw new Error("schijf vol"); } }, { local: { profileSets: [set("c", 1)] }, base: {} }), /schijf vol/);
});

test("odd names and files do no harm", () => {
  const merged = mergeLibrary({ local: { profileSets: [set("__proto__", 1), set("constructor", 2), {}] }, base: {}, remote: null });
  assert.deepEqual(names(merged.local.profileSets), ["__proto__:1", "constructor:2"]);
  assert.throws(() => parseLibrary("{}"), /geen OFS/);
  assert.equal(parseLibrary({ schema: SCHEMA, rev: 1, items: {} }).rev, 1);
  assert.equal(mark({ a: 1, b: [2] }), mark({ b: [2], a: 1 }));
  assert.notEqual(mark({ a: 1 }), mark({ a: 2 }));
});
