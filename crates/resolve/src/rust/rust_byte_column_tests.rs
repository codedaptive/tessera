use super::rust_byte_column::rust_byte_column;

#[test]
fn ascii_cyrillic_and_surrogate_pairs_map_to_utf8_boundaries() {
    for (text, column, byte) in [("abc", 2, 2), ("Яx", 1, 2), ("🦀x", 2, 4), ("🦀Яx", 3, 6)] {
        assert_eq!(rust_byte_column(text, column), byte);
    }
}

#[test]
fn invalid_columns_do_not_split_a_scalar_or_run_past_the_line() {
    assert_eq!(rust_byte_column("🦀Я", 1), 0);
    assert_eq!(rust_byte_column("🦀Я", 99), 6);
    assert_eq!(rust_byte_column("", 0), 0);
}
