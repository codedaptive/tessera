//! `rust_captures`: owned captures with bounded reuse of source-reader regexes.

use regex::Regex;
use std::{cell::RefCell, collections::HashMap};

/// Captures, including the full match, with unmatched optional groups represented by empty text.
pub(crate) fn rust_captures(pattern: &str, text: &str) -> Option<Vec<String>> {
    thread_local! {
        // Method names enter patterns; a 256-pattern per-thread budget bounds retention as more names are indexed.
        static PATTERNS: RefCell<HashMap<String, Regex>> = RefCell::new(HashMap::new());
    }
    PATTERNS.with(|patterns| {
        let mut patterns = patterns.borrow_mut();
        if !patterns.contains_key(pattern) {
            let re = Regex::new(pattern).ok()?;
            if patterns.len() >= 256 {
                patterns.clear();
            }
            patterns.insert(pattern.to_string(), re);
        }
        Some(
            patterns
                .get(pattern)?
                .captures(text)?
                .iter()
                .map(|m| m.map_or(String::new(), |m| m.as_str().to_string()))
                .collect(),
        )
    })
}
