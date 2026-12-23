import { test } from "node:test";
import assert from "node:assert/strict";
import { saveNews } from "./saveNews.js";

test("after saving only real news is told", () => {
  assert.deepEqual(saveNews({ changed: [], doubleMarks: [] }, []), []);
  assert.deepEqual(saveNews(undefined), []);
});

test("news names at most three and counts the rest", () => {
  const shapeless = ["A", "B", "C", "D", "E"].map((what) => ({ what, reason: "x" }));
  assert.deepEqual(saveNews({ changed: ["kozijn K1"], doubleMarks: ["K1"] }, shapeless), [
    { key: "alert.savedShapeless", values: { list: "A (x), B (x), C (x), +2" } },
    { key: "alert.savedOthers", values: { list: "kozijn K1" } },
    { key: "alert.savedDouble", values: { list: "K1" } },
  ]);
});
