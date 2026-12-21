/**
 * The rates of the cost estimate (ofs-core `calculation::PriceTable`).
 *
 * A computer has rates of its own, kept with the app settings; a project can
 * carry rates of its own in its file. The table that applies is the
 * project's, else the computer's, else the standard one.
 */

/** Mirror of `PriceTable::default()`; a test holds it to the core. */
export const DEFAULT_PRICE_TABLE = Object.freeze({
  profilePricePerM: Object.freeze({
    woodMeranti: 12.5,
    woodAccoya: 22,
    woodVuren: 8,
    woodEiken: 30,
    aluminum: 18,
    pvc: 10,
    woodAluminum: 28,
  }),
  glassPricePerM2: 45,
  hardwareCostPerCell: 85,
  panelPricePerM2: 55,
  gasketPricePerM: 1.5,
  laborRatePerHour: 55,
  surfaceTreatmentPerM2: 18,
  roedePricePerM: 4,
  roedeHoursPerBar: 0.15,
  trimHoursPerPart: 0.75,
  carvingReliefHoursPerM: 1.5,
  carvingCutoutHoursPerM: 0.5,
});

/**
 * The rates as the screen shows them: in groups, each with the unit it is
 * in. A rate is named by its path in the table; its label is
 * `rates.<last part of the path>`, its unit `rates.unit.<unit>`.
 */
export const RATE_GROUPS = Object.freeze([
  { id: "wood", rates: [
    ["profilePricePerM.woodMeranti", "perM"],
    ["profilePricePerM.woodAccoya", "perM"],
    ["profilePricePerM.woodVuren", "perM"],
    ["profilePricePerM.woodEiken", "perM"],
  ] },
  { id: "systems", rates: [
    ["profilePricePerM.aluminum", "perM"],
    ["profilePricePerM.pvc", "perM"],
    ["profilePricePerM.woodAluminum", "perM"],
  ] },
  { id: "materials", rates: [
    ["glassPricePerM2", "perM2"],
    ["panelPricePerM2", "perM2"],
    ["hardwareCostPerCell", "perCell"],
    ["gasketPricePerM", "perM"],
    ["surfaceTreatmentPerM2", "perM2"],
  ] },
  { id: "labor", rates: [
    ["laborRatePerHour", "perHour"],
  ] },
  { id: "ornament", rates: [
    ["roedePricePerM", "perM"],
    ["roedeHoursPerBar", "hoursPerBar"],
    ["trimHoursPerPart", "hoursPerPart"],
    ["carvingReliefHoursPerM", "hoursPerM"],
    ["carvingCutoutHoursPerM", "hoursPerM"],
  ] },
].map((group) => Object.freeze({
  id: group.id,
  rates: Object.freeze(group.rates.map(([path, unit]) => Object.freeze({ path, unit, label: "rates." + path.split(".").pop() }))),
})));

export const RATE_PATHS = Object.freeze(RATE_GROUPS.flatMap((group) => group.rates.map((rate) => rate.path)));

function at(table, path) {
  let value = table;
  for (const part of path.split(".")) value = value?.[part];
  return value;
}

function put(table, path, value) {
  const parts = path.split(".");
  let target = table;
  for (const part of parts.slice(0, -1)) target = target[part] ??= {};
  target[parts.at(-1)] = value;
}

/**
 * A rate someone entered: a number that is not negative, typed with a point
 * or a comma. Anything else (empty, text, negative, endless) is `null`.
 */
export function parseRate(value) {
  if (typeof value === "string") {
    const text = value.trim().replace(",", ".");
    if (!/^\d+(\.\d*)?$|^\.\d+$/.test(text)) return null;
    value = Number(text);
  }
  return typeof value === "number" && Number.isFinite(value) && value >= 0 ? value : null;
}

/**
 * A table that was stored (in the settings or a project file). A rate it
 * does not have yet reads with the standard one, so that a table from before
 * the ornamental work still reads; a table with a rate that is no rate, or
 * something that is no table at all, is `null`.
 */
export function readPriceTable(stored) {
  if (!stored || typeof stored !== "object" || Array.isArray(stored)) return null;
  const table = {};
  for (const path of RATE_PATHS) {
    const own = at(stored, path);
    const rate = own === undefined ? at(DEFAULT_PRICE_TABLE, path) : typeof own === "number" ? parseRate(own) : null;
    if (rate === null) return null;
    put(table, path, rate);
  }
  return table;
}

/** The fields of the screen for a table: every rate by its path. */
export function draftOf(table) {
  return Object.fromEntries(RATE_PATHS.map((path) => [path, at(table, path)]));
}

/**
 * Check what was entered on the screen. `table` is the table to keep, or
 * `null` when a rate was refused; `invalid` names the refused rates.
 */
export function checkRates(draft) {
  const table = {};
  const invalid = [];
  for (const path of RATE_PATHS) {
    const rate = parseRate(draft?.[path]);
    if (rate === null) invalid.push(path);
    else put(table, path, rate);
  }
  return { table: invalid.length ? null : table, invalid };
}

/**
 * The table that applies and where it comes from: the project's own, else
 * that of the computer, else the standard one. A stored table that does not
 * read is passed over.
 */
export function applicablePriceTable(projectTable, computerTable) {
  const project = readPriceTable(projectTable);
  if (project) return { source: "project", table: project };
  const computer = readPriceTable(computerTable);
  if (computer) return { source: "computer", table: computer };
  return { source: "standard", table: readPriceTable(DEFAULT_PRICE_TABLE) };
}

/**
 * The `priceTableJson` to hand the cost commands: the table that applies,
 * or `null` for the standard rates.
 */
export function priceTableJson(projectTable, computerTable) {
  const { source, table } = applicablePriceTable(projectTable, computerTable);
  return source === "standard" ? null : JSON.stringify(table);
}
