// Open Frame Studio without a window: the Rust core of the app (ofs-wasm, the same core as the browser build) as JSON
// operations for other programs, such as the SuperCloud API (app open_frame) or a script.
//
//   node frame-api.mjs --list
//   echo '{"operation":"thermal","input":{"kozijnen":[{"template":"single_turn_tilt","width":900,"height":1400}]}}' | node frame-api.mjs
//
// The answer is one JSON object on stdout: {"ok":true,"result":...} or {"ok":false,"error":{"code","message"}}. The
// input is a saved project (`project`, the content of a .ofs file) or a list of frames to start a new project with
// (`kozijnen`: template, width and height in mm, optionally name and mark). Nothing is read from or written to disk.
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import init, * as core from '../../ofs-wasm/pkg/ofs_wasm.js';
import ui from '../../ui/package.json' with { type: 'json' };

export const VERSION = ui.version;

const MAX_INPUT = 8 * 1024 * 1024;
const MAX_FRAMES = 200;

export const TEMPLATES = [
  { id: 'single_turn_tilt', label: 'Draaikiepraam' },
  { id: 'double_turn_tilt', label: 'Dubbel draaikiepraam' },
  { id: 'sliding_door', label: 'Schuifpui' },
  { id: 'front_door', label: 'Voordeur' },
  { id: 'klapraam', label: 'Klapraam' },
  { id: 'hefschuif', label: 'Hefschuifpui' },
  { id: 'pivot', label: 'Taatsraam' },
  { id: 'stolp', label: 'Stolpraam' },
  { id: 'fixed', label: 'Vast kozijn' },
];

class ApiError extends Error {
  constructor(code, message) {
    super(message);
    this.code = code;
  }
}

const isRecord = (value) => value !== null && typeof value === 'object' && !Array.isArray(value);

/** Call the core; it returns JSON text or throws a message. */
function call(fn, ...args) {
  let text;
  try {
    text = fn(...args);
  } catch (error) {
    throw new ApiError('core_error', String(error?.message ?? error));
  }
  return typeof text === 'string' && text ? JSON.parse(text) : text;
}

/** Load the project of the input into the core: a saved project, or a new one with the given frames. */
export function loadProject(input = {}) {
  if (!isRecord(input)) throw new ApiError('invalid_input', 'The input must be an object.');
  if (isRecord(input.project)) return call(core.open_project_json, JSON.stringify(input.project));
  if (!Array.isArray(input.kozijnen) || input.kozijnen.length === 0) {
    throw new ApiError('invalid_input', 'Give a saved project in "project" or frames in "kozijnen".');
  }
  if (input.kozijnen.length > MAX_FRAMES) throw new ApiError('invalid_input', `At most ${MAX_FRAMES} frames.`);
  call(core.new_project, String(input.name ?? 'API').slice(0, 140), String(input.number ?? '').slice(0, 140));
  input.kozijnen.forEach((frame, index) => {
    if (!isRecord(frame)) throw new ApiError('invalid_input', `Frame ${index + 1} must be an object.`);
    const width = Number(frame.width);
    const height = Number(frame.height);
    if (!(width >= 200 && width <= 12000 && height >= 200 && height <= 6000)) {
      throw new ApiError('invalid_input', `Frame ${index + 1}: width 200–12000 mm and height 200–6000 mm.`);
    }
    const template = String(frame.template ?? 'fixed');
    if (!TEMPLATES.some((t) => t.id === template)) throw new ApiError('invalid_input', `Frame ${index + 1}: unknown template ${template}.`);
    const created = call(core.create_kozijn_from_template, template, width, height, frame.sjabloon ? String(frame.sjabloon) : undefined);
    if (frame.mark || frame.name) {
      const project = call(core.save_project_json);
      const k = project.kozijnen.find((item) => item.id === created.id);
      if (k) {
        if (frame.mark) k.mark = String(frame.mark).slice(0, 40);
        if (frame.name) k.name = String(frame.name).slice(0, 140);
        call(core.open_project_json, JSON.stringify(project));
      }
    }
  });
  return call(core.get_project);
}

const frames = () => call(core.get_all_kozijnen);
const perFrame = (fn) => frames().map((k) => ({ id: k.id, mark: k.mark, name: k.name, result: call(fn, k.id) }));

const projectInput = {
  type: 'object',
  description: 'A saved project ("project", the content of a .ofs file) or frames for a new project ("kozijnen").',
  properties: {
    project: { type: 'object', description: 'The content of a .ofs file.' },
    kozijnen: {
      type: 'array',
      items: {
        type: 'object',
        properties: {
          template: { type: 'string', enum: TEMPLATES.map((t) => t.id) },
          width: { type: 'number', description: 'mm, 200–12000' },
          height: { type: 'number', description: 'mm, 200–6000' },
          mark: { type: 'string' },
          name: { type: 'string' },
        },
        required: ['width', 'height'],
      },
    },
  },
};

