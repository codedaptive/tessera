//! `is_cpp_type_keyword`: the fork's `CPP_TYPE_KEYWORDS`.

/// Type keywords that may stand right before a declared name (`int count_ …`).
const TYPE_KEYWORDS: &[&[u8]] = &[
    b"void", b"bool", b"char", b"char8_t", b"char16_t", b"char32_t", b"wchar_t", b"short", b"int", b"long", b"float",
    b"double", b"signed", b"unsigned", b"auto",
];

/// Whether `word` is a C++ type keyword.
pub(crate) fn is_cpp_type_keyword(word: &[u8]) -> bool {
    TYPE_KEYWORDS.contains(&word)
}
