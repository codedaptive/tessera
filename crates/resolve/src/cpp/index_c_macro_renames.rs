//! `index_c_macro_renames`: the names a C or C++ file's object-like macros rename.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

/// `#define sds hisds`, with a comment after it or none (fork `RENAME_LINE`, c-macro-renames.ts:41, `\w` spelled
/// ASCII as JavaScript's is).
static RENAME_LINE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^[ \t]*#[ \t]*define[ \t]+([A-Za-z_][A-Za-z0-9_]*)[ \t]+[A-Za-z_][A-Za-z0-9_]*[ \t]*(?:/[/*].*)?\r?$")
        .ok()
});

/// Adds to `names` each macro name `source` defines as another single name, found by a search for `define` followed
/// by a space or a tab (not `defined(X)`), since most of a file is no directive (fork `index`,
/// c-macro-renames.ts:44-56, keeping the names only).
pub(super) fn index_c_macro_renames(source: &str, names: &mut HashSet<String>) {
    let Some(rename) = RENAME_LINE.as_ref() else {
        return;
    };
    for (at, _) in source.match_indices("define") {
        if !matches!(source.as_bytes().get(at + 6), Some(b' ' | b'\t')) {
            continue;
        }
        let start = source[..at].rfind('\n').map_or(0, |n| n + 1);
        let end = source[at..].find('\n').map_or(source.len(), |n| at + n);
        if let Some(name) = rename.captures(&source[start..end]).and_then(|c| c.get(1)) {
            names.insert(name.as_str().to_owned());
        }
    }
}
