//! `cached_regex`: compiled regexes shared by pattern text, so a pattern built from a name compiles once per thread.

use crate::lru_memo::LruMemo;
use regex::Regex;
use std::cell::RefCell;
use std::sync::Arc;

/// Patterns one thread keeps; past it the least recently used pattern is evicted. A hit costs a lookup and a miss a
/// compile. Name-built patterns (one per name and pattern shape, several shapes per name) are many on a large
/// repository, and every resolver thread keeps its own. On one 2,853-file cold index, peak RSS was 1.82 GB at 512,
/// 2.10 GB at 1024 and 3.12 GB at 4096, with user CPU within a few seconds across the three; 1024 is the judgement
/// between them: a batch's hot names stay compiled at a bounded size, and an evicted pattern costs only its compile.
const CAPACITY: usize = 1024;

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
