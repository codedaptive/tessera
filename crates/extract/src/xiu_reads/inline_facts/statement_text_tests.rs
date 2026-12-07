//! Tests for `statement_text`: the one statement as written, without `return` or a trailing `;`.

use super::body_statements::body_statements;
use super::statement_text::statement_text;
use super::with_function::with_function;
use ::shared::Language::{self, Python, Rust};

#[test]
fn statement_text_strips_return_and_semicolon() {
    let rows: [(&str, Language, &str, &str); 4] = [
        ("rust bare return", Rust, "fn f() { return; }", ""),
        ("rust let", Rust, "fn f() { let x = 1 ; }", "let x = 1"),
        ("python bare return", Python, "def f():\n    return\n", ""),
        ("python tuple statement", Python, "def f():\n    a, b\n", "a, b"),
    ];
    for (name, language, content, expected) in rows {
        let actual = with_function(content, language, (1, 0), |_, body| {
            statement_text(body_statements(body)[0], content)
        });
        assert_eq!(actual, expected, "{name}");
    }
}
