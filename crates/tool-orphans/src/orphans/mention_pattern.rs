//! `mention_pattern`: the text-mention check's ripgrep pattern (fork orphans.ts `mentionPattern`).

use super::escape_name::escape_name;

/// A character that is not an identifier character, in ripgrep's syntax.
const NON_IDENT: &str = r"[^\p{L}\p{N}_$]";

/// The ripgrep pattern matching any of `names` with no identifier character on either side (the line's start or end
/// counts as a boundary). `names` must be identifiers; `$` is escaped.
pub fn mention_pattern(names: &[String]) -> String {
    let alternatives: Vec<String> = names.iter().map(|name| escape_name(name)).collect();
    format!("(?:^|{NON_IDENT})(?:{})(?:{NON_IDENT}|$)", alternatives.join("|"))
}
