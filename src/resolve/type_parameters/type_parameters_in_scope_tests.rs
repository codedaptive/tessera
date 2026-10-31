//! The type parameters in scope at a declaration: its own and its enclosing declarations'.

use super::{type_parameters_in_scope, TypeParameterMemo};
use crate::resolve::context::MemoryContext;
use crate::resolve::test_support::node;
use crate::shared::{Language, NodeKind};

#[test]
fn a_method_has_its_own_and_its_classes_parameters() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "U.java",
        "class Repo<T> {\n  <U> U map(Class<U> c) { return null; }\n}\nclass Other<V> {}\n",
    );
    let mut class = node(
        "c",
        NodeKind::Class,
        "Repo",
        "Repo",
        "U.java",
        Language::Java,
        1,
    );
    class.end_line = 3;
    let mut method = node(
        "m",
        NodeKind::Method,
        "map",
        "Repo.map",
        "U.java",
        Language::Java,
        2,
    );
    method.end_line = 2;
    let mut other = node(
        "o",
        NodeKind::Class,
        "Other",
        "Other",
        "U.java",
        Language::Java,
        4,
    );
    other.end_line = 4;
    for n in [class, method.clone(), other] {
        ctx.add_node(n);
    }
    let names = type_parameters_in_scope(&method, &ctx, &TypeParameterMemo::default());
    assert_eq!(names.into_iter().collect::<Vec<_>>(), ["T", "U"]);
}
