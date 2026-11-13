//! Fixtures for the index unit tests.

use std::path::Path;

use super::new_index_result::new_index_result;
use super::IndexResult;
use ::store::Store;
use ::repo_state::git::temp_dir;
use ::repo_state::git::test_dir::TestDir;

/// A result with every count zero, as `index_repo` starts one.
pub(super) fn empty_result() -> IndexResult {
    new_index_result(0, 0.0)
}

/// Writes `body` to `root`/`rel`, creating its folders.
pub(super) fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

/// The error a cold build records for `path` when its parse timed out.
pub(super) fn timeout_entry(path: &str) -> ExtractionError {
    ExtractionError {
        message: "Parse timed out after 30000ms".to_string(),
        code: Some("parse_error".to_string()),
        file_path: Some(path.to_string()),
        line: None,
        column: None,
        severity: Severity::Error,
    }
}

/// A fresh temp folder and an empty store in it.
pub(super) fn store_in(name: &str) -> (TestDir, Store) {
    let dir = temp_dir(name);
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    (dir, store)
}

use std::sync::{Arc, Mutex};

use ::resolve::frameworks::{FrameworkExtractionResult, FrameworkResolver};
use ::resolve::rust::RustMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::{ResolvedRef, UnresolvedRef};
use ::shared::{EdgeKind, ExtractionError, Language, Node, NodeKind, ReferenceKind, Severity};

pub(super) struct Fake {
    pub name: &'static str,
    pub panic: bool,
    pub seen: Mutex<Vec<(String, String)>>,
}

impl Fake {
    pub fn new(name: &'static str, panic: bool) -> Arc<Self> {
        Arc::new(Self { name, panic, seen: Mutex::new(Vec::new()) })
    }
}

impl FrameworkResolver for Fake {
    fn name(&self) -> &str { self.name }
    fn languages(&self) -> Option<&[Language]> { None }
    fn detect(&self, _: &dyn ResolutionContext) -> Result<bool, String> { Ok(true) }
    fn resolve(&self, _: &UnresolvedRef, _: &dyn ResolutionContext, _: &RustMemo) -> Option<ResolvedRef> { None }
    fn extract(&self, file: &str, content: &str) -> FrameworkExtractionResult {
        self.seen.lock().unwrap().push((file.into(), content.into()));
        if self.panic { panic!("boom"); }
        let id = format!("{}:{file}", self.name);
        let node = Node {
            id: id.clone(), kind: NodeKind::Route, name: self.name.into(), qualified_name: id.clone(),
            file_path: file.into(), language: Language::Swift, start_line: 1, end_line: 1,
            start_column: 0, end_column: 1, docstring: None, signature: None, visibility: None,
            is_exported: None, is_async: None, is_static: None, is_abstract: None, decorators: None,
            type_parameters: None, return_type: None, updated_at: 0,
        };
        let reference = UnresolvedRef {
            from_node_id: id, reference_name: self.name.into(), reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
            line: 1, column: 0, file_path: file.into(), language: Language::Swift,
            candidates: None, row_id: None, name_tail: None,
        };
        FrameworkExtractionResult { nodes: vec![node], references: vec![reference], ..FrameworkExtractionResult::default() }
    }
}
