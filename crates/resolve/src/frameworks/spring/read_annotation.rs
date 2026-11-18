//! One Java or Kotlin annotation with its arguments (fork 4fdda779 src/resolution/frameworks/java.ts:626-661).

use super::annotation::Annotation;
use super::read_identifier::read_identifier;
use super::skip_group::skip_group;
use crate::synthesis::js_code_binds_name::skip_js_space;
use ::shared::Language;

/// The byte offset past a dotted name (`a.b.Name`) starting at `from`, or `None` when no identifier starts a part.
fn read_name(s: &str, from: usize) -> Option<usize> {
    let mut j = from;
    loop {
        j += read_identifier(s, j)?.len();
        if s.as_bytes().get(j) != Some(&b'.') {
            return Some(j);
        }
        j += 1;
    }
}

/// The annotation at `at`: `@Name`, `@a.b.Name`, Kotlin's `@field:Name` or `@[A B]`, its arguments read as a
/// balanced group so a `)` in a string or a nested annotation does not end it. `end` is past the arguments, or past
/// the whitespace after a bare name (the fork's JavaScript `\s`). `None` when no annotation is there or its
/// arguments never close.
pub(super) fn read_annotation(s: &str, at: usize, lang: Language) -> Option<Annotation<'_>> {
    let bytes = s.as_bytes();
    if bytes.get(at) != Some(&b'@') {
        return None;
    }
    let kotlin = lang == Language::Kotlin;
    if kotlin && bytes.get(at + 1) == Some(&b'[') {
        return Some(Annotation { args: "", end: skip_group(s, at + 1)? });
    }
    let mut i = read_name(s, at + 1)?;
    // A Kotlin use-site target: `@field:Name`, `@get:Name`.
    if kotlin && bytes.get(i) == Some(&b':') {
        i = read_name(s, i + 1)?;
    }
    let next = skip_js_space(s, i);
    if bytes.get(next) != Some(&b'(') {
        return Some(Annotation { args: "", end: next });
    }
    let end = skip_group(s, next)?;
    Some(Annotation { args: &s[next + 1..end - 1], end })
}
