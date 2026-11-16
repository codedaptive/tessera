use super::is_python_locally_bound;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    /// Fork name-matcher.ts:4826-4834,4868-4872: the same assignment binds calls below it, not above it.
    #[test]
    fn zit_python_local_binding_above_and_below_call() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "def f():\n    red()\n    red = value\n    red()\n");
        let mut f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 1);
        f.end_line = 4;
        ctx.add_node(f);
        let memo = ExactNameMemo::default();
        let r = |line| uref("f", "red", EdgeKind::Calls.into(), "a.py", Language::Python, line);
        assert!(!is_python_locally_bound(&r(2), &ctx, &memo));
        assert!(is_python_locally_bound(&r(4), &ctx, &memo));
    }

    /// Fork name-matcher.ts:4844-4848: docstrings and comments cannot create bindings.
    #[test]
    fn zit_python_local_binding_ignores_docstring_and_comment() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "\"\"\"\nred = 1\n\"\"\"\n# red = 2\nred()\n");
        let r = uref("f", "red", EdgeKind::Calls.into(), "a.py", Language::Python, 5);
        assert!(!is_python_locally_bound(&r, &ctx, &ExactNameMemo::default()));
    }

    /// Fork name-matcher.ts:4826-4828: the smallest containing function supplies the parameter scope.
    #[test]
    fn zit_python_local_binding_uses_innermost_function() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "def outer(red):\n    def inner():\n        red()\n    red()\n");
        let mut outer = node("outer", NodeKind::Function, "outer", "outer", "a.py", Language::Python, 1);
        outer.end_line = 4;
        let mut inner = node("inner", NodeKind::Function, "inner", "inner", "a.py", Language::Python, 2);
        inner.end_line = 3;
        ctx.add_node(outer);
        ctx.add_node(inner);
        let memo = ExactNameMemo::default();
        let r = |line| uref("f", "red", EdgeKind::Calls.into(), "a.py", Language::Python, line);
        assert!(!is_python_locally_bound(&r(3), &ctx, &memo));
        assert!(is_python_locally_bound(&r(4), &ctx, &memo));
    }
}
