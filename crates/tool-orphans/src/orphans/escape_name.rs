//! `escape_name`: an identifier escaped for a ripgrep regex (fork orphans.ts `escapeName`).

/// `name`, an identifier (letters, numbers, `_` and `$`), escaped for a ripgrep regex: `$` is its only
/// metacharacter.
pub(super) fn escape_name(name: &str) -> String {
    name.replace('$', r"\$")
}
