//! `cached_regex`: compiled regexes shared by pattern text, so a pattern built from a name compiles once per thread.

use crate::store_context::LruMemo;
use regex::Regex;
use std::cell::RefCell;
use std::sync::Arc;

/// Patterns one thread keeps; past it the least recently used pattern is evicted. A hit costs a lookup and a miss a
/// compile. Name-built patterns (one per name and pattern shape, several shapes per name) outnumber 512 on a large
/// repository, so a cache emptied whole at 512 kept missing its hot names; 4096 keeps the recent names of a batch
/// compiled while still capping what a thread retains, and an evicted pattern costs only its compile again.
const CAPACITY: usize = 4096;

/// The compiled `pattern`, from this thread's cache when it is there. Patterns built from a name (a reference's, a
/// receiver's or a method's) repeat across the references of one name, and fixed patterns repeat on every call, so
/// compiling each once saves a compile per reference or call; the cache holds at most `CAPACITY` patterns, evicting
/// the least recently used. `None` when `pattern` does not compile; an invalid pattern is not cached.
pub fn cached_regex(pattern: &str) -> Option<Arc<Regex>> {
    thread_local! {
        static PATTERNS: RefCell<LruMemo<Arc<Regex>>> = RefCell::new(LruMemo::new(CAPACITY));
    }
    PATTERNS.with(|patterns| {
        let mut patterns = patterns.borrow_mut();
        if let Some(regex) = patterns.get(pattern) {
            return Some(regex);
        }
        let regex = Arc::new(Regex::new(pattern).ok()?);
        patterns.insert(pattern, Arc::clone(&regex));
        Some(regex)
    })
}
