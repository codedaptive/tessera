//! Kernel-oracle drift tests for Rust call names and positions.

mod integration {
    use super::super::read_rust_macro_calls;
    use ::shared::{EdgeKind, Language, ReferenceKind};

    #[test]
    fn macro_calls_match_kernel_names_and_positions_for_clean_expressions() {
        for expression in [
            "f()",
            "::f()",
            "::std::f()",
            "x.0.1.m()",
            "f::<{ g() }>()",
            "custom::Fn()",
            "Self::V(x) == y",
            "Some(x) | y",
            "a::b::f()",
            "Vec::<u8>::with_capacity(1)",
            "a::<u8>::b::<u16>()",
            "Self::f()",
            "super::f()",
            "crate::f()",
            "x.m()",
            "x.m::<u8>()",
            "self.m()",
            "self.f.m()",
            "x.a.b.m()",
            "x.0.m()",
            "x.a.b().m()",
            "self.store().put().get()",
            "Foo::new().add(p).build().unwrap()",
            "f().m()",
            "x[0].m()",
            "(a).m()",
            "x?.m()",
            "x.await.m()",
            "A::B.m()",
            "f(g(h()))",
            "Some(1)",
            "\"literal\".len()",
            "r#\"literal\"#.len()",
            "b\"literal\".len()",
            "'x'.is_ascii()",
            "42.to_string()",
            "true.then()",
            "false.then()",
            "x.a.b.c.d.e.f.g.h.i.j.k.l.m.n.o.p.last()",
            "x.a.b.c.d.e.f.g.h.i.j.k.l.m.n.o.p.q.last()",
        ] {
            let macro_source = format!("fn f() {{ m!({expression}); }}");
            let kernel_source = format!("fn f() {{    {expression}; }}");
            let mut actual: Vec<_> = read_rust_macro_calls(&macro_source)
                .into_iter()
                .map(|call| (call.name, call.line, call.column))
                .collect();
            let mut expected: Vec<_> = crate::extract_file("t.rs", &kernel_source, Language::Rust)
                .unwrap_or_else(|error| panic!("kernel could not parse {expression}: {error}"))
                .unresolved_references
                .into_iter()
                .filter(|reference| {
                    reference.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
                })
                .map(|reference| (reference.reference_name, reference.line, reference.column))
                .collect();
            actual.sort();
            expected.sort();
            assert_eq!(actual, expected, "expression: {expression}");
        }
    }
}
