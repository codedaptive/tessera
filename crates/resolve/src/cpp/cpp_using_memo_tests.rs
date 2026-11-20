//! `CppUsingMemo`: a file's `using` lines read once, the same as the unmemoized read, and forgotten on `clear`.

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

#[test]
fn zut_memo_keeps_the_first_read_until_cleared() {
    let mut memo = CppUsingMemo::default();
    assert_eq!(&*memo.using_lines("a.hpp", &file("using ns::T;\n")), [1]);
    // A context whose file changed: the memo still answers from its first read.
    let changed = file("struct S;\n\nusing ns::T;\n");
    assert_eq!(&*memo.using_lines("a.hpp", &changed), [1]);
    memo.clear();
    assert!(memo.lines.borrow().is_empty());
    assert_eq!(&*memo.using_lines("a.hpp", &changed), [3]);
}
