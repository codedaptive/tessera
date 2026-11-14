// Run: node crates/extract-pascal/fixtures/fork_extract_dump.mjs [--name=Unit1.pas] <fixture.pas> ...
// Fork answers: CodeGraph 1.6.2-sm.14 (ea1d28fa), Pascal extraction byte-identical to 4fdda779.
import { readFileSync, writeFileSync } from 'node:fs';
import { initGrammars, loadGrammarsForLanguages, getParser } from '/opt/homebrew/lib/node_modules/@colbymchenry/codegraph/dist/extraction/grammars.js';
import { extractFromSource } from '/opt/homebrew/lib/node_modules/@colbymchenry/codegraph/dist/extraction/index.js';
import { preParsePascal } from '/opt/homebrew/lib/node_modules/@colbymchenry/codegraph/dist/extraction/languages/pascal-preparse.js';

await initGrammars();
await loadGrammarsForLanguages(['pascal']);
const row = (...fields) => fields.map(v => v == null ? '-' : JSON.stringify(v)).join('\t');
const args = process.argv.slice(2);
const fileName = args[0]?.startsWith('--name=') ? args.shift().slice('--name='.length) : 'Unit1.pas';
for (const path of args) {
  const source = readFileSync(path, 'utf8');
  const tree = getParser('pascal').parse(preParsePascal(source));
  const result = extractFromSource(fileName, source);
  const names = new Map(result.nodes.map(n => [n.id, `${n.kind}:${n.qualifiedName}`]));
  const identity = id => {
    if (!names.has(id)) throw new Error(`unmapped node ${id}`);
    return names.get(id);
  };
  const nodes = result.nodes.map(n => row('node', n.kind, n.name, n.qualifiedName,
    n.startLine, n.endLine, n.startColumn, n.endColumn, n.signature, n.visibility,
    n.isStatic, n.isExported, n.returnType));
  const edges = result.edges.map(e => row('edge', identity(e.source), identity(e.target), e.kind));
  const refs = result.unresolvedReferences.map(r => {
    const unexpected = Object.keys(r).filter(k => !['fromNodeId', 'referenceName', 'referenceKind', 'line', 'column', 'candidates', 'filePath', 'language'].includes(k));
    if (unexpected.length) throw new Error(`unhandled reference fields: ${unexpected.join(', ')}`);
    const fields = ['ref', identity(r.fromNodeId), r.referenceName, r.referenceKind, r.line, r.column];
    for (const key of ['candidates', 'filePath', 'language']) {
      if (r[key] != null) fields.push(key, r[key]);
    }
    return row(...fields);
  });
  writeFileSync(`${path}.fork.rows`, [...nodes, ...edges, ...refs].sort().join('\n') + '\n');
  console.log(`${path}: hasError=${tree.rootNode.hasError}`);
  tree.delete();
}
