//! `LruMemo::insert`: bounded by the capacity, the oldest entry evicted, a key replaced in place.

use super::lru_memo::LruMemo;

#[test]
fn a_full_memo_evicts_the_oldest_entry() {
    let mut memo = LruMemo::new(2);
    memo.insert("a", 1);
    memo.insert("b", 2);
    memo.insert("c", 3);
    assert_eq!(memo.entries.len(), 2);
    assert_eq!(memo.order.len(), 2);
    assert_eq!(memo.get("a"), None);
    assert_eq!(memo.get("b"), Some(2));
}

#[test]
fn inserting_a_key_again_replaces_its_answer() {
    let mut memo = LruMemo::new(2);
    memo.insert("a", 1);
    memo.insert("a", 5);
    assert_eq!(memo.entries.len(), 1);
    assert_eq!(memo.order.len(), 1);
    assert_eq!(memo.get("a"), Some(5));
}

#[test]
fn a_capacity_of_zero_keeps_nothing() {
    let mut memo = LruMemo::new(0);
    memo.insert("a", 1);
    assert_eq!(memo.get("a"), None);
    assert!(memo.order.is_empty());
}
