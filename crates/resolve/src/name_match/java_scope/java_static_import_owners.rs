//! `java_static_import_owners`: the types whose `member` a Java file's static imports bring into scope.

use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;

// Fork `name-matcher.ts:5056`, with JavaScript's ASCII `\w` written out (Rust's `\w` is Unicode).
static STATIC_IMPORT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^\s*import\s+static\s+([A-Za-z0-9_.$]+)\s*\.\s*(\*|[A-Za-z0-9_$]+)\s*;")
        .unwrap_or_else(|err| panic!("invalid Java static import regex: {err}"))
});

/// The simple names of the types `text`'s `import static a.b.Owner.*;` lines name, and of those whose
/// `import static a.b.Owner.<member>;` names `member` (fork `javaStaticImportsOf`, `name-matcher.ts:5045-5064`, read
/// the way `isJavaMethodInScope` asks it at 5004: the owner imported whole, or `Owner.<member>` imported).
pub(crate) fn java_static_import_owners(text: &str, member: &str) -> HashSet<String> {
    STATIC_IMPORT
        .captures_iter(text)
        .filter(|m| &m[2] == "*" || &m[2] == member)
        .filter_map(|m| m[1].rsplit('.').next().map(str::to_owned))
        .collect()
}
