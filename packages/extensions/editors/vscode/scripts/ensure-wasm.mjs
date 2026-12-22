import { existsSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const here = path.dirname(fileURLToPath(import.meta.url));
const wasmJs = path.join(here, '..', 'wasm', 'open_colors_wasm.js');

if (existsSync(wasmJs)) process.exit(0);

const makefile = path.join(
  here,
  '..',
  '..',
  '..',
  '..',
  '..',
  'crates',
  'open-colors-wasm',
  'Makefile'
);
const crateDir = path.dirname(makefile);
const result = spawnSync('make', ['-f', makefile, 'build-wasm-node'], {
  cwd: crateDir,
  stdio: 'inherit',
});
process.exit(result.status ?? 1);
