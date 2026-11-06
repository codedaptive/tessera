//! `is_cpp_paren_keyword`: the fork's `CPP_PAREN_KEYWORDS`.

/// Keywords that take a parenthesized operand: a `)` closing one of these closes no parameter list, so a token
/// after it is no trailing attribute. `constexpr` and `consteval` stand before the condition of `if constexpr (…)`.
const PAREN_KEYWORDS: &[&[u8]] = &[
    b"if", b"while", b"for", b"switch", b"catch", b"return", b"sizeof", b"alignof", b"alignas", b"decltype",
    b"typeid", b"noexcept", b"throw", b"static_assert", b"new", b"delete", b"case", b"requires", b"co_await",
    b"co_yield", b"co_return", b"asm", b"__asm__", b"__attribute__", b"__attribute", b"__declspec", b"_Pragma",
    b"else", b"do", b"constexpr", b"consteval", b"explicit", b"typeof", b"__typeof__", b"__typeof", b"_Alignof",
    b"__alignof__", b"volatile", b"__volatile__",
];

/// Whether `word` is one of the C++ keywords that take a parenthesized operand.
pub(crate) fn is_cpp_paren_keyword(word: &[u8]) -> bool {
    PAREN_KEYWORDS.contains(&word)
}
