//! A receiver named after a method's owner.

use super::receiver_names_owner::receiver_names_owner;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn a_shared_word_or_the_owners_name() {
    let m = node(
        "m",
        NodeKind::Method,
        "sorted",
        "TopKHeap::sorted",
        "A.swift",
        Language::Swift,
        1,
    );
    assert!(receiver_names_owner("heap", &m));
    assert!(receiver_names_owner("topKHeap", &m));
    assert!(!receiver_names_owner("arr", &m));
}
