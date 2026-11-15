// Tessera serves twelve MCP tools plus checkpoint; an unserved tool's row is skipped before any routing.
// Every checkpoint row goes to Tessera's CLI `checkpoint` command (its --fresh syncs in process, S-135).
// The CLI-only rows (cli-explore, context, affected, implementations, cycles) have no MCP tool: each goes to the
// Tessera CLI command in cliOnly, compared CLI to CLI. None is in `served` yet, so each skips `not served: <tool>`;
// serving one takes only adding its name to `served`.
// A `-j` row of a tool Tessera's CLI also answers with -j goes to that CLI command, so the fork's CLI golden is
// compared CLI to CLI; every other row maps to MCP through the shared fork mapping (grep --json stays MCP), and a
// `--fresh` row is sent as `fresh: true`.
import { mcpArgs } from './mcp_args.mjs';

const served = new Set([
  'status', 'files', 'search', 'callers', 'callees', 'impact', 'node', 'explore', 'grep', 'blast', 'orphans', 'suspects',
  'checkpoint',
]);

// CLI-only tool -> Tessera CLI command; cli-explore is named apart from the MCP explore rows.
const cliOnly = new Map([
  ['cli-explore', 'explore'], ['context', 'context'], ['affected', 'affected'],
  ['implementations', 'implementations'], ['cycles', 'cycles'],
]);

// Tool -> Tessera CLI command for `-j` rows; status -j goes to `status -j` (S-134), status text stays MCP.
const jsonCli = new Map([['search', 'query'], ['callers', 'callers'], ['impact', 'impact'], ['files', 'files'], ['status', 'status']]);

// The Tessera CLI call for a CLI-only row; undefined for any other tool.
export function cliOnlyRoute(tool, tokens) {
  if (!cliOnly.has(tool)) return undefined;
  return { cli: [cliOnly.get(tool), ...tokens] };
}

export function tesseraArgs(tool, tokens, projectPath) {
  if (!served.has(tool)) return { skip: `not served: ${tool}` };
  if (tool === 'checkpoint') return { cli: ['checkpoint', ...tokens] };
  const route = cliOnlyRoute(tool, tokens);
  if (route) return route;
  if (tokens.includes('-j') && jsonCli.has(tool)) return { cli: [jsonCli.get(tool), ...tokens] };
  return mcpArgs(tool, tokens, projectPath);
}
