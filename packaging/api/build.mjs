// Bundles the headless API (packaging/api/frame-api.mjs) into dist-api/: one ES module for Node 20+ with the WASM core
// next to it. Build the core first (`cd ui && npm run build:wasm`); esbuild comes with the UI's dependencies.
import { copyFileSync, mkdirSync, rmSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const out = join(root, 'dist-api');
const { build } = createRequire(join(root, 'ui/package.json'))('esbuild');

rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
await build({
  entryPoints: [join(root, 'packaging/api/frame-api.mjs')],
  outfile: join(out, 'frame-api.mjs'),
  bundle: true,
  platform: 'node',
  format: 'esm',
  target: 'node20',
  legalComments: 'eof',
  logLevel: 'warning',
});
copyFileSync(join(root, 'ofs-wasm/pkg/ofs_wasm_bg.wasm'), join(out, 'ofs_wasm_bg.wasm'));
console.log(`API gebundeld in ${out}`);
