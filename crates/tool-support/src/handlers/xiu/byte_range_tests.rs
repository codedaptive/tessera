use super::byte_range::byte_range;

#[test]
fn zut_byte_range() {
    // name, text, start line, start column, end line, end column, expected (start byte, end byte)
    let cases: &[(&str, &str, u32, u32, u32, u32, (usize, usize))] = &[
        (
            "second line",
            "fn a() {}\nfn b() {}\n",
            2,
            0,
            2,
            9,
            (10, 19),
        ),
        ("first line", "fn a() {}\nfn b() {}\n", 1, 0, 1, 9, (0, 9)),
        (
            "after a 2-byte and a 4-byte char",
            "x\né😀fn c\n",
            2,
            3,
            2,
            7,
            (8, 12),
        ),
        (
            "column inside a surrogate pair rounds down",
            "x\né😀fn c\n",
            2,
            1,
            2,
            2,
            (4, 4),
        ),
        (
            "column past the line's end",
            "ab\ncd\n",
            1,
            0,
            1,
            99,
            (0, 2),
        ),
        (
            "column past the last line's end, no final newline",
            "ab\ncd",
            2,
            0,
            2,
            99,
            (3, 5),
        ),
        ("line past the last", "ab\ncd\n", 2, 0, 9, 0, (3, 6)),
        ("line 0 reads as line 1", "ab\ncd\n", 0, 1, 1, 2, (1, 2)),
    ];
    for &(name, text, start_line, start_col, end_line, end_col, expected) in cases {
        assert_eq!(
            byte_range(text, start_line, start_col, end_line, end_col),
            expected,
            "{name}"
        );
    }
}
