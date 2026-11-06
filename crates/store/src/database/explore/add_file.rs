//! Small graph fixtures for the explore reads, without extraction or sync work.

use ::shared::EdgeKind;
use crate::database::test_store::edge;
use crate::database::test_store::file;
use crate::database::test_store::node;
use crate::Store;
use crate::StoreBatch;

/// Two stored endpoints and `count` distinct in-file edges, with an optional indexed generated flag.
pub(super) fn add_file(store: &Store, path: &str, count: usize, generated: bool) {
    let source = format!("{path}:s");
    let target = format!("{path}:t");
    let nodes = [node(&source, "s", path, 1), node(&target, "t", path, 2)];
    let edges: Vec<_> = (0..count)
        .map(|i| edge(&source, &target, EdgeKind::Calls, Some(i as u32 + 1)))
        .collect();
    let mut record = file(path, "hash");
    record.generated = Some(generated);
    store
        .write_batch(&StoreBatch {
            nodes: &nodes,
            edges: &edges,
            files: &[record],
            ..StoreBatch::default()
        })
        .expect("write fixture");
}
