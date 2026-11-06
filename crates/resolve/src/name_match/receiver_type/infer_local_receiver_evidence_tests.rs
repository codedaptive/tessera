//! Shared inference keeps both type and declaration-line evidence within the function's scan window.

use super::infer_local_receiver_evidence::infer_local_receiver_evidence;
use crate::test_support::rust_project;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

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
