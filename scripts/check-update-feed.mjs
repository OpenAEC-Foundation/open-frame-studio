// Checks what the Windows updater gets: for both installers the feed must name
// the release, its installer must be there, and the signature must hold for
// exactly those bytes and that version with the key built into the app.
//   node scripts/check-update-feed.mjs            the latest release
//   node scripts/check-update-feed.mjs v2026.52.2 that release
import { createHash, createPublicKey, verify } from "node:crypto";
import { readFileSync } from "node:fs";

const REPO = "OpenAEC-Foundation/open-frame-studio";
const CHANNELS = { "windows-user": "_x64_user-setup.exe", "windows-system": "_x64-setup.exe" };
const tag = process.argv[2];
if (tag && !/^v\d+\.\d+\.\d+$/.test(tag)) throw new Error("Usage: check-update-feed.mjs [vYYYY.WW.N]");

const config = JSON.parse(readFileSync(new URL("../src-tauri/tauri.conf.json", import.meta.url), "utf8"));
const lines = (base64) => Buffer.from(base64, "base64").toString("utf8").split(/\r?\n/);
const keyBytes = Buffer.from(lines(config.plugins.updater.pubkey)[1], "base64");
const publicKey = createPublicKey({
  key: Buffer.concat([Buffer.from("302a300506032b6570032100", "hex"), keyBytes.subarray(10)]), format: "der", type: "spki",
});

async function get(url) {
  const response = await fetch(url, { signal: AbortSignal.timeout(120_000) });
  if (!response.ok) throw new Error(`${response.status} ${url}`);
  return Buffer.from(await response.arrayBuffer());
}

async function check(channel, ending) {
  const from = tag ? `download/${tag}` : "latest/download";
  const feed = JSON.parse(await get(`https://github.com/${REPO}/releases/${from}/${channel}.json`));
  const release = `v${feed.version}`;
  if (tag && release !== tag) throw new Error(`the feed names ${release}, not ${tag}`);
  const { url, signature } = feed.platforms["windows-x86_64"];
  if (!url.startsWith(`https://github.com/${REPO}/releases/download/${release}/`) || !url.endsWith(ending))
    throw new Error(`the feed points to ${url}`);
  const installer = await get(url);
  const [, signed, comment, global] = lines(signature);
  const bytes = Buffer.from(signed, "base64");
  const trusted = comment.replace(/^trusted comment: /, "");
  if (!bytes.subarray(2, 10).equals(keyBytes.subarray(2, 10))) throw new Error("signed with another key");
  const message = bytes.subarray(0, 2).toString() === "ED" ? createHash("blake2b512").update(installer).digest() : installer;
  if (!verify(null, message, publicKey, bytes.subarray(10))) throw new Error("the signature does not hold for the installer");
  if (!verify(null, Buffer.concat([bytes.subarray(10), Buffer.from(trusted)]), publicKey, Buffer.from(global, "base64")))
    throw new Error("the signed comment was changed");
  if (!trusted.split(/\s+/).includes(`version:${feed.version}`)) throw new Error(`the signature is not for ${feed.version}: ${trusted}`);
  return `${channel}: ${feed.version}, ${(installer.length / 1e6).toFixed(1)} MB, sha256 ${createHash("sha256").update(installer).digest("hex")}`;
}

const results = await Promise.allSettled(Object.entries(CHANNELS).map(([c, e]) => check(c, e)));
const channels = Object.keys(CHANNELS);
results.forEach((r, i) => console.log(r.status === "fulfilled" ? "ok   " + r.value : `FOUT ${channels[i]}: ${r.reason.message}`));
if (results.some((r) => r.status === "rejected")) process.exit(1);
