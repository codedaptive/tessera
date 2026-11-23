use super::rebuild_search_nodes::rebuild_search_nodes;
use super::search_test_support::store_with;
use super::{RecordingSearchSink, SinkCall};

mod integration {
    use super::*;

    #[test]
    fn zit_rebuild_search_nodes_hands_every_node_to_one_rebuild_and_stamps_nothing() {
        let files = [("b.rs", "pub fn b() {}\n"), ("a.rs", "pub fn a() {}\npub fn c() {}\n")];
        let (_dir, store) = store_with("rebuild-nodes", &files);
        let mut expected: Vec<String> = Vec::new();
        for path in ["a.rs", "b.rs"] {
            expected.extend(store.nodes_by_file(path).unwrap().into_iter().map(|n| n.id));
        }
        assert!(expected.len() >= 3, "{expected:?}");
        let rows: [(&str, bool); 2] = [("took", false), ("refused", true)];
        for (row, failing) in rows {
            let mut sink = RecordingSearchSink { failing, ..RecordingSearchSink::default() };
            let warning = rebuild_search_nodes(&store, &mut sink, &mut || {});
            assert_eq!(sink.calls, vec![SinkCall::Rebuild { node_ids: expected.clone() }], "{row}");
            match failing {
                false => assert_eq!(warning, None, "{row}"),
                true => {
                    let warning = warning.unwrap_or_default();
                    assert!(warning.starts_with("search sidecar: rebuild failed"), "{row}: {warning}");
                }
            }
        }
    }
}