const withNumber = (name, description) => ({ ...projectInput, properties: { ...projectInput.properties, [name]: { type: 'number', description } } });

export const operations = {
  templates: {
    description: 'The frame templates for "kozijnen".',
    inputSchema: { type: 'object', properties: {} },
    needsProject: false,
    run: () => TEMPLATES,
  },
  frames: {
    description: 'The frames of the project with their mark, name, sizes, material and number of cells.',
    inputSchema: projectInput,
    run: () => frames().map((k) => ({ id: k.id, mark: k.mark, name: k.name, widthMm: k.frame?.outerWidth ?? null, heightMm: k.frame?.outerHeight ?? null, material: k.frame?.material ?? null, cells: k.cells?.length ?? 0 })),
  },
  project: {
    description: 'The whole project as a .ofs document (for example to save frames made from templates).',
    inputSchema: projectInput,
    run: () => call(core.save_project_json),
  },
  thermal: {
    description: 'The thermal transmittance Uw per frame (EN ISO 10077-1).',
    inputSchema: projectInput,
    run: () => perFrame(core.calculate_thermal),
  },
  energy: {
    description: 'The energy check of the project against a maximum Uw (W/m²K, default 1.65).',
    inputSchema: withNumber('maxUw', 'W/m²K'),
    run: (input) => call(core.get_project_energy, Number(input.maxUw ?? 1.65)),
  },
  production: {
    description: 'Production data of the project: members, profiles, glass and hardware per frame.',
    inputSchema: projectInput,
    run: () => call(core.get_production_data_project),
  },
  cut_list: {
    description: 'The optimised cut list for the frame members on stock lengths (mm, default 5800).',
    inputSchema: withNumber('stockLengthMm', 'mm'),
    run: (input) => call(core.optimize_project_cut_list, input.stockLengthMm === undefined ? undefined : Number(input.stockLengthMm)),
  },
  plausibility: {
    description: 'An indicative plausibility check of the project for a wind pressure (Pa, default 800).',
    inputSchema: withNumber('windPressurePa', 'Pa'),
    run: (input) => call(core.get_project_plausibility, Number(input.windPressurePa ?? 800)),
  },
  certification: {
    description: 'Which CE, SKH and KOMO requirements each frame meets.',
    inputSchema: projectInput,
    run: () => perFrame(core.check_certification),
  },
  circularity: {
    description: 'The circularity of the project: materials, recyclability and detachability.',
    inputSchema: projectInput,
    run: () => call(core.get_project_circularity),
  },
  purchase_orders: {
    description: 'Purchase orders per supplier for profiles, glass and hardware.',
    inputSchema: projectInput,
    run: () => call(core.generate_purchase_orders),
  },
};

let ready;
/** The WASM core, once (next to this file in the bundle, else the package built by wasm-pack). */
function load() {
  ready ??= (async () => {
    const local = fileURLToPath(new URL('ofs_wasm_bg.wasm', import.meta.url));
    const path = process.env.OFS_WASM ?? (existsSync(local) ? local : fileURLToPath(new URL('../../ofs-wasm/pkg/ofs_wasm_bg.wasm', import.meta.url)));
    await init({ module_or_path: readFileSync(path) });
  })();
  return ready;
}

export function list() {
  return Object.entries(operations).map(([name, op]) => ({ name, description: op.description, inputSchema: op.inputSchema }));
}

export async function run(name, input = {}) {
  const op = Object.hasOwn(operations, name) ? operations[name] : null;
  if (!op) throw new ApiError('unknown_operation', `Unknown operation: ${name}`);
  await load();
  if (op.needsProject !== false) loadProject(input);
  return op.run(isRecord(input) ? input : {});
}

async function readStdin() {
  const chunks = [];
  let size = 0;
  for await (const chunk of process.stdin) {
    size += chunk.length;
    if (size > MAX_INPUT) throw new ApiError('too_large', 'The input is larger than 8 MiB.');
    chunks.push(chunk);
  }
  return Buffer.concat(chunks).toString('utf8');
}

async function main() {
  if (process.argv.includes('--list')) return { ok: true, result: list() };
  if (process.argv.includes('--version')) return { ok: true, result: { version: VERSION } };
  let request;
  try {
    request = JSON.parse(await readStdin());
  } catch (error) {
    if (error instanceof ApiError) throw error;
    throw new ApiError('invalid_json', 'The request is not valid JSON.');
  }
  if (!isRecord(request) || typeof request.operation !== 'string') throw new ApiError('invalid_input', 'Give {"operation": ..., "input": {...}}.');
  return { ok: true, version: VERSION, result: await run(request.operation, request.input ?? {}) };
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  console.log = console.info = console.warn = (...args) => process.stderr.write(args.join(' ') + '\n');
  main()
    .then((answer) => process.stdout.write(JSON.stringify(answer)))
    .catch((error) => process.stdout.write(JSON.stringify({ ok: false, error: { code: error.code ?? 'error', message: String(error.message ?? error).slice(0, 2000) } })));
}
