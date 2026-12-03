//! `php_self_receiver`: how a bare PHP method name was written at its call site.

use ::resolve_base::cached_regex::cached_regex;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{EdgeKind, Language, ReferenceKind};

/// Whose method a `$this`/`self`/`static`/`parent` call names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PhpSelfVia {
    /// `$this->m()`, `$this?->m()`, `self::m()`, `static::m()`: the enclosing class's own or inherited method.
    SelfOwn,
    /// `parent::m()`: an ancestor's.
    Parent,
}

/// How PHP `calls` reference `r` to a plain name (`^\w+$`) was written on `line`, the text of its line (fork
/// `phpSelfReceiver`, `name-matcher.ts:9177-9190`): `$this\s*\??->\s*name\s*\(`, `self\s*::\s*name\s*\(` or `static\s*::\s*name\s*\(` give
/// `SelfOwn`, `parent::name(` gives `Parent`, anything else (or an empty line) `None`. A line the file lacks is the
/// caller's `None`. The name goes into the patterns unescaped, as the fork's does; it is word characters only.
pub(crate) fn php_self_receiver(r: &UnresolvedRef, line: &str) -> Option<PhpSelfVia> {
    let name = r.reference_name.as_str();
    if r.language != Language::Php
        || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls)
        || name.is_empty()
        || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return None;
    }
    if line.is_empty() {
        return None;
    }
    let own = format!(r"\$this\s*\??->\s*{name}\s*\(|(?-u:\b)(?:self|static)\s*::\s*{name}\s*\(");
    if cached_regex(&own)?.is_match(line) {
        return Some(PhpSelfVia::SelfOwn);
    }
    let parent = format!(r"(?-u:\b)parent\s*::\s*{name}\s*\(");
    cached_regex(&parent)?.is_match(line).then_some(PhpSelfVia::Parent)
}
