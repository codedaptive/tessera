#!/usr/bin/env node
// Dispatch the Tessera adapter's verbs. A served query runs either one botlink MCP call or, for the `-j`,
// checkpoint and CLI-only rows tessera_args.mjs routes to the CLI, one raw CLI call whose output and exit code pass through
// unchanged, so text and failures stay visible to parity. index runs init, then polls status until ready.
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { tesseraArgs } from './tessera_args.mjs';
import { tesseraProcess } from './tessera_process.mjs';
import { tesseraIndex } from './tessera_index.mjs';
import { tesseraStop } from './tessera_stop.mjs';

// init's output is the index answer; a cold build can outlast the per-call guard, so init gets the ready bound.
async function index(dir) {
  const init = await tesseraProcess(dir, ['init', '-y', '.'], Number(process.env.PARITY_READY_TIMEOUT_S ?? 1200) * 1000);
  if (init.code !== 0) return init;
  const poll = await tesseraIndex(dir);
  if (poll.code === 0) return init;
  return { code: poll.code, stdout: init.stdout, stderr: init.stderr + poll.stderr };
}

function query(dir, tool, tokens) {
  const mapped = tesseraArgs(tool, tokens, dir);
  if (mapped.skip) return { code: 4, stdout: '', stderr: `tessera: skipped: ${mapped.skip}\n` };
  if (mapped.cli) return tesseraProcess(dir, mapped.cli);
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
      return index(args[0]);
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
  const result = await run(process.argv.slice(2));
  process.stdout.write(result.stdout);
  process.stderr.write(result.stderr);
  process.exitCode = result.code;
} catch (error) {
  process.stderr.write(`tessera: ${error.message}\n`);
  process.exitCode = 2;
}
