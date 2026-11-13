//! `bare_call_receiver`: what a call recorded by its bare name is written on (fork `name-matcher.ts:4325-4351`).

use regex::Regex;

use crate::rust::rust_byte_column;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

/// The fork's `[\w$]`: JavaScript's `\w` is ASCII-only.
fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

/// Where the fork's call pattern (`:4330`) first matches in `text`. The `regex` crate has no lookbehind, so the
/// `(?<![\w$])` before the name is checked by hand at each place the name is written.
fn call_at(text: &str, call: &Regex, name: &str) -> Option<usize> {
    text.match_indices(name).map(|(at, _)| at).find(|&at| {
        !text[..at].chars().next_back().is_some_and(is_word) && call.is_match(&text[at..])
    })
}

/// The text the fork searches (`:4337-4345`): the reference's line from its column, or the line and the 7 after it
/// joined when the line holds no call or holds the name before the call; with the call's offset in it.
fn call_text(r: &UnresolvedRef, ctx: &dyn ResolutionContext, call: &Regex) -> Option<(String, usize)> {
    let source = ctx.read_file(&r.file_path)?;
    let first = usize::try_from(r.line).ok()?.checked_sub(1)?;
    let span: Vec<&str> = source
        .split('\n')
        .skip(first)
        .take(8)
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect();
    let line = span.first().copied().unwrap_or("");
    let text = &line[rust_byte_column(line, r.column)..];
    let name = r.reference_name.as_str();
    if let Some(at) = call_at(text, call, name).filter(|&at| text.find(name) == Some(at)) {
        return Some((text.to_owned(), at));
    }
    let joined = span.join("\n");
    let text = &joined[rust_byte_column(&joined, r.column)..];
    Some((text.to_owned(), call_at(text, call, name)?))
}

/// The fork's `^[A-Za-z_$][\w$]*$`.
fn is_identifier(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_' || c == '$') && name.chars().all(is_word)
}

/// The fork's `head.slice(-40)`: the last 40 UTF-16 units, never splitting a character.
fn last_forty(head: &str) -> &str {
    let mut units = 0;
    let start = head
        .char_indices()
        .rev()
        .take_while(|(_, c)| {
            units += c.len_utf16();
            units <= 40
        })
        .last()
        .map_or(head.len(), |(at, _)| at);
    &head[start..]
}

/// The receiver a `calls` reference to a plain identifier is written on: `Some("self")` for `this.`, `self.`,
/// `Self.`, `super.` or `super(…).`; the receiver's last 40 UTF-16 units otherwise; `None` for a call written bare or
/// not found within the reference's line and the 7 after it. The fork's JS-only parts are left out: the `links`
/// between `this` and the method, and the JS global `self` check (`isJsGlobalSelf`). `UnresolvedRef.column` is read
/// as UTF-16 units, as the fork's string slice does, through `rust_byte_column`.
pub(crate) fn bare_call_receiver(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<String> {
    if r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) || !is_identifier(&r.reference_name) {
        return None;
    }
    let call = Regex::new(&format!(
        r"^{}\s*(?:<[^<>()]*>|\[(?:[^\[\]]|\[[^\[\]]*\])*\])?\s*[({{]",
        regex::escape(&r.reference_name)
    ))
    .ok()?;
    let (text, at) = call_text(r, ctx, &call)?;
    let before = text[..at].trim_end();
    let before = before.strip_suffix('.')?;
    let head = before.strip_suffix('?').unwrap_or(before).trim_end();
    let on_self = Regex::new(r"(?:^|[^0-9A-Za-z_$.])(?:this|self|super|Self)$").ok()?;
    let super_call = Regex::new(r"(?:^|[^0-9A-Za-z_$.])super\s*\([^()]*\)$").ok()?;
    if on_self.is_match(head) || super_call.is_match(head) {
        return Some("self".to_owned());
    }
    Some(last_forty(head).to_owned())
}
