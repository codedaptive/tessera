// Dump all nodes in preorder as: depth type named startRow:startCol-endRow:endCol [MISSING].
// Fork 4fdda779 wasm blob: 8356025bed81e511354d25761513e8fe4b598324.
// Installed wasm blob:     8356025bed81e511354d25761513e8fe4b598324.
// Run: node wasm_tree_dump.mjs <web-tree-sitter directory> <pascal.wasm> <fixture> > <fixture>.wasm-tree
import { readFileSync } from 'node:fs';

const [wts, wasm, file] = process.argv.slice(2);
const { Parser, Language } = await import(wts + '/tree-sitter.js');
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Language.load(wasm));
const tree = parser.parse(readFileSync(file, 'utf8'));
const out = [];
(function walk(n, depth) {
  const s = n.startPosition;
  const e = n.endPosition;
  out.push(`${depth} ${n.type} ${n.isNamed ? 1 : 0} ${s.row}:${s.column}-${e.row}:${e.column}${n.isMissing ? ' MISSING' : ''}`);
  for (const c of n.children) walk(c, depth + 1);
})(tree.rootNode, 0);
process.stdout.write(out.join('\n') + '\n');
