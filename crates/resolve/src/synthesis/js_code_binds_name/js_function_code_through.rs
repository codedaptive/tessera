//! The function's lines from its first through a given line, comments blanked (4fdda779 name-matcher.ts:13948-13975).

use std::cell::RefCell;
use std::sync::{Arc, Weak};

use ::resolve_base::lru_memo::LruMemo;
use ::shared::Node;
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};

/// Stripped functions one thread keeps, as the fork's `JS_FN_CODE_KEEP`: a minified bundle's calls fall in few
/// functions, so a small memo holds the hot ones.
const KEEP: usize = 64;

/// A whole function's lines, joined with `\n` and comments blanked, and the byte offset where each of its lines ends
/// in that text.
struct StrippedFunction {
    code: String,
    line_ends: Vec<usize>,
}

/// Lines `func.start_line` through `line` of `all` (`file_path`'s lines; or through the function's last, when it ends
/// sooner), joined with `\n` and comments blanked; empty when `line` is before the function. Stripping keeps every
/// line's length in bytes, so the whole function is stripped and cut at that line's end, as the fork cuts it.
///
/// Each thread remembers the last `KEEP` stripped functions (the fork's `JS_FN_CODE`), keyed by path, start and end
/// line, since every dotted call in a function strips that same function again. An entry holds a `Weak` to the
/// lines it was stripped from and is used only for that very allocation, so the text is always that of the `all`
/// passed in: a changed file, or a new context's lines, misses. The weak count keeps the allocation's address from
/// being reused while the entry lives, so the resolver's `clear_caches` need not clear this memo.
pub(super) fn js_function_code_through(func: &Node, all: &Arc<[String]>, file_path: &str, line: u32) -> String {
    let index = |n: u32| usize::try_from(n).unwrap_or(usize::MAX);
    let start = index(func.start_line);
    let line = index(line);
    // The fork's `min(line, startLine - 1 + lines) - startLine` is negative, giving nothing, exactly when `line` is
    // before the function or the function has no lines.
    if line < start {
        return String::new();
    }
    let function = stripped_function(func, all, file_path);
    let last = (line - start).min(function.line_ends.len().saturating_sub(1));
    function.line_ends.get(last).map_or_else(String::new, |&end| function.code[..end].to_string())
}

/// The function's stripped text, from this thread's memo when it was stripped from `all` itself.
fn stripped_function(func: &Node, all: &Arc<[String]>, file_path: &str) -> Arc<StrippedFunction> {
    thread_local! {
        static FUNCTIONS: RefCell<LruMemo<(Weak<[String]>, Arc<StrippedFunction>)>> =
            RefCell::new(LruMemo::new(KEEP));
    }
    let key = format!("{file_path}\0{}\0{}", func.start_line, func.end_line);
    let hit = FUNCTIONS.with(|memo| memo.borrow_mut().get(&key));
    if let Some((lines, function)) = hit {
        if std::ptr::addr_eq(Weak::as_ptr(&lines), Arc::as_ptr(all)) {
            return function;
        }
    }
    let index = |n: u32| usize::try_from(n).unwrap_or(usize::MAX);
    let lines = all
        .get(index(func.start_line).saturating_sub(1)..index(func.end_line).min(all.len()))
        .unwrap_or_default();
    let line_ends = lines
        .iter()
        .scan(0, |offset, l| {
            *offset += l.len() + 1;
            Some(*offset - 1)
        })
        .collect();
    let function = Arc::new(StrippedFunction {
        code: strip_comments_for_regex(&lines.join("\n"), CommentLang::JavaScript),
        line_ends,
    });
    FUNCTIONS.with(|memo| memo.borrow_mut().insert(&key, (Arc::downgrade(all), Arc::clone(&function))));
    function
}
