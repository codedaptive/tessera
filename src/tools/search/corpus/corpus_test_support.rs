//! Fixtures for the corpus unit tests: nodes with the fields search does not read filled in, and plain reads of what
//! a writer left on disk.

use std::path::Path;
use std::sync::Arc;

use corpus_kit::engine::{Algorithm, InvertedIndexStore};
use persistence_kit::{RowStore, Storage};

use super::match_parameters::MATCH_PARAMETERS;
use super::read_search_meta::read_search_meta;
use super::row_int::row_int;
use super::row_text::row_text;
use super::search_meta::SearchMeta;
use super::sidecar_storage::sidecar_storage;
use crate::shared::{Language, Node, NodeKind};

/// A function node `id` named `name` in `file`, with qualified name `file::name` and no docstring or signature.
pub(super) fn node(id: &str, name: &str, file: &str) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Function,
        name: name.into(),
        qualified_name: format!("{file}::{name}"),
        file_path: file.into(),
        language: Language::Typescript,
        start_line: 1,
        end_line: 2,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

fn rows_of(sidecar: &Path) -> Arc<dyn RowStore> {
    sidecar_storage(sidecar, 1.0).unwrap().row_store()
}

/// The sidecar's `search_meta` row.
pub(super) fn meta_of(sidecar: &Path) -> Option<SearchMeta> {
    read_search_meta(rows_of(sidecar).as_ref()).unwrap()
}

/// Every `search_docs` row as `(node id, file, length, tier)`, by node id.
pub(super) fn docs_of(sidecar: &Path) -> Vec<(String, String, i64, i64)> {
    let rows = rows_of(sidecar)
        .query("search_docs", None, &[], None, None)
        .unwrap();
    let mut docs: Vec<_> = rows
        .iter()
        .map(|row| {
            let text = |c| row_text(row, "search_docs", c).unwrap();
            let int = |c| row_int(row, "search_docs", c).unwrap();
            (
                text("node_id"),
                text("file_path"),
                int("length"),
                int("tier"),
            )
        })
        .collect();
    docs.sort();
    docs
}

/// Every `search_terms` row, in order.
pub(super) fn terms_of(sidecar: &Path) -> Vec<String> {
    let rows = rows_of(sidecar)
        .query("search_terms", None, &[], None, None)
        .unwrap();
    let mut terms: Vec<String> = rows
        .iter()
        .map(|row| row_text(row, "search_terms", "term").unwrap())
        .collect();
    terms.sort();
    terms
}

/// The item ids the Kit file at `path` posts under `term`, sorted, read through a fresh read-only Kit store.
pub(super) fn kit_hits(path: &Path, term: &str) -> Vec<String> {
    let storage: Arc<dyn Storage> = Arc::new(sidecar_storage(path, 1.0).unwrap());
    let store = InvertedIndexStore::open_readonly_for_storage(&storage).unwrap();
    let k = store.document_count().max(1);
    let hits = store.top_k(&[term.to_string()], k, MATCH_PARAMETERS, Algorithm::Wand);
    let mut ids: Vec<String> = hits.into_iter().map(|hit| hit.item_id).collect();
    ids.sort();
    ids
}
