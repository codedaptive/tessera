use super::is_python_name_imported_from_outside;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

mod integration {
    use super::*;

    /// Fork name-matcher.ts:4911-4941: relative and project modules are not outside; a missing project module is.
    #[test]
    fn zit_python_outside_import_relative_project_and_external() {
        for (text, expected) in [
            ("from .remote import red\nred()", false),
            ("from pkg.local import red\nred()", false),
            ("from external.lib import red\nred()", true),
            ("red()", false),
        ] {
            let mut ctx = MemoryContext::default();
            ctx.add_file("a.py", text);
            ctx.add_file("pkg/local.py", "def red(): pass");
            let r = uref("f", "red", EdgeKind::Calls.into(), "a.py", Language::Python, 2);
            assert_eq!(is_python_name_imported_from_outside(&r, &ctx, &ExactNameMemo::default()), expected, "{text}");
        }
    }
}
