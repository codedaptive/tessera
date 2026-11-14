use super::utf16_prefix;

#[test]
fn counts_utf16_units_not_bytes_or_chars() {
    assert_eq!(utf16_prefix("abcdef", 3), "abc");
    assert_eq!(utf16_prefix("ééx", 2), "éé");
    assert_eq!(utf16_prefix("ab", 100), "ab");
}

#[test]
fn a_cut_surrogate_pair_leaves_a_replacement_character() {
    assert_eq!(utf16_prefix("a\u{1F600}b", 2), "a\u{FFFD}");
}
