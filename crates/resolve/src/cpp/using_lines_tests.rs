//! `using_lines`: the line each `using` or namespace alias of a file starts on, outside comments.

use super::using_lines::using_lines;
use ::resolve_base::context::MemoryContext;

#[test]
fn zut_js_whitespace() {
    let cases: &[(&str, &str, &[usize])] = &[
        ("feff after using", "\nusing\u{FEFF}namespace ns;\n", &[2]),
        ("0085 after using", "\nusing\u{85}namespace ns;\n", &[]),
        ("feff in path", "\nusing a\u{FEFF}::B;\n", &[2]),
    ];
    let mut failed = 0;
    for &(label, text, expected) in cases {
        let result = std::panic::catch_unwind(|| {
            let mut ctx = MemoryContext::default();
            ctx.add_file("a.hpp", text);
            assert_eq!(using_lines("a.hpp", &ctx), expected, "{label}");
        });
        eprintln!("{label}: {}", if result.is_ok() { "ok" } else { "FAILED" });
        failed += usize::from(result.is_err());
    }
    assert_eq!(failed, 0, "table rows failed");
}

#[test]
fn zut_each_form_on_its_own_line_in_order() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "a.hpp",
        "struct S;\nusing ns::T;\n// using a::b;\n\nnamespace k = ::a::b;\nusing namespace\n  std;\nusing U = int;\n",
    );
    assert_eq!(using_lines("a.hpp", &ctx), [2, 5, 6]);
}

#[test]
fn zut_two_on_one_line_count_that_line_twice() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.hpp", "\nusing a::B; using namespace c;\n");
    assert_eq!(using_lines("a.hpp", &ctx), [2, 2]);
}

#[test]
fn zut_unreadable_file_has_none() {
    assert!(using_lines("missing.hpp", &MemoryContext::default()).is_empty());
}
