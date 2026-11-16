//! Shared inference keeps both type and declaration-line evidence within the function's scan window.

use super::infer_local_receiver_evidence::infer_local_receiver_evidence;
use crate::test_support::rust_project;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;

#[test]
fn u3_evidence_keeps_the_nearest_matching_line_and_its_first_pattern() {
    let source =
        "fn caller(pool: &Old) {\n    let pool: Other = Pool::new();\n    pool.len();\n}\n";
    let ctx = rust_project(&[("src/lib.rs", source)]);
    let r = uref(
        "caller",
        "pool.len",
        EdgeKind::Calls.into(),
        "src/lib.rs",
        Language::Rust,
        3,
    );
    assert_eq!(
        infer_local_receiver_evidence("pool", &r, &ctx),
        Some(("Pool".into(), 2))
    );
}

#[test]
fn u3_evidence_does_not_cross_the_enclosing_function() {
    let source = "fn first() { let pool= Pool::new(); }\nfn caller() {\n    pool.len();\n}\n";
    let ctx = rust_project(&[("src/lib.rs", source)]);
    let r = uref(
        "caller",
        "pool.len",
        EdgeKind::Calls.into(),
        "src/lib.rs",
        Language::Rust,
        3,
    );
    assert_eq!(infer_local_receiver_evidence("pool", &r, &ctx), None);
}

#[test]
fn u3_evidence_skips_generated_lines_above_the_shared_bound() {
    let source = format!(
        "fn caller(pool: &Old) {{\n    let pool= Pool::new();{}\n    pool.len();\n}}\n",
        " ".repeat(10_000)
    );
    let ctx = rust_project(&[("src/lib.rs", &source)]);
    let r = uref(
        "caller",
        "pool.len",
        EdgeKind::Calls.into(),
        "src/lib.rs",
        Language::Rust,
        3,
    );
    assert_eq!(
        infer_local_receiver_evidence("pool", &r, &ctx),
        Some(("Old".into(), 1))
    );
}

#[test]
fn u3_rust_shared_line_bound_counts_original_utf16_units_not_utf8_bytes() {
    // Fork name-matcher.ts:20901 bounds the original JavaScript string's length, in UTF-16 units.
    for (padding, expected) in [
        ("\u{042f}".repeat(6_000), ("Pool", 2)),
        ("\u{1f980}".repeat(6_000), ("Old", 1)),
    ] {
        let source = format!("fn caller(pool: &Old) {{\n    let pool= Pool::new(); // {padding}\n    pool.len();\n}}\n");
        let ctx = rust_project(&[("src/lib.rs", &source)]);
        let r = uref(
            "caller",
            "pool.len",
            EdgeKind::Calls.into(),
            "src/lib.rs",
            Language::Rust,
            3,
        );
        assert_eq!(
            infer_local_receiver_evidence("pool", &r, &ctx),
            Some((expected.0.into(), expected.1))
        );
    }
}

// Fork name-matcher.ts:23453,23592: nearest declaration within the enclosing function.
#[test]
fn zut_js_evidence_scans_each_js_language_from_the_nearest_line() {
    for language in [Language::Typescript, Language::Javascript, Language::Tsx, Language::Jsx] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("use.ts", "function run() {\nlet x: Old;\nconst x = new foo.Bar();\nx.go();\n}");
        let mut function = node("f", NodeKind::Function, "run", "run", "use.ts", language, 1);
        function.end_line = 5;
        ctx.add_node(function);
        let r = uref("f", "x.go", EdgeKind::Calls.into(), "use.ts", language, 4);
        assert_eq!(infer_local_receiver_evidence("x", &r, &ctx), Some(("Bar".into(), 3)), "{language:?}");
    }
}

// Fork name-matcher.ts:23453,23592: absent a function, scan back to line one.
#[test]
fn zut_js_evidence_finds_a_distant_top_level_declaration() {
    let mut ctx = MemoryContext::default();
    let source = format!("let cache = new BoundedTTLCache();\n{}cache.clear();", "\n".repeat(2000));
    ctx.add_file("use.js", &source);
    let r = uref("f", "cache.clear", EdgeKind::Calls.into(), "use.js", Language::Javascript, 2002);
    assert_eq!(infer_local_receiver_evidence("cache", &r, &ctx), Some(("BoundedTTLCache".into(), 1)));
}

// Fork name-matcher.ts:23453,23592: do not scan another function's local declaration.
#[test]
fn zut_js_evidence_stops_at_the_enclosing_function() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("use.js", "function old() { const x = new Old(); }\nfunction run() {\nconst y = new New();\nx.go(); y.go();\n}");
    let mut function = node("f", NodeKind::Function, "run", "run", "use.js", Language::Javascript, 2);
    function.end_line = 5;
    ctx.add_node(function);
    let r = uref("f", "x.go", EdgeKind::Calls.into(), "use.js", Language::Javascript, 4);
    assert_eq!(infer_local_receiver_evidence("y", &r, &ctx), Some(("New".into(), 3)));
    assert_eq!(infer_local_receiver_evidence("x", &r, &ctx), None);
}

// Fork name-matcher.ts:23621: JavaScript line.length counts UTF-16 units, not UTF-8 bytes.
#[test]
fn zut_js_evidence_reads_long_utf8_lines_under_the_utf16_limit() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("use.ts", &format!("const x = new Pool(); // {}\nx.go();", "Я".repeat(6000)));
    let r = uref("f", "x.go", EdgeKind::Calls.into(), "use.ts", Language::Typescript, 2);
    assert_eq!(infer_local_receiver_evidence("x", &r, &ctx), Some(("Pool".into(), 1)));
}

// Fork name-matcher.ts:23621: a line over 10,000 UTF-16 units is skipped.
#[test]
fn zut_js_evidence_skips_long_utf16_lines() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("use.ts", &format!("let x: Old;\nx = new Pool(); // {}\nx.go();", "😀".repeat(6000)));
    let r = uref("f", "x.go", EdgeKind::Calls.into(), "use.ts", Language::Typescript, 3);
    assert_eq!(infer_local_receiver_evidence("x", &r, &ctx), Some(("Old".into(), 1)));
}
