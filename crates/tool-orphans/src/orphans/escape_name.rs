//! `escape_name`: an identifier escaped for a regex (fork orphans.ts `escapeName`).

/// `name`, an identifier (letters, numbers, `_` and `$`), escaped for a regex: `$` is its only
/// metacharacter.
pub(super) fn escape_name(name: &str) -> String {
    name.replace('$', r"\$")
}
