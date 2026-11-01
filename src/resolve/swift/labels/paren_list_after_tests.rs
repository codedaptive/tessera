use super::paren_list_after::paren_list_after;
use crate::resolve::context::MemoryContext;

fn ctx() -> MemoryContext {
    let mut c = MemoryContext::default();
    c.add_file(
        "A.swift",
        "let a = 1\nlet x = Kit.make(on: f(1),\n    limit: 2)\nfunc make<T>(on db: Int) {}\n",
    );
    c
}

#[test]
fn reads_a_balanced_list_across_lines() {
    let c = ctx();
    assert_eq!(
        paren_list_after("A.swift", 2, 0, "make", &c).as_deref(),
        Some("on: f(1),\n    limit: 2")
    );
}

#[test]
fn a_generic_list_may_sit_between_and_the_column_is_honoured() {
    let c = ctx();
    assert_eq!(
        paren_list_after("A.swift", 4, 0, "make", &c).as_deref(),
        Some("on db: Int")
    );
    assert_eq!(
        paren_list_after("A.swift", 2, 40, "make", &c).as_deref(),
        Some("on db: Int")
    );
}

#[test]
fn no_file_or_no_list_is_none() {
    let c = ctx();
    assert_eq!(paren_list_after("B.swift", 1, 0, "make", &c), None);
    assert_eq!(paren_list_after("A.swift", 1, 0, "nothing", &c), None);
}
