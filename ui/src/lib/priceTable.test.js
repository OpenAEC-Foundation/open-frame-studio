import test from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import {
  DEFAULT_PRICE_TABLE, RATE_GROUPS, RATE_PATHS, applicablePriceTable, checkRates, draftOf, parseRate,
  priceTableJson, readPriceTable,
} from "./priceTable.js";
import nl from "../locales/nl.json" with { type: "json" };

const copy = (value) => JSON.parse(JSON.stringify(value));
const own = (change) => { const table = copy(DEFAULT_PRICE_TABLE); change(table); return table; };

test("het projecttarief gaat voor dat van de computer, en dat voor de standaard", () => {
  const computer = own((t) => { t.laborRatePerHour = 60; });
  const project = own((t) => { t.laborRatePerHour = 72.5; });
  assert.deepEqual(applicablePriceTable(project, computer), { source: "project", table: project });
  assert.deepEqual(applicablePriceTable(undefined, computer), { source: "computer", table: computer });
  assert.deepEqual(applicablePriceTable(null, null), { source: "standard", table: copy(DEFAULT_PRICE_TABLE) });
  // a stored table that does not read is passed over
  const broken = own((t) => { t.glassPricePerM2 = -1; });
  assert.equal(applicablePriceTable(broken, computer).source, "computer");
  assert.equal(applicablePriceTable(project, broken).source, "project");
  assert.equal(applicablePriceTable(broken, "veel").source, "standard");

  assert.equal(priceTableJson(null, undefined), null);
  assert.deepEqual(JSON.parse(priceTableJson(null, computer)), computer);
  assert.deepEqual(JSON.parse(priceTableJson(project, computer)), project);
});

test("een tarief is een getal van nul of hoger", () => {
  for (const [entered, rate] of [[12.5, 12.5], [0, 0], ["12,50", 12.5], [" 7 ", 7], ["0.15", 0.15], [".5", 0.5], ["3.", 3]]) {
    assert.equal(parseRate(entered), rate, JSON.stringify(entered));
  }
  for (const entered of [-1, "-1", "", " ", "veel", "1e3", "1.2.3", "1 000", NaN, Infinity, null, undefined, true, [], {}]) {
    assert.equal(parseRate(entered), null, String(entered));
  }
});

test("het scherm weigert ongeldige invoer en noemt de velden", () => {
  const draft = draftOf(DEFAULT_PRICE_TABLE);
  assert.deepEqual(Object.keys(draft), RATE_PATHS);
  assert.deepEqual(checkRates(draft), { table: copy(DEFAULT_PRICE_TABLE), invalid: [] });

  draft.laborRatePerHour = "61,25";
  draft["profilePricePerM.woodEiken"] = 33;
  const kept = checkRates(draft).table;
  assert.equal(kept.laborRatePerHour, 61.25);
  assert.equal(kept.profilePricePerM.woodEiken, 33);
  assert.equal(kept.profilePricePerM.woodMeranti, 12.5);

  draft.glassPricePerM2 = -45;
  draft["profilePricePerM.pvc"] = null; // an emptied number field
  draft.roedeHoursPerBar = "x";
  assert.deepEqual(checkRates(draft), { table: null, invalid: ["profilePricePerM.pvc", "glassPricePerM2", "roedeHoursPerBar"] });
  assert.deepEqual(checkRates(undefined).invalid, RATE_PATHS);
});

test("een oudere tabel zonder sierwerk leest met de standaardtarieven", () => {
  const old = own((t) => { t.laborRatePerHour = 48; });
  for (const key of ["roedePricePerM", "roedeHoursPerBar", "trimHoursPerPart", "carvingReliefHoursPerM", "carvingCutoutHoursPerM"]) delete old[key];
  const read = readPriceTable(old);
  assert.equal(read.laborRatePerHour, 48);
  assert.equal(read.roedePricePerM, DEFAULT_PRICE_TABLE.roedePricePerM);
  assert.equal(read.carvingCutoutHoursPerM, DEFAULT_PRICE_TABLE.carvingCutoutHoursPerM);
  assert.deepEqual(readPriceTable(DEFAULT_PRICE_TABLE), copy(DEFAULT_PRICE_TABLE));
  // what is no table, or holds what is no rate, does not read
  for (const stored of [null, undefined, "tabel", 12, [], own((t) => { t.laborRatePerHour = "55"; }),
    own((t) => { t.profilePricePerM.woodVuren = -8; }), own((t) => { t.gasketPricePerM = null; })]) {
    assert.equal(readPriceTable(stored), null, JSON.stringify(stored));
  }
});

test("elk tarief staat één keer op het scherm, met een naam en een eenheid", () => {
  const paths = (table, prefix = "") => Object.entries(table).flatMap(([key, value]) =>
    typeof value === "object" ? paths(value, prefix + key + ".") : [prefix + key]);
  assert.deepEqual([...RATE_PATHS].sort(), paths(DEFAULT_PRICE_TABLE).sort());
  assert.equal(new Set(RATE_PATHS).size, RATE_PATHS.length);
  for (const group of RATE_GROUPS) {
    assert.ok(nl["rates.group." + group.id], group.id);
    for (const rate of group.rates) {
      assert.ok(nl[rate.label], rate.label);
      assert.ok(nl["rates.unit." + rate.unit], rate.unit);
    }
  }
});

const wasmFile = new URL("../../public/wasm/ofs_wasm_bg.wasm", import.meta.url);
test("de rekenkern rekent met de tabel die meegaat", { skip: !existsSync(wasmFile) && "ofs-wasm is niet gebouwd" }, async () => {
  const wasm = await import("../../public/wasm/ofs_wasm.js");
  wasm.initSync({ module: readFileSync(wasmFile) });
  // the standard rates of the screen are those of the core
  assert.deepEqual(JSON.parse(wasm.default_price_table()), copy(DEFAULT_PRICE_TABLE));

  wasm.new_project("Tarieven", "P1");
  wasm.create_kozijn("Test", "T01", 900, 1400);
  const total = (json) => JSON.parse(wasm.project_costs(json))[0];
  const standard = total(undefined);
  assert.ok(standard.totalCost > 0);
  assert.equal(total(null).totalCost, standard.totalCost);

  const computer = own((t) => { t.laborRatePerHour += 10; });
  const dearer = total(priceTableJson(null, computer));
  assert.ok(Math.abs(dearer.totalCost - standard.totalCost - 10 * standard.laborHours) < 1e-9);

  // rates of the project's own travel in its file and go before the computer's
  const project = own((t) => { t.glassPricePerM2 *= 2; });
  wasm.set_project_price_table(JSON.stringify(project));
  const saved = JSON.parse(wasm.save_project_json());
  assert.deepEqual(saved.priceTable, project);
  const doubled = total(priceTableJson(saved.priceTable, computer));
  assert.ok(Math.abs(doubled.totalCost - standard.totalCost - standard.glassCost) < 1e-9);
  assert.equal(total(undefined).totalCost, doubled.totalCost);

  // an invalid table is refused and leaves the project as it was
  assert.throws(() => wasm.set_project_price_table(JSON.stringify(own((t) => { t.glassPricePerM2 = -1; }))));
  assert.throws(() => wasm.project_costs("{}"));
  assert.deepEqual(JSON.parse(wasm.get_project()).priceTable, project);

  wasm.set_project_price_table(undefined);
  assert.equal("priceTable" in JSON.parse(wasm.save_project_json()), false);
  assert.equal(total(undefined).totalCost, standard.totalCost);
});
