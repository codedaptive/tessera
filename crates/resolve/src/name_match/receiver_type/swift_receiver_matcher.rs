//! `swift_receiver_matcher`: reads a Swift receiver's type off a line that declares it.

use crate::cached_regex::cached_regex;
use regex::Regex;
use std::cell::OnceCell;
use std::sync::Arc;

/// A type's optional type arguments (one level of nesting) and array ranks (fork `TYPE_ARGS`).
const TYPE_ARGS: &str = r"(?:<[^;=(){}<>]*(?:<[^;=(){}<>]*>[^;=(){}<>]*)*>)?\s*(?:\[[\s,]*\]\s*)*";

/// A constructor's argument list closed on the line (two levels of nesting, group 2), or left open at the line's end
/// (fork `SWIFT_UNCHAINED_CALL` without its look-ahead, which `unchained` applies).
const CALL_ARGS: &str = r"(?:(\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\))|\([^)]*$)";

/// Whether the closed argument list of a match is followed by a member (`.` or `?.`): then the value is what that
/// member returns, not the constructed type (fork `(?!\s*\??\.)`).
fn chained(rest: &str) -> bool {
    let rest = rest.trim_start();
    rest.strip_prefix('?').unwrap_or(rest).starts_with('.')
}

/// The raw types a Swift line declares `receiver` with, one per fork Swift receiver pattern that matches, most specific
/// first:
/// `receiver = Type(…)` (type arguments allowed), `let|var receiver = try|try!|try?|await Type(…)` with no member
/// after the call (`try! Realm().write {…}` is a value of what `write` returns, and a bare assignment through `try`
/// may be followed by more chain on the lines below), and `receiver: Type` (a binding or a parameter). Always `Some`,
/// the shape the other receiver matchers share: the escaped receiver always forms a pattern. Each pattern needs the
/// receiver literally, so a line without it declares nothing, and the patterns compile once, on the first line that
/// holds it; one that does not compile (past the regex size limit) leaves every line declaring nothing. Each capture
/// is the written type (`DiskStorage.Backend`), not yet normalized.
pub(crate) fn swift_receiver_matcher(receiver: &str) -> Option<impl Fn(&str) -> Vec<String>> {
    let receiver = receiver.to_string();
    let patterns = OnceCell::new();
    Some(move |line: &str| {
        if !line.contains(receiver.as_str()) {
            return Vec::new();
        }
        let Some((constructed, tried, annotated)) = patterns.get_or_init(|| swift_patterns(&receiver)) else {
            return Vec::new();
        };
        let mut found = Vec::new();
        if let Some(c) = constructed.captures(line) {
            found.push(c[1].to_string());
        }
        let unchained = tried.captures_iter(line).find(|c| match c.get(2) {
            Some(args) => !chained(&line[args.end()..]),
            None => true,
        });
        if let Some(c) = unchained {
            found.push(c[1].to_string());
        }
        if let Some(c) = annotated.captures(line) {
            found.push(c[1].to_string());
        }
        found
    })
}

/// The constructed, tried and annotated patterns for `receiver`; `None` when one does not compile.
fn swift_patterns(receiver: &str) -> Option<(Arc<Regex>, Arc<Regex>, Arc<Regex>)> {
    let r = regex::escape(receiver);
    let w = r"[A-Za-z0-9_]";
    let b = r"(?-u:\b)";
    Some((
        cached_regex(&format!(r"{b}{r}{b}\s*=\s*([A-Z][{w}.]*)\s*{TYPE_ARGS}\("))?,
        cached_regex(&format!(
            r"{b}(?:let|var)\s+{r}{b}\s*=\s*(?:try[!?]\s*|(?:try|await)\s+)+([A-Z][{w}.]*)\s*{TYPE_ARGS}{CALL_ARGS}"
        ))?,
        cached_regex(&format!(r"{b}{r}{b}\s*:\s*([A-Z][{w}.]*)"))?,
    ))
}
