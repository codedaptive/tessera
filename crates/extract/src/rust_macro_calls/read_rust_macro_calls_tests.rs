//! Contract tests for calls read from Rust macro bodies.

use super::read_rust_macro_calls;

fn assert_names(source: &str, expected: &[&str]) {
    let mut actual: Vec<_> = read_rust_macro_calls(source)
        .into_iter()
        .map(|call| call.name)
        .collect();
    let mut expected = expected.to_vec();
    actual.sort();
    expected.sort();
    assert_eq!(actual, expected, "source: {source}");
}

#[test]
fn reads_function_paths_and_turbofish() {
    for (source, expected) in [
        ("m!(f())", "f"),
        ("m!(a::b::f())", "a::b::f"),
        ("m!(Vec::<u8>::with_capacity(1))", "Vec::with_capacity"),
        ("m!(a::<u8>::b::<u16>())", "a::b"),
        ("m!($crate::x::f())", "crate::x::f"),
        ("m!(Self::f())", "Self::f"),
        ("m!(super::f())", "super::f"),
        ("m!(crate::f())", "crate::f"),
    ] {
        assert_names(source, &[expected]);
    }
}

#[test]
fn reads_method_receivers_and_chain_names() {
    for (source, expected) in [
        ("m!(x.m())", "x.m"),
        ("m!(x.m::<u8>())", "x.m"),
        ("m!(self.m())", "self.m"),
        ("m!(self.f.m())", "self.f.m"),
        ("m!(x.a.b.m())", "x.a.b.m"),
        ("m!(x.0.m())", "x.0.m"),
        (
            "m!(x.a.b.c.d.e.f.g.h.i.j.k.l.m.n.o.p.last())",
            "x.a.b.c.d.e.f.g.h.i.j.k.l.m.n.o.p.last",
        ),
        ("m!(x.a.b.c.d.e.f.g.h.i.j.k.l.m.n.o.p.q.last())", "last"),
    ] {
        assert_names(source, &[expected]);
    }
    assert_names("m!(x.a.b().m())", &["x.a.b", "x.a.b().m"]);
    assert_names(
        "m!(self.store().put().get())",
        &["self.store", "self.store().put", "self.store().put().get"],
    );
    assert_names(
        "m!(Foo::new().add(p).build().unwrap())",
        &["Foo::new", "Foo::new().add", "build", "unwrap"],
    );
}

#[test]
fn reads_fallback_receiver_names_and_inner_calls() {
    for (source, expected) in [
        ("m!(f().m())", &["f", "m"][..]),
        ("m!(x[0].m())", &["m"]),
        ("m!((a).m())", &["m"]),
        ("m!(x?.m())", &["m"]),
        ("m!(x.await.m())", &["m"]),
        ("m!(A::B.m())", &["m"]),
        ("m!(f(g(h())))", &["f", "g", "h"]),
    ] {
        assert_names(source, expected);
    }
}

#[test]
fn ignores_literal_receivers() {
    for source in [
        "m!(\"hi\".len())",
        "m!(r#\"hi\"#.len())",
        "m!(b\"hi\".len())",
        "m!('x'.is_ascii())",
        "m!(42.to_string())",
        "m!(true.then())",
        "m!(false.then())",
    ] {
        assert_names(source, &[]);
    }
}

#[test]
fn reads_nested_macros_at_all_depths_and_all_delimiters() {
    for source in [
        "m!(f())",
        "m![f()]",
        "m!{f()}",
        "a::m!(f())",
        "fn f() { m!(f()); }",
        "static X: () = m!(f());",
    ] {
        assert_names(source, &["f"]);
    }
    assert_names(
        "m!(assert!(matches!(v.kind(), Kind::A(x) if x.ok())));",
        &["v.kind", "x.ok"],
    );
    assert_names("m!(format!(\"{}\", vec![f(x)]));", &["f"]);
    assert_names("f(); fn g() { outside(); }", &[]);
}

#[test]
fn reads_call_at_256_bracket_levels() {
    let source = format!(
        "fn f() {{ m!({}g(){}); }}",
        "(".repeat(253),
        ")".repeat(253)
    );
    assert_names(&source, &["g"]);
}

