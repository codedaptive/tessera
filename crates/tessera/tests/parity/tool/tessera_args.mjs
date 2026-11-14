// Tessera serves ten MCP tools; `--fresh` query rows are skipped (S-126).
// Keep those gates ahead of the routing below.
// A `-j` row of a tool Tessera's CLI also answers with -j goes to that CLI command, so the fork's CLI golden is
// compared CLI to CLI; every other row maps to MCP through the shared fork mapping (grep --json stays MCP).
import { mcpArgs } from './mcp_args.mjs';

const served = new Set(['status', 'files', 'search', 'callers', 'callees', 'impact', 'node', 'explore', 'grep', 'blast']);

// Tool -> Tessera CLI command for `-j` rows. Tessera has no status or checkpoint command, so status -j falls through to the MCP mapping, which skips it (no MCP form: -j) without a call.
const jsonCli = new Map([['search', 'query'], ['callers', 'callers'], ['impact', 'impact'], ['files', 'files']]);

export function tesseraArgs(tool, tokens, projectPath) {
  if (!served.has(tool)) return { skip: `not served: ${tool}` };
  if (tokens.some((token) => token.split('=')[0] === '--fresh')) return { skip: 'not served: --fresh' };
  if (tokens.includes('-j') && jsonCli.has(tool)) return { cli: [jsonCli.get(tool), ...tokens] };
  return mcpArgs(tool, tokens, projectPath);
}
