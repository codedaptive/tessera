//! Fixtures the pool's tests share: a reference, a fake chunk output, and helpers over a real temporary store.
//! Test-only.

use super::ChunkOut;
use ::extract::extract_file;
use ::resolve_base::test_support::TempStore;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{EdgeKind, FileRecord, Language, ReferenceKind, UnresolvedReference};
use ::store::StoreBatch;
use std::path::PathBuf;

pub(super) fn reference(name: &str) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: "caller".into(), reference_name: name.into(),
        reference_kind: EdgeKind::Calls.into(), line: 1, column: 1,
        file_path: Some("a.rs".into()), language: Some(Language::Rust),
        candidates: None, row_id: None,
    }
}

pub(super) fn output(refs: &[UnresolvedReference]) -> ChunkOut {
    let mut out = ChunkOut::default();
    out.result.unresolved = refs.iter().map(|r| UnresolvedRef {
        from_node_id: r.from_node_id.clone(), reference_name: r.reference_name.clone(),
        reference_kind: r.reference_kind, line: r.line, column: r.column,
        file_path: "a.rs".into(), language: Language::Rust, candidates: None,
        row_id: None, name_tail: None,
    }).collect();
    out.result.stats.total = refs.len();
    out.result.stats.unresolved = refs.len();
    out.result.stats.by_method.insert("fake".into(), refs.len());
    out
}

pub(super) fn db(t: &TempStore) -> PathBuf {
    t.root().parent().unwrap().join("index/tessera.db")
}

pub(super) fn write_file(t: &TempStore, path: &str, content: &str, language: Language) {
    t.write(path, content);
    let mut found = extract_file(path, content, language).unwrap();
    for r in &mut found.unresolved_references {
        r.file_path = Some(path.into());
        r.language = Some(language);
    }
    let file = FileRecord {
        path: path.into(), content_hash: "h".into(), language,
        size: content.len() as u64, modified_at: 0, indexed_at: 0,
        node_count: found.nodes.len() as u32, errors: None, generated: None,
    };
    t.store.write_batch(&StoreBatch {
        nodes: &found.nodes, edges: &found.edges,
        references: &found.unresolved_references, files: &[file],
    }).unwrap();
}

pub(super) fn non_prerequisites(t: &TempStore) -> Vec<UnresolvedReference> {
    t.store.pending_references_after(0, 1000, None).unwrap().into_iter()
        .filter(|r| !matches!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Imports | EdgeKind::Extends | EdgeKind::Implements)))
        .collect()
}
