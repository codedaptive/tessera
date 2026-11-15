//! `split_identifier_segments`: the fork's `splitIdentifierSegments` (identifier-segments.ts).

use std::sync::OnceLock;

use regex::Regex;

/// Bounds that keep degenerate identifiers (minified names, hashes) out: segments outside them carry no prose
/// signal.
const MIN_SEGMENT_CHARS: usize = 2;
const MAX_SEGMENT_CHARS: usize = 32;
const MAX_SEGMENTS_PER_NAME: usize = 12;

/// A symbol or file name split into lowercase word segments, deduplicated, in order, at most 12.
///
/// Runs of Unicode letters and digits are split before an uppercase letter that follows a lowercase letter or a
/// digit (a camelCase hump) and before the last uppercase letter of an acronym run when a lowercase one follows
/// (`HTMLParser` → html, parser). Digits stay glued to their word (`base64Encode` → base64, encode). Segments
/// shorter than 2 or longer than 32 UTF-16 units, and digit-only ones, are dropped.
pub fn split_identifier_segments(name: &str) -> Vec<String> {
    static RUN: OnceLock<Regex> = OnceLock::new();
    static DIGITS: OnceLock<Regex> = OnceLock::new();
    let run_re = RUN.get_or_init(|| Regex::new(r"[\p{L}\p{N}]+").expect("valid regex"));
    let digits = DIGITS.get_or_init(|| Regex::new(r"^\p{N}+$").expect("valid regex"));
    let mut out: Vec<String> = Vec::new();
    for run in run_re.find_iter(name) {
        for part in humps(run.as_str()) {
            if out.len() >= MAX_SEGMENTS_PER_NAME {
                return out;
            }
            let seg = part.to_lowercase();
            // UTF-16 code units: the fork's JavaScript `.length`.
            let len = seg.encode_utf16().count();
            if !(MIN_SEGMENT_CHARS..=MAX_SEGMENT_CHARS).contains(&len) || digits.is_match(&seg) {
                continue;
            }
            if !out.contains(&seg) {
                out.push(seg);
            }
        }
    }
    out
}

/// `run` split at the camelCase and acronym boundaries (the fork's lookaround split
/// `(?<=[\p{Ll}\p{N}])(?=\p{Lu})|(?<=\p{Lu})(?=\p{Lu}\p{Ll})`).
fn humps(run: &str) -> Vec<&str> {
    let chars: Vec<(usize, char)> = run.char_indices().collect();
    let class: Vec<Class> = chars.iter().map(|&(_, c)| classify(c)).collect();
    let mut parts = Vec::new();
    let mut start = 0;
    for j in 1..chars.len() {
        let hump = matches!(class[j - 1], Class::Lower | Class::Digit) && class[j] == Class::Upper;
        let acronym_end = class[j - 1] == Class::Upper
            && class[j] == Class::Upper
            && class.get(j + 1) == Some(&Class::Lower);
        if hump || acronym_end {
            parts.push(&run[start..chars[j].0]);
            start = chars[j].0;
        }
    }
    parts.push(&run[start..]);
    parts
}

#[derive(PartialEq)]
enum Class {
    Lower,
    Upper,
    Digit,
    Other,
}

/// The general category that matters to `humps`: Ll, Lu, N or anything else.
fn classify(c: char) -> Class {
    static LL: OnceLock<Regex> = OnceLock::new();
    static LU: OnceLock<Regex> = OnceLock::new();
    static N: OnceLock<Regex> = OnceLock::new();
    let mut buf = [0u8; 4];
    let s = c.encode_utf8(&mut buf);
    if LL
        .get_or_init(|| Regex::new(r"^\p{Ll}$").expect("valid regex"))
        .is_match(s)
    {
        Class::Lower
    } else if LU
        .get_or_init(|| Regex::new(r"^\p{Lu}$").expect("valid regex"))
        .is_match(s)
    {
        Class::Upper
    } else if N
        .get_or_init(|| Regex::new(r"^\p{N}$").expect("valid regex"))
        .is_match(s)
    {
        Class::Digit
    } else {
        Class::Other
    }
}
