import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import * as wasm from "../../public/wasm/ofs_wasm.js";

wasm.initSync({ module: readFileSync(new URL("../../public/wasm/ofs_wasm_bg.wasm", import.meta.url)) });
const docs = fileURLToPath(new URL("../../../docs/", import.meta.url));
const projects = readdirSync(docs, { recursive: true }).filter(name => name.endsWith(".ofs"));
assert.ok(projects.length > 0);

for (const name of projects) {
  test("Migrate and reopen " + name, () => {
    const original = readFileSync(join(docs, name), "utf8");
    const expected = JSON.parse(wasm.open_project_json(original));
    const text = wasm.convert_project_ifcx(original);
    const layer = JSON.parse(text);
    assert.ok(layer.imports.some(i => i.uri.endsWith("/v2026.52.1/openaec.ifcx")));
    assert.equal(layer.data.filter(n => n.attributes?.["openaec::frame::project"]).length, 1);
    if (expected.kozijnen.length) {
      assert.ok(layer.data.some(n => n.attributes?.["usd::usdgeom::mesh"]?.points.length));
    }
    assert.deepEqual(JSON.parse(wasm.open_project_json(text)), expected);
    assert.equal(wasm.save_project_ifcx(), text);
  });
}

test("Recovery conversion leaves the current editor untouched", () => {
  wasm.new_project("Current", "1");
  const current = wasm.get_project();
  const copy = wasm.convert_project_ifcx(readFileSync(join(docs, projects[0]), "utf8"));
  assert.equal(wasm.get_project(), current);
  assert.equal(wasm.convert_project_ifcx(copy), copy);
});
