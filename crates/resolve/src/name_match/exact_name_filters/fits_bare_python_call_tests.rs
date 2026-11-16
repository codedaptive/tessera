use super::fits_bare_python_call;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

/// Fork name-matcher.ts:4663-4664: methods are rejected even in the caller's file.
#[test]
fn zut_python_fit_rejects_same_file_method() {
    let ctx = MemoryContext::default();
    let r = uref("f", "red", EdgeKind::Calls.into(), "a.py", Language::Python, 1);
    let n = node("red", NodeKind::Method, "red", "red", "a.py", Language::Python, 1);
    assert!(!fits_bare_python_call(&n, &r, &ctx, &ExactNameMemo::default()));
}

mod integration {
    use super::*;

    /// Fork name-matcher.ts:4663-4666: method rejection precedes same-file acceptance; outside imports reject other files.
    #[test]
    fn zit_python_fit_method_same_file_and_outside_import_order() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "from remote import red\nred()\n");
        let r = uref("f", "red", EdgeKind::Calls.into(), "a.py", Language::Python, 2);
        let memo = ExactNameMemo::default();
        let mut n = node("red", NodeKind::Method, "red", "red", "a.py", Language::Python, 1);
        assert!(!fits_bare_python_call(&n, &r, &ctx, &memo));
        n.kind = NodeKind::Function;
        assert!(fits_bare_python_call(&n, &r, &ctx, &memo));
        n.file_path = "b.py".into();
        assert!(!fits_bare_python_call(&n, &r, &ctx, &memo));
    }

    /// Fork name-matcher.ts:4669: an in-reach fixture survives a parameter binding, an ordinary function does not.
    #[test]
    fn zit_python_fit_fixture_survives_parameter() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("tests/test_a.py", "def test_red(red):\n    red()\n");
        let mut f = node("test", NodeKind::Function, "test_red", "test_red", "tests/test_a.py", Language::Python, 1);
        f.end_line = 2;
        ctx.add_node(f);
        let r = uref("test", "red", EdgeKind::Calls.into(), "tests/test_a.py", Language::Python, 2);
        let memo = ExactNameMemo::default();
        let mut n = node("red", NodeKind::Function, "red", "red", "tests/conftest.py", Language::Python, 1);
        assert!(fits_bare_python_call(&n, &r, &ctx, &memo));
        n.file_path = "other.py".into();
        assert!(!fits_bare_python_call(&n, &r, &ctx, &memo));
    }
}
