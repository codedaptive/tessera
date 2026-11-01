//! The cold-build measurement of this repository's own `src/`: one file per transaction (the store's writer as it
//! is) and 32 per transaction, each on the default thread count. It prints its numbers; it asserts only that the
//! build succeeded and that both stored the same counts.
//!
//! Run once: `make zone-test-one DIR=tests/sync CARGO_TEST_ARGS="--release -- --ignored --nocapture index_measurement"`.

use std::path::Path;
use std::time::Instant;

use tessera::store::Store;
use tessera::sync::{index_repo, IndexOptions, NoSearchSink};

use crate::support::temp_tree;

#[test]
#[ignore = "a measurement: a full cold build of src/, run by hand in release"]
fn cold_build_of_src() {
    let tree = temp_tree("index-measurement");
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut counts = Vec::new();
    for files_per_batch in [1, 32] {
        let store = Store::open_writer(&tree.root.join(format!("batch-{files_per_batch}.db"))).unwrap();
        let options = IndexOptions {
            files_per_batch,
            ..IndexOptions::default()
        };
        let began = Instant::now();
        let r = index_repo(&src, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        let wall = began.elapsed().as_secs_f64();
        assert!(r.success);
        let t = r.timings;
        println!(
            "files_per_batch={files_per_batch}: {} files ({} indexed, {} unsupported, {} errored, {} skipped), \
             {} nodes, {} edges, {} references; wall {wall:.2} s; scan {:.0} ms, extract {:.0} ms summed over \
             threads, write {:.0} ms, total {:.0} ms",
            r.files_discovered,
            r.files_indexed,
            r.files_unsupported,
            r.files_errored,
            r.files_skipped,
            r.nodes_created,
            r.edges_created,
            r.references_stored,
            t.scan_ms,
            t.extract_ms,
            t.write_ms,
            t.total_ms
        );
        counts.push(store.counts().unwrap());
    }
    assert_eq!(counts[0], counts[1]);
}
