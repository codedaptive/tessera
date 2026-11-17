use super::python_class_base_names;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

mod integration {
    use super::*;
    // Fork name-matcher.ts:28446-28455.
    #[test]
    fn zit_base_names_drop_generics_metaclass_and_object() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "class C(\n  Base, pkg.Other, Generic[T], object, metaclass=Meta\n):\n    pass\n");
        let cls = node("c", NodeKind::Class, "C", "C", "a.py", Language::Python, 1);
        assert_eq!(python_class_base_names(&cls, &ctx), vec!["Base", "pkg.Other"]);
    }
}
