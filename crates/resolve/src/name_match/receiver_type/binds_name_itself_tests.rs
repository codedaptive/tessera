//! A function body's own bindings of a name.

use super::binds_name_itself::binds_name_itself;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn binds(body: &str, name: &str) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a/F.x", body);
    let mut f = node(
        "f",
        NodeKind::Method,
        "f",
        "C::f",
        "a/F.x",
        Language::Swift,
        1,
    );
    f.end_line = body.lines().count() as u32;
    binds_name_itself(&f, name, &ctx)
}

#[test]
fn a_local_a_loop_variable_or_a_lambda_parameter() {
    assert!(binds("func f() {\n    let cache = Other()\n}", "cache"));
    assert!(binds(
        "void f() {\n    foreach (var item in items) {}\n}",
        "item"
    ));
    assert!(binds(
        "void f() {\n    for (Foo item : items) {}\n}",
        "item"
    ));
    assert!(binds("void f() {\n    run(x => x.go());\n}", "x"));
    assert!(binds("void f() {\n    run((a, x) => x.go());\n}", "x"));
    assert!(binds("fun f() {\n    run { x -> x.go() }\n}", "x"));
    assert!(binds("void f() {\n    Try(out Parsed value);\n}", "value"));
}

#[test]
fn a_use_of_the_name_binds_nothing() {
    assert!(!binds("func f() {\n    _ = cache.get(\"a\")\n}", "cache"));
    assert!(!binds("func f() {\n    let caches = 1\n}", "cache"));
}
