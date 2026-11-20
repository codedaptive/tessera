//! `has_prior_using`: a `using` declaration or directive or a namespace alias on an earlier line, outside comments.

use super::has_prior_using::has_prior_using;
use ::resolve_base::context::MemoryContext;

fn file(text: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.hpp", text);
    ctx
}

#[test]
fn zut_each_form_before_the_line_counts() {
    for text in ["using ns::T;\n", "using namespace ns;\n", "namespace k = ::a::b;\n"] {
        assert!(has_prior_using("a.hpp", 2, &file(text)), "{text}");
    }
}

#[test]
fn zut_same_or_later_line_does_not_count() {
    let ctx = file("struct S;\nusing ns::T;\n");
    assert!(!has_prior_using("a.hpp", 2, &ctx));
    assert!(has_prior_using("a.hpp", 3, &ctx));
}

#[test]
fn zut_commented_out_using_does_not_count() {
    assert!(!has_prior_using("a.hpp", 3, &file("// using ns::T;\n/* using namespace ns; */\n")));
}

#[test]
fn zut_unqualified_using_or_missing_file_does_not_count() {
    assert!(!has_prior_using("a.hpp", 3, &file("using T = int;\n")));
    assert!(!has_prior_using("missing.hpp", 3, &MemoryContext::default()));
}
