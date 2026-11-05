// Map neutral parity query arguments to the fork's MCP schema, without launching Tessera. Unrepresentable CLI
// flags produce a skip rather than silently changing the query; projectPath stays anchored at the corpus clone.
import { resolve } from 'node:path';

const common = { '-p': 'projectPath', '--path': 'projectPath', '--checkpoint': 'checkpoint' };
const file = { '-f': 'file', '--file': 'file' };
const limit = { '-l': 'limit', '--limit': 'limit' };
const flags = {
  status: common,
  files: { ...common, '--filter': 'path', '--pattern': 'pattern', '--format': 'format',
    '--max-depth': 'maxDepth', '--no-metadata': 'includeMetadata' },
  search: { ...common, ...limit, '-k': 'kind', '--kind': 'kind' },
  callers: { ...common, ...file, ...limit },
  callees: { ...common, ...file, ...limit },
  impact: { ...common, ...file, '-d': 'depth', '--depth': 'depth' },
  node: { ...common, ...file, '--offset': 'offset', '--limit': 'limit', '--symbols-only': 'symbolsOnly' },
};
const numeric = new Set(['limit', 'depth', 'offset', 'maxDepth']);
const booleans = { checkpoint: true, symbolsOnly: true, includeMetadata: false };

export function tesseraArgs(tool, tokens, projectPath) {
  if (!Object.hasOwn(flags, tool)) return { skip: `not served: ${tool}` };
  if (tokens.some((token) => token.split('=')[0] === '--fresh')) return { skip: 'not served: --fresh' };
  const unsupported = tokens.find((token) => token.startsWith('-') && !Object.hasOwn(flags[tool], token.split('=')[0]));
  if (unsupported) return { skip: `no MCP form: ${unsupported.split('=')[0]}` };
  const { args, positional } = parseTokens(tool, tokens, projectPath);
  if (args.projectPath !== projectPath && resolve(projectPath, args.projectPath) !== resolve(projectPath)) {
    throw new Error('query project path must be the corpus clone');
  }
  args.projectPath = projectPath;
  applyPositional(tool, positional, args);
  return { arguments: args };
}

function parseTokens(tool, tokens, projectPath) {
  const args = { projectPath };
  const positional = [];
  for (let i = 0; i < tokens.length; i++) {
    const token = tokens[i];
    if (!token.startsWith('-')) {
      positional.push(token);
      continue;
    }
    const equal = token.indexOf('=');
    const key = flags[tool][equal < 0 ? token : token.slice(0, equal)];
    if (Object.hasOwn(booleans, key)) {
      args[key] = booleans[key];
      continue;
    }
    const value = equal < 0 ? tokens[++i] : token.slice(equal + 1);
    if (value === undefined) throw new Error(`${token} needs a value`);
    args[key] = numeric.has(key) ? number(value, token) : value;
  }
  return { args, positional };
}

function number(value, flag) {
  if (!Number.isFinite(Number(value))) throw new Error(`${flag} needs a number`);
  return Number(value);
}

function applyPositional(tool, positional, args) {
  if (positional.length > 1) throw new Error(`${tool} takes at most one positional argument`);
  const value = positional[0];
  if (tool === 'status') {
    if (value && resolve(args.projectPath, value) !== resolve(args.projectPath)) {
      throw new Error('status project path must be the corpus clone');
    }
    return;
  }
  if (tool === 'files') {
    if (value) throw new Error('files takes flags, not a positional argument');
    return;
  }
  if (tool === 'node') {
    nodePositional(value, args);
    return;
  }
  if (!value) throw new Error(`${tool} needs a symbol or query`);
  args[tool === 'search' ? 'query' : 'symbol'] = value;
}

function nodePositional(value, args) {
  if (args.file) {
    if (value && value !== args.file) args.symbol = value;
  } else if (value?.includes('/') || value?.includes('\\')) {
    args.file = value.replace(/\\/g, '/');
  } else if (value) {
    args.symbol = value;
  }
  if (args.symbol) args.includeCode = true;
  if (!args.symbol && !args.file) throw new Error('node needs a symbol or file');
}
