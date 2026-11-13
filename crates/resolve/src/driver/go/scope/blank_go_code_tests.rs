use super::blank_go_code;

#[test]
fn blanks_line_comments_without_removing_the_newline() {
    // Fork name-matcher.ts:3737-3741.
    assert_eq!(blank_go_code("x //abc\ny"), "x      \ny");
}

#[test]
fn blanks_multiline_block_comments_preserving_newlines() {
    // Fork name-matcher.ts:3742-3745.
    assert_eq!(blank_go_code("x/*a\nb*/y"), "x   \n   y");
}

#[test]
fn blanks_interpreted_string_contents_including_escapes() {
    // Fork name-matcher.ts:3752-3759.
    assert_eq!(blank_go_code(r#"x := "x\"y""#), "x := \"    \"");
}

#[test]
fn blanks_rune_contents() {
    // Fork name-matcher.ts:3752-3759.
    assert_eq!(blank_go_code("x := 'a'"), "x := ' '");
}

#[test]
fn blanks_raw_string_contents_across_lines() {
    // Fork name-matcher.ts:3748-3751.
    assert_eq!(blank_go_code("x := `ab\ncd`"), "x := `  \n  `");
}

#[test]
fn blanking_preserves_utf8_byte_offsets() {
    // Fork name-matcher.ts:3721-3732, with this port's byte-offset contract.
    assert_eq!(blank_go_code("\"é\" x"), "\"  \" x");
}
