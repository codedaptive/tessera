use std::cell::Cell;
use std::collections::HashMap;

use super::index_test_support::{store_in, write};
use super::rebuild_search_beside::rebuild_search_beside;
use super::{extract_one, write_bundles, IndexPhase, IndexProgress};
use crate::{RecordingSearchSink, SinkCall};

mod integration {
    use super::*;
    use std::path::Path;
    use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
    use ::search::SearchSink;
    use ::shared::Node;
    use ::store::Store;

    struct SerialProgressSink {
        during_finished: Arc<AtomicBool>,
        entered_after_during: bool,
        calls: RecordingSearchSink,
    }

    impl SearchSink for SerialProgressSink {
        fn rebuild(&mut self, nodes: &[Node]) -> Result<(), String> { self.calls.rebuild(nodes) }
        fn rebuild_with_progress(&mut self, nodes: &[Node], progress: &mut dyn FnMut()) -> Result<(), String> {
            self.entered_after_during = self.during_finished.load(Ordering::SeqCst);
            for _ in 0..3 { progress(); }
            self.calls.rebuild(nodes)
        }
        fn begin(&mut self) -> Result<(), String> { self.calls.begin() }
        fn replace_file(&mut self, path: &str, nodes: &[Node]) -> Result<(), String> { self.calls.replace_file(path, nodes) }
        fn remove_file(&mut self, path: &str) -> Result<(), String> { self.calls.remove_file(path) }
        fn commit(&mut self) -> Result<(), String> { self.calls.commit() }
        fn discard(&mut self, path: &Path) -> Result<(), String> { self.calls.discard(path) }
        fn stamp(&mut self, revision: u64) -> Result<(), String> { self.calls.stamp(revision) }
    }

    #[test]
    fn zit_rebuild_search_beside_serial_fallback_forwards_sink_progress() {
        let (dir, store) = store_in("rebuild-search-beside-serial-progress");
        let root = dir.join("project");
        let mut node_ids = Vec::new();
        for (path, body) in [("a.rs", "pub fn a() {}\n"), ("b.rs", "pub fn b() {}\n")] {
            write(&root, path, body);
            write_bundles(&store, &[extract_one(&root, path, &HashMap::new(), 7, &[])]).unwrap();
            node_ids.extend(store.nodes_by_file(path).unwrap().into_iter().map(|node| node.id));
        }
        store.set_metadata(::store::schema::LAYER_KIND_KEY, ::store::schema::LAYER_KIND_OVERLAY, 7).unwrap();
        assert!(Store::open_reader(store.path()).is_err());
        let resolving = IndexProgress { phase: IndexPhase::Resolving, current: 1, total: 1, current_file: None };
        let pulse = IndexProgress { phase: IndexPhase::Storing, current: 0, total: 0, current_file: None };
        let phase = Cell::new(Some(IndexPhase::Storing));
        let during_finished = Arc::new(AtomicBool::new(false));
        let mut sink = SerialProgressSink {
            during_finished: Arc::clone(&during_finished),
            entered_after_during: false,
            calls: RecordingSearchSink::default(),
        };
        let mut reports = Vec::new();
        let (value, warning) = rebuild_search_beside(&store, &mut sink, &mut |report| reports.push(report.clone()), &phase, |progress| {
            progress(&resolving);
            let value = store.prune_name_segment_vocab().map(|()| 42);
            during_finished.store(true, Ordering::SeqCst);
            value
        });
        assert_eq!(value.ok(), Some(42));
        assert_eq!(warning, None);
        assert_eq!(reports, vec![resolving, pulse.clone(), pulse.clone(), pulse.clone(), pulse.clone(), pulse]);
        assert!(sink.entered_after_during);
        assert_eq!(sink.calls.calls, vec![
            SinkCall::Rebuild { node_ids }, SinkCall::Begin,
            SinkCall::Stamp { revision: store.revision().unwrap() }, SinkCall::Commit,
        ]);
    }

    #[test]
    fn zit_rebuild_search_beside_returns_the_value_stamps_after_during_and_pulses_the_shown_phase() {
        let (dir, store) = store_in("rebuild-search-beside");
        let root = dir.join("project");
        let mut node_ids: Vec<String> = Vec::new();
        for (path, body) in [("a.rs", "pub fn a() {}\npub fn c() {}\n"), ("b.rs", "pub fn b() {}\n")] {
            write(&root, path, body);
            write_bundles(&store, &[extract_one(&root, path, &HashMap::new(), 7, &[])]).unwrap();
            node_ids.extend(store.nodes_by_file(path).unwrap().into_iter().map(|node| node.id));
        }
        assert!(node_ids.len() >= 3, "{node_ids:?}");
        let resolving = IndexProgress { phase: IndexPhase::Resolving, current: 1, total: 1, current_file: None };
        let pulse = IndexProgress { phase: IndexPhase::Storing, current: 0, total: 0, current_file: None };
        // (row, failing sink, the phase shown before the call)
        let rows: [(&str, bool, Option<IndexPhase>); 3] =
            [("took", false, None), ("refused", true, None), ("pulses", false, Some(IndexPhase::Storing))];
        for (row, failing, shown) in rows {
            let before = store.revision().unwrap();
            let mut sink = RecordingSearchSink { failing, ..RecordingSearchSink::default() };
            let mut reports: Vec<IndexProgress> = Vec::new();
            let phase = Cell::new(shown);
            let during = |progress: &mut dyn FnMut(&IndexProgress)| {
                progress(&resolving);
                store.prune_name_segment_vocab().map(|()| 42)
            };
            let (value, warning) =
                rebuild_search_beside(&store, &mut sink, &mut |report| reports.push(report.clone()), &phase, during);
            assert_eq!(value.ok(), Some(42), "{row}");
            let after = store.revision().unwrap();
            assert_ne!(after, before, "{row}: during's write transaction moves the revision");
            assert_eq!(reports.first(), Some(&resolving), "{row}: during reports through progress");
            let pulses = &reports[1..];
            match shown {
                None => assert!(pulses.is_empty(), "{row}: no phase shown, no pulse: {reports:?}"),
                Some(_) => {
                    assert!(!pulses.is_empty() && pulses.len() <= 2, "{row}: one pulse per wake, two files: {reports:?}");
                    assert!(pulses.iter().all(|report| report == &pulse), "{row}: {reports:?}");
                }
            }
            let rebuild = SinkCall::Rebuild { node_ids: node_ids.clone() };
            match failing {
                false => {
                    assert_eq!(warning, None, "{row}");
                    let stamp = SinkCall::Stamp { revision: after };
                    assert_eq!(sink.calls, vec![rebuild, SinkCall::Begin, stamp, SinkCall::Commit], "{row}");
                }
                true => {
                    let warning = warning.unwrap_or_default();
                    assert!(warning.starts_with("search sidecar: rebuild failed"), "{row}: {warning}");
                    assert_eq!(sink.calls, vec![rebuild], "{row}");
                }
            }
        }
    }
}
