//! `is_cpp_keyword`: the fork's `CPP_KEYWORDS`.

use super::{is_cpp_paren_keyword, is_cpp_type_keyword};

/// The keywords besides the type and parenthesized ones.
const OTHER_KEYWORDS: &[&[u8]] = &[
    b"const", b"volatile", b"static", b"extern", b"inline", b"virtual", b"explicit", b"constexpr", b"consteval",
    b"constinit", b"friend", b"mutable", b"thread_local", b"register", b"typedef", b"using", b"template",
    b"typename", b"class", b"struct", b"union", b"enum", b"namespace", b"operator", b"goto", b"break", b"continue",
    b"default", b"public", b"private", b"protected", b"this", b"true", b"false", b"nullptr", b"and", b"or", b"not",
    b"xor", b"bitand", b"bitor", b"compl", b"and_eq", b"or_eq", b"xor_eq", b"not_eq",
];

/// Whether `word` is a C++ keyword the declarator scans know: a type keyword, a keyword taking a parenthesized
/// operand, or one of the others (specifiers, class keys, access, literals, alternative operators).
pub(crate) fn is_cpp_keyword(word: &[u8]) -> bool {
    is_cpp_type_keyword(word) || is_cpp_paren_keyword(word) || OTHER_KEYWORDS.contains(&word)
}
