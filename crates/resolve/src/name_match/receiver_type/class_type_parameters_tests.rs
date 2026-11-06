//! The type parameters a class head declares.

use super::class_type_parameters::class_type_parameters;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn params(text: &str, name: &str) -> Vec<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a/A.x", text);
    let cls = node(
        "c",
        NodeKind::Class,
        name,
        name,
        "a/A.x",
        Language::Kotlin,
        1,
    );
    class_type_parameters(&cls, &ctx)
}

#[test]
fn names_with_variance_and_bounds_dropped() {
    assert_eq!(
        params(
            "abstract class IntegrationTest<TFixture> {",
            "IntegrationTest"
        ),
        ["TFixture"]
    );
    assert_eq!(
        params("class Box<out T : Bound, reified U> {", "Box"),
        ["T", "U"]
    );
    assert_eq!(params("class J<T extends Comparable<T>> {", "J"), ["T"]);
    assert_eq!(
        params("struct Pool<Element: Hashable> {", "Pool"),
        ["Element"]
    );
}

#[test]
fn no_list_after_the_name() {
    assert!(params("class Plain : Base<T> {", "Plain").is_empty());
}
