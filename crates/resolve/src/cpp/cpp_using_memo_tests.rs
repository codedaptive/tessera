//! `CppUsingMemo::using_lines`: a file's `using` lines, the same as the unmemoized read.

use super::cpp_using_memo::CppUsingMemo;
use super::using_lines::using_lines;
use ::resolve_base::context::MemoryContext;

fn file(text: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.hpp", text);
    ctx
}

#[test]
fn zut_memo_answers_as_the_unmemoized_read() {
    let ctx = file("using ns::T;\nstruct S;\nnamespace k = a;\n");
    let memo = CppUsingMemo::default();
    assert_eq!(&*memo.using_lines("a.hpp", &ctx), [1, 3]);
    assert_eq!(using_lines("a.hpp", &ctx), [1, 3]);
}
