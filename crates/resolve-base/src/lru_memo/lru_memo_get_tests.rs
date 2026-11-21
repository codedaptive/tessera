//! `LruMemo::get`: a hit gives a copy and refreshes the entry, a miss gives nothing.

use super::lru_memo::LruMemo;

#[test]
fn a_hit_gives_the_answer_and_a_miss_gives_none() {
    let mut memo = LruMemo::new(2);
    memo.insert("a", 1);
    assert_eq!(memo.get("a"), Some(1));
    assert_eq!(memo.get("b"), None);
}

#[test]
fn a_hit_makes_the_entry_the_most_recently_used() {
    let mut memo = LruMemo::new(2);
    memo.insert("a", 1);
    memo.insert("b", 2);
    assert_eq!(memo.get("a"), Some(1));
    memo.insert("c", 3);
    assert_eq!(memo.get("b"), None, "b was the least recently used");
    assert_eq!(memo.get("a"), Some(1));
    assert_eq!(memo.get("c"), Some(3));
    assert_eq!(memo.order.len(), memo.entries.len());
}
