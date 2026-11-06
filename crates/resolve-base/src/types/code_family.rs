//! `code_family`: the family of every code language (the fork's `CODE_FAMILY`).

use super::language_family::language_family;
use ::shared::Language;

/// The family of a code language: its `language_family`, else its own name's family for the standalone code
/// languages. `None` for config and markup (yaml, xml, liquid, ...), whose transitions stay open.
pub(crate) fn code_family(language: Language) -> Option<&'static str> {
    use ::shared::language::Language::*;
    if let Some(family) = language_family(language) {
        return Some(family);
    }
    match language {
        Python => Some("python"),
        Go => Some("go"),
        Rust => Some("rust"),
        Php => Some("php"),
        Ruby => Some("ruby"),
        Dart => Some("dart"),
        Lua | Luau => Some("lua"),
        R => Some("r"),
        Erlang => Some("erlang"),
        Pascal => Some("pascal"),
        Solidity => Some("solidity"),
        Nix => Some("nix"),
        Cobol => Some("cobol"),
        _ => None,
    }
}
