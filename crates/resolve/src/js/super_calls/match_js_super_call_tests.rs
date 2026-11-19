use super::match_js_super_call::match_js_super_call;
use ::resolve_base::{context::MemoryContext, test_support::{node, uref}};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

const SHOP: &str = "class Base {\n  run() {}\n  static build() {}\n}\nclass Shop extends Base {\n  handler = () => super.run();\n  static make() { return super.run(); }\n  go() { this.run(); }\n}\nconst lit = { run() { return super.run(); } };\n";

/// `SHOP` indexed: the classes, their members, the object literal's method, and `Shop extends Base` recorded.
fn shop() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("s.ts", SHOP);
    let members: [(&str, NodeKind, u32, u32, Option<bool>); 9] = [
        ("Base", NodeKind::Class, 1, 4, None),
        ("Base::run", NodeKind::Method, 2, 2, None),
        ("Base::build", NodeKind::Method, 3, 3, Some(true)),
        ("Shop", NodeKind::Class, 5, 9, None),
        ("Shop::handler", NodeKind::Property, 6, 6, None),
        ("Shop::make", NodeKind::Method, 7, 7, Some(true)),
        ("Shop::go", NodeKind::Method, 8, 8, None),
        ("lit", NodeKind::Variable, 10, 10, None),
        ("lit::run", NodeKind::Function, 10, 10, None),
    ];
    for (qualified, kind, start, end, is_static) in members {
        let name = qualified.rsplit("::").next().unwrap_or(qualified);
        let mut n = node(qualified, kind, name, qualified, "s.ts", Language::Typescript, start);
        n.end_line = end;
        n.start_column = if qualified.contains("::") { 2 } else { 0 };
        n.is_static = is_static;
        ctx.add_node(n);
    }
    ctx.record_supertype("Shop", "Base");
    ctx
}

/// The answer for the call to `name` written at `written` on `line`, made in `caller`.
fn answer(caller: &str, line: u32, written: &str, name: &str) -> Option<Option<(String, f64, ResolvedBy)>> {
    let ctx = shop();
    let mut r = uref(caller, name, EdgeKind::Calls.into(), "s.ts", Language::Typescript, line);
    r.column = SHOP.lines().nth(line as usize - 1).and_then(|l| l.find(written)).unwrap_or(0) as u32;
    match_js_super_call(&r, &ctx).map(|found| found.map(|e| (e.target_node_id, e.confidence, e.resolved_by)))
}

// Fork js-super-calls.ts:57-59: a class field's arrow uses the field's class's `super`.
#[test]
fn zut_class_field_caller_links_parent_method() {
    assert_eq!(answer("Shop::handler", 6, "super.run", "run"), Some(Some(("Base::run".into(), 0.9, ResolvedBy::InstanceMethod))));
}

// A static member's `super` reaches only static methods: Base's `run` is an instance method.
#[test]
fn zut_static_caller_skips_instance_method() {
    assert_eq!(answer("Shop::make", 7, "super.run", "run"), Some(None));
}

#[test]
fn zut_not_written_on_super_is_left_alone() {
    assert_eq!(answer("Shop::go", 8, "this.run", "run"), None);
}

// Fork js-super-calls.ts:46-52: an object literal's method is placed in no class, so other strategies answer.
#[test]
fn zut_object_literal_method_is_left_alone() {
    assert_eq!(answer("lit::run", 10, "super.run", "run"), None);
}

#[test]
fn zut_unknown_caller_is_left_alone() {
    assert_eq!(answer("Nowhere::run", 6, "super.run", "run"), None);
}
