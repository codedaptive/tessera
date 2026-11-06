use super::rank_fixture::{catalog, node, of_kind};
use crate::shared::NodeKind;

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| w.to_string()).collect()
}

#[test]
fn names_come_in_segment_key_order_and_repeat_before_deduplication() {
    let cat = catalog(&[node("1", "ParseConfig", "a.rs"), node("2", "LoadConfig", "a.rs")]);
    assert_eq!(
        cat.segment_candidate_names(&words(&["parse", "config"]), 10),
        vec!["LoadConfig", "ParseConfig", "ParseConfig"]
    );
}

#[test]
fn the_limit_cuts_the_list_in_that_order() {
    let cat = catalog(&[node("1", "ParseConfig", "a.rs"), node("2", "LoadConfig", "a.rs")]);
    assert_eq!(
        cat.segment_candidate_names(&words(&["parse", "config"]), 2),
        vec!["LoadConfig", "ParseConfig"]
    );
}

#[test]
fn a_word_no_live_segment_carries_proposes_nothing() {
    let cat = catalog(&[of_kind(NodeKind::File, node("1", "ParseConfig", "a.rs"))]);
    assert!(cat.segment_candidate_names(&words(&["parse", "zzz"]), 10).is_empty());
}
