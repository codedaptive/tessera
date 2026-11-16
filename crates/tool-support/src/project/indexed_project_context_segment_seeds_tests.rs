use super::test_project::{node, TestProject};
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn function(name: &str) -> Node {
    node(name, NodeKind::Function, "src/a.rs", Language::Rust)
}

#[test]
fn rit_a_seed_is_a_live_name_sharing_two_query_words() {
    let dir = TestProject::with_rows(
        "seeds-live",
        &[function("ParseConfig"), function("LoadConfig"), function("RenderView")],
        &[],
        &[],
        false,
    );
    assert_eq!(
        dir.open().context_segment_seeds("parse config").unwrap(),
        vec!["ParseConfig"]
    );
}

#[test]
fn rit_a_name_held_only_by_a_file_or_an_import_is_never_a_seed() {
    let file = Node {
        kind: NodeKind::File,
        ..function("ParseConfig")
    };
    let dir = TestProject::with_rows("seeds-file-only", &[file], &[], &[], false);
    assert!(dir
        .open()
        .context_segment_seeds("parse config")
        .unwrap()
        .is_empty());
}

#[test]
fn rit_one_shared_word_is_not_enough_for_a_seed() {
    let dir = TestProject::with_rows(
        "seeds-one-word",
        &[function("LoadConfig")],
        &[],
        &[],
        false,
    );
    assert!(dir
        .open()
        .context_segment_seeds("parse config")
        .unwrap()
        .is_empty());
}

#[test]
fn rit_segment_vocab_cap_stale_names_do_not_consume_live_slots() {
    // Fork index.ts:2763-2772,3294: verify each seed before counting it.
    let mut nodes: Vec<Node> = ["ParseConfigA", "ParseConfigB", "ParseConfigC", "ParseConfigD", "ParseConfigE", "ParseConfigF", "ParseConfigG", "ParseConfigH", "ParseConfigI"]
        .iter().map(|name| node(name, NodeKind::Function, "src/stale.rs", Language::Rust)).collect();
    nodes.extend(["ParseConfigLiveA", "ParseConfigLiveB", "ParseConfigLiveC", "ParseConfigLiveD", "ParseConfigLiveE", "ParseConfigLiveF", "ParseConfigLiveG", "ParseConfigLiveH"]
        .iter().map(|name| node(name, NodeKind::Function, "src/live.rs", Language::Rust)));
    let dir = TestProject::with_rows("seeds-stale-before-limit", &nodes, &[], &[], false);
    let writer = ::store::Store::open_writer(&::store::location::database_path(dir.root())).unwrap();
    assert_eq!(writer.delete_file_rows("src/stale.rs").unwrap(), 9);
    writer.close().unwrap();
    assert_eq!(dir.open().context_segment_seeds("parse config").unwrap(), vec!["ParseConfigLiveA", "ParseConfigLiveB", "ParseConfigLiveC", "ParseConfigLiveD", "ParseConfigLiveE", "ParseConfigLiveF", "ParseConfigLiveG", "ParseConfigLiveH"]);
}

#[test]
fn rit_segment_vocab_cap_nine_live_names_are_ordered_and_capped_at_eight() {
    // Fork index.ts:2763-2772,3294.
    let nodes: Vec<Node> = ["ParseConfigI", "ParseConfigH", "ParseConfigG", "ParseConfigF", "ParseConfigE", "ParseConfigD", "ParseConfigC", "ParseConfigB", "ParseConfigA"]
        .iter().map(|name| function(name)).collect();
    let dir = TestProject::with_rows("seeds-live-limit", &nodes, &[], &[], false);
    assert_eq!(dir.open().context_segment_seeds("parse config").unwrap(), vec!["ParseConfigA", "ParseConfigB", "ParseConfigC", "ParseConfigD", "ParseConfigE", "ParseConfigF", "ParseConfigG", "ParseConfigH"]);
}
