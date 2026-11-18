use ::extract::extract_file;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::store_context::StoreContext;
use ::resolve_base::test_support::TempStore;
use ::shared::{Edge, FileRecord, Language, UnresolvedReference};
use ::store::StoreBatch;
use super::{resolve_store_references_with_progress, StoreResolution};

const FILES: [(&str, &str, Language); 5] = [
    ("A.swift", "protocol Runner { func run() }\nclass Base: Runner { func run() {}\nstatic func inheritedOnly() {} }\nclass Tool: Base {}\nfunc go() { Tool.inheritedOnly() }\n", Language::Swift),
    ("b.rs", "struct Item {}\nimpl Item { fn first(&self) -> &Self { self } fn second(&self) {} }\nfn caller(x: Item) { x.first().second(); missing(); missing(); }\n", Language::Rust),
    ("c.go", "package p\nfunc Alpha() {}\nfunc Call() { Alpha(); Missing() }\n", Language::Go),
    ("d.ts", "export function alpha() {}\n", Language::Typescript),
    ("e.ts", "import { alpha } from './d';\nfunction caller() { alpha(); missing(); }\n", Language::Typescript),
];

pub(super) fn project(name: &str) -> TempStore {
    let t = TempStore::new(name);
    for (path, content, language) in FILES {
        t.write(path, content);
        let mut found = extract_file(path, content, language).unwrap();
        for r in &mut found.unresolved_references {
            r.file_path = Some(path.into());
            r.language = Some(language);
        }
        if path == "b.rs" {
            let duplicate = found.unresolved_references.iter().find(|r| r.reference_name.contains("missing")).unwrap().clone();
            found.unresolved_references.push(duplicate);
        }
        let file = FileRecord { path: path.into(), content_hash: "h".into(), language, size: content.len() as u64, modified_at: 0, indexed_at: 0, node_count: found.nodes.len() as u32, errors: None, generated: None };
        t.store.write_batch(&StoreBatch { nodes: &found.nodes, edges: &found.edges, references: &found.unresolved_references, files: &[file] }).unwrap();
    }
    t
}

pub(super) fn sequential(t: &TempStore, batch_size: usize) -> StoreResolution {
    let ctx = StoreContext::new(&t.store, t.root());
    let imports = JsImportResolver::new();
    resolve_store_references_with_progress(&t.store, &ctx, Some(&imports), batch_size, &mut |_| {}).unwrap()
}

pub(super) fn snapshot(t: &TempStore, original: &[UnresolvedReference]) -> Vec<(Vec<Edge>, Vec<UnresolvedReference>)> {
    original.iter().map(|r| {
        (t.store.edges_out(&r.from_node_id, &[]).unwrap(),
         t.store.references_from(&r.from_node_id, &[r.reference_kind]).unwrap())
    }).collect()
}

pub(super) fn pending(t: &TempStore) -> Vec<UnresolvedReference> {
    t.store.pending_references_after(0, 100_000, None).unwrap()
}
