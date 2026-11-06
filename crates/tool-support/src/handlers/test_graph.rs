//! `test_graph`: a small graph in a real index for the handlers' unit tests. Test-only.

use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use crate::project::test_project::file_record;
use crate::project::test_project::node;
use crate::project::test_project::TestProject;

/// A node of `kind` named `name` (also its qualified name) in `path` at `line`, ending three lines later.
pub(crate) fn symbol(id: &str, kind: NodeKind, name: &str, path: &str, line: u32) -> Node {
    Node {
        name: name.into(),
        qualified_name: name.into(),
        start_line: line,
        end_line: line + 3,
        ..node(id, kind, path, Language::Rust)
    }
}

/// An edge of `kind` from `source` to `target`.
pub(crate) fn edge(source: &str, target: &str, kind: EdgeKind) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind,
        metadata: None,
        line: None,
        column: None,
        provenance: None,
    }
}

/// A project holding `nodes` and `edges`, a file record for each path the nodes name, and a search sidecar.
pub(crate) fn graph_project(label: &str, nodes: &[Node], edges: &[Edge]) -> TestProject {
    let mut paths: Vec<&str> = nodes.iter().map(|n| n.file_path.as_str()).collect();
    paths.sort_unstable();
    paths.dedup();
    let files: Vec<FileRecord> = paths
        .iter()
        .map(|p| {
            file_record(
                p,
                Language::Rust,
                nodes.iter().filter(|n| n.file_path == *p).count() as u32,
            )
        })
        .collect();
    TestProject::with_rows(label, nodes, edges, &files, true)
}

/// A project whose files `sources` (path, text) are on disk exactly as their records say (hash, size, and an
/// mtime of 1,000 ms set on both), so none reads as changed since indexing, holding `nodes` and `edges`.
pub(crate) fn source_project(
    label: &str,
    sources: &[(&str, &str)],
    nodes: &[Node],
    edges: &[Edge],
) -> TestProject {
    let files: Vec<FileRecord> = sources
        .iter()
        .map(|(path, text)| FileRecord {
            content_hash: ::source_files::hash_content(text),
            size: text.len() as u64,
            modified_at: 1_000,
            ..file_record(path, Language::Rust, 1)
        })
        .collect();
    let project = TestProject::with_rows(label, nodes, edges, &files, true);
    for (path, text) in sources {
        write_at_one_second(&project.root().join(path), text);
    }
    project
}

/// Write `text` to `path` (making its folder) with its mtime at 1,000 ms since the epoch.
pub(crate) fn write_at_one_second(path: &std::path::Path, text: &str) {
    std::fs::create_dir_all(path.parent().expect("a parent")).expect("make the folder");
    std::fs::write(path, text).expect("write the file");
    let file = std::fs::File::options()
        .write(true)
        .open(path)
        .expect("open the file");
    let at = std::time::UNIX_EPOCH + std::time::Duration::from_millis(1_000);
    file.set_modified(at).expect("set the mtime");
}
