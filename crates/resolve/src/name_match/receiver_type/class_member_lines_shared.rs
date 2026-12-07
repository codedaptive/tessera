//! `class_member_lines_shared`: the lines of a class body that declare its members, remembered per thread.

use std::cell::RefCell;
use std::sync::{Arc, OnceLock, Weak};

use regex::Regex;

use ::resolve_base::context::file_lines;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::lru_memo::LruMemo;
use ::shared::Node;

/// Classes one thread keeps. An entry is one class's member lines, a small copy of part of its file; a large repo
/// asks the same few classes thousands of times (every member reference through `class_member_type`), and an evicted
/// class costs only one re-read of its range.
const KEEP: usize = 4096;

/// A string or character literal, `//` comment, or one-line `/* … */` comment.
fn literal() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#""(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'"#).expect("valid regex"))
}

fn block_comment() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"/\*.*?\*/").expect("valid regex"))
}

/// The class's own member-declaration lines, each with the brace depth it starts at (fork `classMemberLines`): the
/// header (depth 0, a primary constructor's parameters) and the body (depth 1), with string contents emptied to `""`
/// and comments dropped; method, accessor and indexer bodies and nested types are deeper and left out, as are blank
/// lines. An unreadable file reads as blank lines, so it declares nothing.
///
/// Each thread remembers the last `KEEP` answers, keyed by path, start line and end line (the fork's `MEMBER_LINES`,
/// name-matcher.ts:23296-23311, keeps one unbounded map per context, keyed by class id; the `KEEP` bound is the
/// port's). An entry holds a `Weak` to the file's lines it was read from and is used only when `ctx` hands out that
/// very allocation again, so the answer is always the one these lines give: a changed file, or a new context's
/// lines, misses. The weak count keeps the allocation's address from being reused while the entry lives, so the
/// resolver's `clear_caches` need not clear this memo. An unreadable file's answer is not remembered.
pub(crate) fn class_member_lines_shared(
    cls: &Node,
    ctx: &dyn ResolutionContext,
) -> Arc<[(String, u32)]> {
    thread_local! {
        static ANSWERS: RefCell<LruMemo<(Weak<[String]>, Arc<[(String, u32)]>)>> =
            RefCell::new(LruMemo::new(KEEP));
    }
    let Some(lines) = file_lines(ctx, &cls.file_path) else {
        return member_lines(cls, &[]).into();
    };
    let key = format!("{}\0{}\0{}", cls.file_path, cls.start_line, cls.end_line);
    let hit = ANSWERS.with(|memo| memo.borrow_mut().get(&key));
    if let Some((witness, answer)) = hit {
        if std::ptr::addr_eq(Weak::as_ptr(&witness), Arc::as_ptr(&lines)) {
            return answer;
        }
    }
    let answer: Arc<[(String, u32)]> = member_lines(cls, &lines).into();
    ANSWERS.with(|memo| {
        memo.borrow_mut()
            .insert(&key, (Arc::downgrade(&lines), Arc::clone(&answer)))
    });
    answer
}

/// `cls`'s member lines read from its file's `lines`; a line past their end reads as blank.
fn member_lines(cls: &Node, lines: &[String]) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    let mut depth: u32 = 0;
    let mut in_comment = false;
    for line in cls.start_line..=cls.end_line {
        let mut raw = lines
            .get(line as usize - 1)
            .map(String::as_str)
            .unwrap_or("");
        if in_comment {
            let Some(close) = raw.find("*/") else {
                continue;
            };
            raw = &raw[close + 2..];
            in_comment = false;
        }
        let text = literal().replace_all(raw, "\"\"");
        let text = block_comment().replace_all(&text, " ");
        let mut text = match text.find("//") {
            Some(at) => text[..at].to_string(),
            None => text.into_owned(),
        };
        if let Some(open) = text.find("/*") {
            text.truncate(open);
            in_comment = true;
        }
        if depth <= 1 && !text.trim().is_empty() {
            out.push((text.clone(), depth));
        }
        for ch in text.chars() {
            match ch {
                '{' => depth += 1,
                '}' => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
    }
    out
}
