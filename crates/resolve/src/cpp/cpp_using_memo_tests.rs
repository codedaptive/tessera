//! `CppUsingMemo`: a resolver's memo starts with no file read.

use super::cpp_using_memo::CppUsingMemo;

#[test]
fn zut_using_memo_starts_empty() {
    assert!(CppUsingMemo::default().lines.borrow().is_empty());
}
