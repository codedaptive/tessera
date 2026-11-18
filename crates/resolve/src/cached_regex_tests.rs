use crate::cached_regex::cached_regex;
use std::sync::Arc;

#[test]
fn zut_regex_once_cached_valid_pattern_matches_and_preserves_text() {
    let regex = cached_regex(r"^a\.b$").unwrap();
    assert_eq!(regex.as_str(), r"^a\.b$");
    assert!(regex.is_match("a.b"));
    assert!(!regex.is_match("aXb"));
    assert!(!regex.is_match("xa.b"));
}

#[test]
fn zut_regex_once_cached_invalid_pattern_returns_none_each_time() {
    assert!(cached_regex("(").is_none());
    assert!(cached_regex("(").is_none());
}

#[test]
fn zut_regex_once_cached_same_pattern_shares_arc_on_one_thread() {
    let first = cached_regex("^reuse_this_pattern$").unwrap();
    let second = cached_regex("^reuse_this_pattern$").unwrap();
    assert!(Arc::ptr_eq(&first, &second));
}

#[test]
fn zut_cached_regex_evicts_after_capacity() {
    let first = cached_regex("^eviction_early$").unwrap();
    for i in 0..600 {
        cached_regex(&format!("^eviction_distinct_{i}$")).unwrap();
    }
    let early_again = cached_regex("^eviction_early$").unwrap();
    assert!(!Arc::ptr_eq(&first, &early_again));
    assert!(first.is_match("eviction_early"));
    assert!(early_again.is_match("eviction_early"));
}

#[test]
fn zut_regex_once_cached_patterns_still_match_after_capacity_is_exceeded() {
    let first = cached_regex("^early_pattern$").unwrap();
    for i in 0..600 {
        assert!(cached_regex(&format!("^distinct_{i}$")).unwrap().is_match(&format!("distinct_{i}")));
    }
    let early_again = cached_regex("^early_pattern$").unwrap();
    let late = cached_regex("^late_pattern$").unwrap();
    assert!(first.is_match("early_pattern"));
    assert!(early_again.is_match("early_pattern"));
    assert!(!early_again.is_match("late_pattern"));
    assert!(late.is_match("late_pattern"));
    assert!(!late.is_match("early_pattern"));
}
