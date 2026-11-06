//! The type a class declares a member with.

use super::class_member_type::class_member_type;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use crate::test_support::node_at;
use crate::test_support::swift_project;
use ::shared::Language;
use ::shared::NodeKind;

const SWIFT: &str = "class Tests {
    var cache: ImageCache!
    let store = Store()
    func run(loader: Loader) {
        let local: Local = Local()
    }
}
";

#[test]
fn a_swift_property_annotated_with_its_type() {
    let ctx = swift_project(&[("Sources/A/T.swift", SWIFT)]);
    let cls = node_at(&ctx, "Sources/A/T.swift", 1);
    assert_eq!(
        class_member_type(&cls, "cache", &ctx).as_deref(),
        Some("ImageCache")
    );
    assert_eq!(class_member_type(&cls, "store", &ctx), None);
    assert_eq!(class_member_type(&cls, "local", &ctx), None);
}

#[test]
fn a_methods_parameter_is_no_member_but_a_headers_is() {
    let ctx = swift_project(&[("Sources/A/T.swift", SWIFT)]);
    let cls = node_at(&ctx, "Sources/A/T.swift", 1);
    assert_eq!(class_member_type(&cls, "loader", &ctx), None);
    let mut kt = MemoryContext::default();
    kt.add_file(
        "a/K.kt",
        "class Svc(private val sink: BufferedSink) {\n    fun f(other: Other) {}\n}\n",
    );
    let mut k = node(
        "k",
        NodeKind::Class,
        "Svc",
        "Svc",
        "a/K.kt",
        Language::Kotlin,
        1,
    );
    k.end_line = 3;
    assert_eq!(
        class_member_type(&k, "sink", &kt).as_deref(),
        Some("BufferedSink")
    );
}

#[test]
fn a_java_field_and_a_word_that_is_no_type() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "a/W.java",
        "class W {\n    private final JsonWriter<String> inner;\n    return value;\n    int count = 0;\n}\n",
    );
    let mut w = node(
        "w",
        NodeKind::Class,
        "W",
        "W",
        "a/W.java",
        Language::Java,
        1,
    );
    w.end_line = 5;
    assert_eq!(
        class_member_type(&w, "inner", &ctx).as_deref(),
        Some("JsonWriter")
    );
    assert_eq!(class_member_type(&w, "value", &ctx), None);
    assert_eq!(class_member_type(&w, "count", &ctx).as_deref(), Some("int"));
}
