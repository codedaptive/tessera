use super::is_bare_python_call;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

mod integration {
    use super::*;

    /// Fork name-matcher.ts:4644-4652: only a Python calls ref whose column begins a bare name and parenthesis qualifies.
    #[test]
    fn zit_python_bare_shape_and_exclusions() {
        for (text, name, language, kind, column, expected) in [
            ("😀 red (1)", "red", Language::Python, EdgeKind::Calls, 3, true),
            ("obj.red()", "red", Language::Python, EdgeKind::Calls, 0, false),
            ("self.red()", "red", Language::Python, EdgeKind::Calls, 0, false),
            ("cls.red()", "red", Language::Python, EdgeKind::Calls, 0, false),
            ("red()", "red", Language::Python, EdgeKind::References, 0, false),
            ("red()", "red", Language::Ruby, EdgeKind::Calls, 0, false),
            ("redder()", "red", Language::Python, EdgeKind::Calls, 0, false),
            ("1red()", "1red", Language::Python, EdgeKind::Calls, 0, false),
        ] {
            let mut ctx = MemoryContext::default();
            ctx.add_file("a.py", text);
            let mut r = uref("f", name, kind.into(), "a.py", language, 1);
            r.column = column;
            assert_eq!(is_bare_python_call(&r, &ctx, &ExactNameMemo::default()), expected, "{text}");
        }
    }
}