#[test]
fn skips_calls_at_257_bracket_levels() {
    let source = format!(
        "fn f() {{ m!({}g(){}); }}",
        "(".repeat(254),
        ")".repeat(254)
    );
    assert_names(&source, &[]);
}

#[test]
fn reads_ripgrep_invocations_and_transcribers() {
    assert_names("assert!(!set.is_match(\"foo.rs\"));", &["set.is_match"]);
    assert_names(
        "assert!(!set.matches_all_candidate(&crate::Candidate::new(path)));",
        &["set.matches_all_candidate", "crate::Candidate::new"],
    );
    assert_names(
        "macro_rules! test { ($path:expr, $options:expr) => { let set = GlobSetBuilder::new().add(pat).build().unwrap(); assert!(set.is_match($path)); if let Some(casei) = $options.casei { builder.case_insensitive(casei); } }; }",
        &["GlobSetBuilder::new", "GlobSetBuilder::new().add", "build", "unwrap", "set.is_match", "builder.case_insensitive"],
    );
}

#[test]
fn reads_each_macro_rule_transcriber_and_repetition_not_patterns() {
    assert_names(
        "macro_rules! m { (fake(x)) => { first() }; (other(y)) => { $( second($y); )* }; }",
        &["first", "second"],
    );
}

#[test]
fn ignores_metavariable_receiver_and_callee_but_reads_arguments() {
    assert_names(
        "m!($o.m(inner()); $f(other()); $crate::f())",
        &["inner", "other", "crate::f"],
    );
}

#[test]
fn ignores_attributes_and_reads_other_calls() {
    assert_names(
        "m!(#[cfg(test)] fn f() { real(); } #![allow(dead_code)] real2());",
        &["real", "real2"],
    );
    assert_names("#[cfg(test)] #![allow(dead_code)]", &[]);
}

#[test]
fn ignores_definition_names_but_reads_bodies() {
    for source in [
        "m!(fn helper(x: u8) { real(); })",
        "m!(struct Helper(u8); real();)",
        "m!(enum Helper { A } real();)",
        "m!(union Helper { a: u8 } real();)",
        "m!(trait Helper { fn member(); } real();)",
        "m!(mod Helper { real(); })",
        "m!(type Helper = u8; real();)",
        "m!(impl Helper { fn member() { real(); } })",
    ] {
        assert_names(source, &["real"]);
    }
}

#[test]
fn ignores_patterns_but_reads_expression_constructors_and_inner_groups() {
    for source in [
        "m!(if let Some(c) = o {})",
        "m!(let Foo(a) = b;)",
        "m!(match v { Ok(v) => 1 })",
        "m!(match v { Ok(v) | Err(v) => 1 })",
    ] {
        assert_names(source, &[]);
    }
    assert_names("m!(Some(1) == other())", &["Some", "other"]);
    assert_names("m!(Some(1) || other())", &["Some", "other"]);
    assert_names("m!(let Foo(inner()) = value;)", &["inner"]);
}

#[test]
fn ignores_matches_patterns_but_reads_scrutinee_and_guard() {
    assert_names(
        "m!(matches!(v.kind(), Kind::A(x) | Kind::B(_) if x.ok()))",
        &["v.kind", "x.ok"],
    );
    assert_names("matches!(v, Kind::A(x) | Kind::B(_))", &[]);
}

#[test]
fn ignores_fn_trait_sugar() {
    assert_names("m!(Fn(u8); FnMut(u8); FnOnce(u8));", &[]);
}

#[test]
fn ignores_routes_and_catchers_with_or_without_path_prefix() {
    for source in [
        "routes![handler()]",
        "catchers![handler()]",
        "rocket::routes![handler()]",
        "rocket::catchers![handler()]",
        "m!(routes![handler()])",
    ] {
        assert_names(source, &[]);
    }
}

#[test]
fn ignores_qualified_path_calls() {
    assert_names("m!(<T as Tr>::f())", &[]);
}
