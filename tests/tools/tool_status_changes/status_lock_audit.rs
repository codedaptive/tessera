//! Status calls share sync's measurement capacity, so these tests serialize them with `status_calls()`.
//! The source audit scans Rust files under `tests/tools` for `#[test]` bodies containing the tool name or a
//! same-file helper call whose body contains it, and checks for the lock text before the first such occurrence.
//! A second test checks that a panic while holding the lock does not block the next caller.

use std::ops::Range;
use std::path::{Path, PathBuf};

use super::status_calls::status_calls;

const TOOL: &[u8] = b"codegraph_status";
const LOCK: &[u8] = b"status_calls()";
/// The fewest status-calling tests the audit expects to find, so a parser that finds none cannot pass.
const AT_LEAST: usize = 10;

/// A source file at the same byte offsets in two forms. `code` has its comments blanked; `shape` also blanks the
/// insides of string and char literals, so its braces and `fn` keywords are real code.
struct Masked {
    code: Vec<u8>,
    shape: Vec<u8>,
}

/// One `fn` item: its name, the byte range of its body (braces included), and whether it is marked `#[test]`.
struct Item {
    name: String,
    body: Range<usize>,
    test: bool,
}

fn is_ident(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

fn blank(bytes: &mut [u8], range: Range<usize>) {
    bytes[range].iter_mut().for_each(|b| *b = b' ');
}

/// The end of the nested block comment that opens at `start`.
fn block_comment_end(src: &[u8], start: usize) -> usize {
    let (mut depth, mut i) = (0, start);
    while i < src.len() {
        match &src[i..(i + 2).min(src.len())] {
            b"/*" => (depth, i) = (depth + 1, i + 2),
            b"*/" if depth == 1 => return i + 2,
            b"*/" => (depth, i) = (depth - 1, i + 2),
            _ => i += 1,
        }
    }
    src.len()
}

/// The end of the string literal whose contents start at `from`, past its closing quote.
fn string_end(src: &[u8], from: usize) -> usize {
    let mut i = from;
    while i < src.len() {
        match src[i] {
            b'\\' => i += 2,
            b'"' => return i + 1,
            _ => i += 1,
        }
    }
    src.len()
}

/// The raw string (`r"…"`, `r#"…"#`) starting at `start`, as (contents, end), when one starts there.
fn raw_string(src: &[u8], start: usize) -> Option<(Range<usize>, usize)> {
    let lone = |at: usize| at == 0 || !is_ident(src[at - 1]);
    let prefixed = lone(start) || (start > 0 && src[start - 1] == b'b' && lone(start - 1));
    let hashes = src[start + 1..].iter().take_while(|b| **b == b'#').count();
    let open = start + 1 + hashes;
    if !prefixed || src.get(open) != Some(&b'"') {
        return None;
    }
    let mut close = vec![b'"'];
    close.extend(std::iter::repeat_n(b'#', hashes));
    let inner = find(&src[open + 1..], &close).map_or(src.len(), |at| open + 1 + at);
    Some((open + 1..inner, (inner + close.len()).min(src.len())))
}

/// The char literal at `start` as its end, or `None` for a lifetime.
fn char_end(src: &[u8], start: usize) -> Option<usize> {
    match src.get(start + 1) {
        Some(b'\\') => Some(start + 2 + src[start + 2..].iter().position(|b| *b == b'\'')? + 1),
        Some(_) if src.get(start + 2) == Some(&b'\'') => Some(start + 3),
        _ => None,
    }
}

fn masked(src: &[u8]) -> Masked {
    let (mut code, mut shape) = (src.to_vec(), src.to_vec());
    let mut i = 0;
    while i < src.len() {
        let next = src.get(i + 1).copied();
        i = match (src[i], next) {
            (b'/', Some(b'/')) => {
                let end = src[i..].iter().position(|b| *b == b'\n').map_or(src.len(), |at| i + at);
                blank(&mut code, i..end);
                blank(&mut shape, i..end);
                end
            }
            (b'/', Some(b'*')) => {
                let end = block_comment_end(src, i);
                blank(&mut code, i..end);
                blank(&mut shape, i..end);
                end
            }
            (b'"', _) => {
                let end = string_end(src, i + 1);
                blank(&mut shape, i + 1..end.saturating_sub(1).max(i + 1));
                end
            }
            (b'r', Some(b'"' | b'#')) => match raw_string(src, i) {
                Some((inner, end)) => {
                    blank(&mut shape, inner);
                    end
                }
                None => i + 1,
            },
            (b'\'', _) => match char_end(src, i) {
                Some(end) => {
                    blank(&mut shape, i + 1..end - 1);
                    end
                }
                None => i + 1,
            },
            _ => i + 1,
        };
    }
    Masked { code, shape }
}

/// The byte after the brace that closes the one at `open`.
fn close_of(shape: &[u8], open: usize) -> usize {
    let mut depth = 0;
    for (at, b) in shape.iter().enumerate().skip(open) {
        match b {
            b'{' => depth += 1,
            b'}' if depth == 1 => return at + 1,
            b'}' => depth -= 1,
            _ => {}
        }
    }
    shape.len()
}

/// Find `fn ` items with bodies, including nested functions and methods, in the masked source.
fn items(m: &Masked) -> Vec<Item> {
    let s = &m.shape;
    let starts = (0..s.len().saturating_sub(3)).filter(|&at| &s[at..at + 3] == b"fn " && (at == 0 || !is_ident(s[at - 1])));
    starts
        .filter_map(|at| {
            let name_start = at + 3 + s[at + 3..].iter().take_while(|b| b.is_ascii_whitespace()).count();
            let name_end = name_start + s[name_start..].iter().take_while(|b| is_ident(**b)).count();
            let open = name_end + s[name_end..].iter().position(|b| *b == b'{' || *b == b';')?;
            if s[open] == b';' {
                return None;
            }
            let item_start = s[..at].iter().rposition(|b| matches!(b, b'}' | b';' | b'{')).map_or(0, |p| p + 1);
            Some(Item {
                name: String::from_utf8_lossy(&s[name_start..name_end]).into_owned(),
                body: open..close_of(s, open),
                test: find(&s[item_start..at], b"#[test]").is_some(),
            })
        })
        .collect()
}

/// The first call of `name` (`name(` or `.name(`, not part of a longer identifier) in `code`.
fn first_call(code: &[u8], name: &str) -> Option<usize> {
    let needle = format!("{name}(");
    let needle = needle.as_bytes();
    (0..code.len().saturating_sub(needle.len() - 1))
        .find(|&at| code[at..].starts_with(needle) && (at == 0 || !is_ident(code[at - 1])))
}

/// The status-calling tests of one file, as (test name, whether it takes the lock before its first status call).
fn status_tests(src: &[u8]) -> Vec<(String, bool)> {
    let m = masked(src);
    let all = items(&m);
    let helpers: Vec<&str> = all
        .iter()
        .filter(|f| !f.test && find(&m.code[f.body.clone()], TOOL).is_some())
        .map(|f| f.name.as_str())
        .collect();
    all.iter()
        .filter(|f| f.test)
        .filter_map(|f| {
            let body = &m.code[f.body.clone()];
            let first_status = helpers
                .iter()
                .filter_map(|h| first_call(body, h))
                .chain(find(body, TOOL))
                .min()?;
            let locked = find(body, LOCK).is_some_and(|lock| lock < first_status);
            Some((f.name.clone(), locked))
        })
        .collect()
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn every_status_calling_test_takes_the_status_lock_first() {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/tools"));
    let mut files = Vec::new();
    rust_files(root, &mut files);
    files.sort();
    let (mut found, mut breaches) = (0, Vec::new());
    for path in files.iter().filter(|p| !p.ends_with(file!())) {
        for (test, locked) in status_tests(&std::fs::read(path).unwrap()) {
            found += 1;
            if !locked {
                breaches.push(format!("{}::{test}", path.strip_prefix(root).unwrap().display()));
            }
        }
    }
    assert!(found >= AT_LEAST, "found {found} status-calling tests under tests/tools, expected at least {AT_LEAST}");
    assert!(
        breaches.is_empty(),
        "status-calling tests that do not take `let _status = status_calls();` before their first status call:\n{}",
        breaches.join("\n")
    );
}

#[test]
fn the_status_lock_survives_a_test_that_panicked_holding_it() {
    let holder = std::thread::spawn(|| {
        let _status = status_calls();
        panic!("a status test failed while holding the status lock");
    });
    assert!(holder.join().is_err());
    drop(status_calls());
}
