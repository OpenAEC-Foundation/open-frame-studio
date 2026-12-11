import test from "node:test";
import assert from "node:assert/strict";
import { startLocale } from "./startLocale.js";

const supported = ["nl", "en", "de", "tr"];
const start = (stored, chosen, languages) => startLocale({ stored, chosen, languages, supported });

test("startLocale: the system's language, not the stored default, starts the app (#20)", () => {
  // every install has "nl" stored as a default nobody chose
  assert.equal(start("nl", false, ["en-US", "en"]), "en");
  assert.equal(start("nl", undefined, ["de-AT"]), "de");
  assert.equal(start("nl", false, ["nl-NL", "en"]), "nl");
});

test("startLocale: a language the app does not have starts it in English, not Dutch", () => {
  assert.equal(start("nl", false, ["lt-LT"]), "en");
  assert.equal(start(undefined, false, []), "en");
  assert.equal(start("nl", false, undefined), "en");
});

test("startLocale: the first of the system's languages the app has wins", () => {
  assert.equal(start("nl", false, ["lt-LT", "tr-TR", "en"]), "tr");
  assert.equal(start("nl", false, ["pl", "ru", "EN-gb"]), "en");
});

test("startLocale: a language the user chose stays, whatever the system says", () => {
  assert.equal(start("nl", true, ["en-US"]), "nl");
  assert.equal(start("TR", true, ["en-US"]), "tr");
  // a choice the app no longer has falls back to the system
  assert.equal(start("fr", true, ["de"]), "de");
});