//! `directive_lines`.

use super::directive_lines::directive_lines;

fn lines(source: &str, expected: &[&str]) {
    assert_eq!(directive_lines(source), expected);
}

macro_rules! cases {
    ($($name:ident: ($source:expr, $expected:expr)),* $(,)?) => {
        $(#[test] fn $name() { lines($source, $expected); })*
    };
}

cases! {
    u2_contract_block_comment: ("/*\n#define N 1\n*/", &["/*", "", "*/"]),
    u2_contract_trailing_line_comment: ("#define N x // c", &["#define N x "]),
    u2_contract_inline_block_comment: ("#define N /* c */ x", &["#define N   x"]),
    u2_contract_non_directive_verbatim: ("int n; /* c */ // d", &["int n; /* c */ // d"]),
    u2_contract_quoted_line_comment: ("#define URL \"https://example.test/a\"", &["#define URL \"https://example.test/a\""]),
    u2_contract_crlf: ("#define N 1\r\nint n;\r\n", &["#define N 1", "int n;", ""]),
    u2_contract_lf: ("#define N 1\nint n;\n", &["#define N 1", "int n;", ""]),
}
