//! `CppUsingMemo::clear`: a file's `using` lines are kept from the first read until `clear`.

use super::cpp_using_memo::CppUsingMemo;
use ::resolve_base::context::MemoryContext;

fn file(text: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.hpp", text);
    ctx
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
