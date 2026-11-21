use crate::cached_regex::cached_regex;
use std::collections::VecDeque;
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
    std::thread::spawn(|| {
        let first = "^eviction_first$".to_string();
        let mut entries = VecDeque::from([(first.clone(), cached_regex(&first).unwrap())]);

        // Probe the oldest entry after each insertion, rotating hits to the MRU end.
        for i in 0..65_536 {
            let hot = entries.back().unwrap().clone();
            let pattern = format!("^eviction_distinct_{i}$");
            entries.push_back((pattern.clone(), cached_regex(&pattern).unwrap()));
            let oldest = entries.pop_front().unwrap();
            let again = cached_regex(&oldest.0).unwrap();
            if Arc::ptr_eq(&oldest.1, &again) {
                entries.push_back(oldest);
                continue;
            }

            assert!(Arc::ptr_eq(&hot.1, &cached_regex(&hot.0).unwrap()), "recent hit was evicted: {}", hot.0);
            // Re-inserting the evicted entry displaces the next-oldest one.
            for (pattern, original) in entries.iter().skip(1) {
                assert!(Arc::ptr_eq(original, &cached_regex(pattern).unwrap()), "retained entry was evicted: {pattern}");
            }
            return;
        }
        panic!("cache did not evict an entry within the test's fill limit");
    })
    .join()
    .unwrap();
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
