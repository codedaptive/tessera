#!/usr/bin/env node
// Dispatch the Tessera adapter's verbs. Served queries all use botlink (no CLI fallback), so MCP text and
// failures stay visible to parity rather than being hidden by route selection or answer rewriting.
// Scenario verbs (jobs, open-dbs, a fresh call, an index under PARITY_COLD_BUILD_DELAY_MS) go to tessera_scenario.mjs first.
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { tesseraArgs } from './tessera_args.mjs';
import { tesseraProcess } from './tessera_process.mjs';
import { tesseraScenario } from './tessera_scenario.mjs';
import { tesseraIndex } from './tessera_index.mjs';
import { tesseraStop } from './tessera_stop.mjs';

function query(dir, tool, tokens) {
  const mapped = tesseraArgs(tool, tokens, dir);
  if (mapped.skip) return { code: 4, stdout: '', stderr: `tessera: skipped: ${mapped.skip}\n` };
  return tesseraProcess(dir, ['botlink', 'call', tool, JSON.stringify(mapped.arguments)]);
}

async function run([verb, ...args]) {
  switch (verb) {
    case 'version':
      return { code: 0, stderr: '', stdout: `tessera ${process.env.TESSERA_COMMIT ||
        createHash('sha256').update(readFileSync(process.env.TESSERA_BIN)).digest('hex').slice(0, 12)}\n` };
    case 'query':
      return query(args[0], args[1], args.slice(2));
    case 'call':
      return tesseraProcess(args[0], ['botlink', 'call', args[1], args[2]]);
    case 'index':
      return tesseraIndex(args[0]);
    case 'sync':
      return tesseraProcess(args[0], ['sync']);
    case 'cli':
      return tesseraProcess(args[0], args.slice(1));
    case 'stop':
      return tesseraStop();
    default:
      throw new Error(`unknown verb '${verb}' (tool/tool.sh lists them)`);
  }
}

try {
  const result = tesseraScenario(process.argv.slice(2)) ?? await run(process.argv.slice(2));
  process.stdout.write(result.stdout);
  process.stderr.write(result.stderr);
  process.exitCode = result.code;
} catch (error) {
  process.stderr.write(`tessera: ${error.message}\n`);
  process.exitCode = 2;
}
