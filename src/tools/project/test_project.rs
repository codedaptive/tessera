//! `TestProject`: a project root in a fresh temp folder with an index written through the store's writer, and,
//! when asked, a search sidecar. Test-only; the handlers' unit tests use it too.

use std::path::Path;

use crate::shared::test_support::TempDir;
use crate::shared::{FileRecord, Language, Node, NodeKind};
use crate::store::location::database_path;
use crate::store::{Store, StoreBatch};
use crate::tools::search::corpus::SearchWriter;

use super::indexed_project::IndexedProject;

/// A project root holding an index. Dropping it removes the folder.
pub(crate) struct TestProject {
    pub(crate) dir: TempDir,
}

impl TestProject {
    /// Write `files` and, for each, one `file` node and `symbols - 1` function nodes (so a file's record and its
    /// nodes agree), all in one batch; with `sidecar`, rebuild a search sidecar from those nodes. `label` names the
    /// test in the folder name.
    pub(crate) fn new(label: &str, files: &[(&str, Language, u32)], sidecar: bool) -> TestProject {
        let dir = TempDir::new(&format!("project-{label}"));
        let records: Vec<FileRecord> = files
            .iter()
            .map(|&(path, language, n)| file_record(path, language, n))
            .collect();
        let nodes: Vec<Node> = files
            .iter()
            .flat_map(|&(path, language, n)| {
                (0..n).map(move |i| {
                    let kind = if i == 0 {
                        NodeKind::File
                    } else {
                        NodeKind::Function
                    };
                    node(&format!("{path}#{i}"), kind, path, language)
                })
            })
            .collect();
        let db = database_path(&dir.path);
        let writer = Store::open_writer(&db).expect("open the writer");
        let batch = StoreBatch {
            nodes: &nodes,
            edges: &[],
            references: &[],
            files: &records,
        };
        writer.write_batch(&batch).expect("write the rows");
        writer.close().expect("close the writer");
        if sidecar {
            let mut search = SearchWriter::open(&db).expect("open the sidecar");
            search.rebuild(&nodes).expect("rebuild the sidecar");
        }
        TestProject { dir }
    }

    /// The project root.
    pub(crate) fn root(&self) -> &Path {
        &self.dir.path
    }

    /// The project, opened.
    pub(crate) fn open(&self) -> IndexedProject {
        IndexedProject::open(self.root()).expect("open the project")
    }
}

/// The record of a file indexed at time 1,000 with `node_count` symbols.
pub(crate) fn file_record(path: &str, language: Language, node_count: u32) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: format!("h-{path}"),
        language,
        size: 100,
        modified_at: 1_000,
        indexed_at: 1_000,
        node_count,
        errors: None,
        generated: Some(false),
    }
}

fn node(id: &str, kind: NodeKind, path: &str, language: Language) -> Node {
    Node {
        id: id.into(),
        kind,
        name: id.into(),
        qualified_name: id.into(),
        file_path: path.into(),
        language,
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
