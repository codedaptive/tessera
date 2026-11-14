use super::{fake_reads_tests::{ids, node, reference, Reads}, orphans_store_over};
use crate::orphans::{FailedRef, OrphansStore};
use shared::EdgeKind;
use std::collections::HashMap;

#[test]
fn external_conformances_only_include_failed_implements_and_extends() {
    let reads = Reads { failed: vec![reference("s", "pkg::Trait", EdgeKind::Implements, None), reference("s", "Base", EdgeKind::Extends, None), reference("s", "Noise", EdgeKind::Calls, None), reference("other", "Else", EdgeKind::Extends, None)], ..Default::default() };
    let mut got = orphans_store_over(&reads).external_conformances(&ids(&["s"])).unwrap();
    for values in got.values_mut() { values.sort(); }
    assert_eq!(got, HashMap::from([("s".into(), ids(&["Base", "pkg::Trait"]))]));
}

#[test]
fn failed_refs_named_maps_tail_paths_language_and_from_span() {
    let mut no_language = reference("src", "pkg::run/2", EdgeKind::Calls, None);
    no_language.language = None;
    let reads = Reads { nodes: vec![node("src", "Caller", "function", "caller.rs")], failed: vec![no_language, reference("src", "pkg::run/2", EdgeKind::Calls, Some("")), reference("src", "pkg::run/2", EdgeKind::Calls, Some("use.rs")), reference("src", "other", EdgeKind::Calls, None), reference("missing", "pkg::run/2", EdgeKind::Calls, None)], ..Default::default() };
    let mut got = orphans_store_over(&reads).failed_refs_named(&ids(&["run"])).unwrap();
    got.sort_by(|a, b| (&a.path, &a.language).cmp(&(&b.path, &b.language)));
    assert_eq!(got, vec![
        FailedRef { name_tail:"run".into(), reference_name:"pkg::run/2".into(), reference_kind:"calls".into(), language:"".into(), path:"caller.rs".into(), line:14, from_node:"src".into(), from_path:"caller.rs".into(), from_start:10, from_end:20, from_start_column:2, from_end_column:9 },
        FailedRef { name_tail:"run".into(), reference_name:"pkg::run/2".into(), reference_kind:"calls".into(), language:"rust".into(), path:"caller.rs".into(), line:14, from_node:"src".into(), from_path:"caller.rs".into(), from_start:10, from_end:20, from_start_column:2, from_end_column:9 },
        FailedRef { name_tail:"run".into(), reference_name:"pkg::run/2".into(), reference_kind:"calls".into(), language:"rust".into(), path:"use.rs".into(), line:14, from_node:"src".into(), from_path:"caller.rs".into(), from_start:10, from_end:20, from_start_column:2, from_end_column:9 },
    ]);
}

#[test]
fn failed_refs_named_uses_kind_specific_import_tail() {
    let reads = Reads { nodes: vec![node("src", "Caller", "function", "caller.rs")], failed: vec![reference("src", "package:app/widget.dart", EdgeKind::Imports, None)], ..Default::default() };
    let got = orphans_store_over(&reads).failed_refs_named(&ids(&["widget"])).unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].name_tail, "widget");
    assert_eq!(got[0].reference_kind, "imports");
}

#[test]
fn empty_id_and_name_lists_do_not_read() {
    let reads = Reads::default();
    let store = orphans_store_over(&reads);
    assert!(store.nodes_by_ids(&[]).unwrap().is_empty());
    assert!(store.details(&[]).unwrap().is_empty());
    assert!(store.incoming_uses(&[]).unwrap().is_empty());
    assert!(store.parents(&[]).unwrap().is_empty());
    assert!(store.types_named(&[], &["class"]).unwrap().is_empty());
    assert!(store.conformances(&[]).unwrap().is_empty());
    assert!(store.member_names(&[]).unwrap().is_empty());
    assert!(store.external_conformances(&[]).unwrap().is_empty());
    assert!(store.failed_refs_named(&[]).unwrap().is_empty());
    assert_eq!(reads.calls.get(), 0);
}
