use super::dart_constant_type;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    // Fork name-matcher.ts:6119: a static constant's declared type is its held type.
    #[test]
    fn zit_constant_declared_held_type() {
        let constant = node("posix", NodeKind::Constant, "posix", "Style::posix", "a.dart", Language::Dart, 2);
        let mut ctx = context_of(vec![constant.clone()]);
        ctx.add_file("a.dart", "class Style {\n static final Style posix = PosixStyle();\n}\n");
        let r = uref("caller", "run", EdgeKind::Calls.into(), "a.dart", Language::Dart, 1);
        assert_eq!(super::dart_constant_type(&constant, &r, &ctx, &ExactNameMemo::default(), 0).as_deref(), Some("Style"));
    }
}
