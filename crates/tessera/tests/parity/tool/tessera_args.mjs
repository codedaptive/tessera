// Tessera serves nine MCP tools, without fresh waits. Keep those gates ahead of the shared fork mapping.
import { mcpArgs } from './mcp_args.mjs';

const served = new Set(['status', 'files', 'search', 'callers', 'callees', 'impact', 'node', 'explore', 'grep']);

export function tesseraArgs(tool, tokens, projectPath) {
  if (!served.has(tool)) return { skip: `not served: ${tool}` };
  if (tokens.some((token) => token.split('=')[0] === '--fresh')) return { skip: 'not served: --fresh' };
  return mcpArgs(tool, tokens, projectPath);
}
