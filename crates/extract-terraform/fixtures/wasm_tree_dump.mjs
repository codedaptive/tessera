// Dumps a fixture's syntax tree as the fork parses it, for terraform_language_tests.rs to compare our native parse
// against: the fork's tree-sitter-terraform.wasm (git blob 5a5e0e1d, the file at 4fdda779) through web-tree-sitter
// 0.25.10. One line per node in pre-order over all children, named or not:
//   <depth> <type> <named 0|1> <startRow>:<startCol>-<endRow>:<endCol>[ MISSING]
// Run from the repository root, once per fixture, writing <fixture>.wasm-tree beside it:
//   CG=/opt/homebrew/lib/node_modules/@colbymchenry/codegraph
//   node crates/extract-terraform/fixtures/wasm_tree_dump.mjs $CG/node_modules/web-tree-sitter \
//     $CG/dist/extraction/wasm/tree-sitter-terraform.wasm crates/extract-terraform/fixtures/main.tf \
//     > crates/extract-terraform/fixtures/main.tf.wasm-tree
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
  out.push(
    `${depth} ${n.type} ${n.isNamed ? 1 : 0} ${s.row}:${s.column}-${e.row}:${e.column}${n.isMissing ? ' MISSING' : ''}`
  );
  for (const c of n.children) walk(c, depth + 1);
})(tree.rootNode, 0);
process.stdout.write(out.join('\n') + '\n');
