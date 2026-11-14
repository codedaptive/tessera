// Tessera serves eleven MCP tools plus checkpoint; an unserved tool's row is skipped before any routing.
// Every checkpoint row goes to Tessera's CLI `checkpoint` command (its --fresh syncs in process, S-135).
// A `-j` row of a tool Tessera's CLI also answers with -j goes to that CLI command, so the fork's CLI golden is
// compared CLI to CLI; every other row maps to MCP through the shared fork mapping (grep --json stays MCP), and a
// `--fresh` row is sent as `fresh: true`.
import { mcpArgs } from './mcp_args.mjs';

const served = new Set([
  'status', 'files', 'search', 'callers', 'callees', 'impact', 'node', 'explore', 'grep', 'blast', 'suspects', 'checkpoint',
]);

// Tool -> Tessera CLI command for `-j` rows; status -j goes to `status -j` (S-134), status text stays MCP.
const jsonCli = new Map([['search', 'query'], ['callers', 'callers'], ['impact', 'impact'], ['files', 'files'], ['status', 'status']]);

export function tesseraArgs(tool, tokens, projectPath) {
  if (!served.has(tool)) return { skip: `not served: ${tool}` };
  if (tool === 'checkpoint') return { cli: ['checkpoint', ...tokens] };
  if (tokens.includes('-j') && jsonCli.has(tool)) return { cli: [jsonCli.get(tool), ...tokens] };
  return mcpArgs(tool, tokens, projectPath);
}
