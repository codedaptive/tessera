//! Sibling unit tests of `rust_value_type`: only written evidence types a value: a literal macro, a struct literal, a
//! constructor call, a binding in scope, a reference, a `Box::new` (which records its wrapper), and an unwrap of a
//! `Result` or `Option` value. A path value is a binding (one segment), `None`, a unit variant's enum or the path itself; a
//! lowercase last segment or a SCREAMING_CASE constant has no type. A name nothing declares, and a value past the depth
//! bound, have no type.

use super::rust_value_type::rust_value_type;
use crate::rust::scope::rust_scopes_of;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SRC: &str = "pub struct Inner;\npub struct Thing { pub x: u8 }\nimpl Thing {\n    pub fn new() -> Thing {\n        Thing { x: 0 }\n    }\n}\npub fn lone() -> Option<Inner> {\n    None\n}\nfn f(x: Inner, _x: Thing, r: Result<Inner, Error>) {\n    let _last = 0;\n}\n";

/// The written type of `value` at the body's `let _last`, or `None`.
fn type_of(value: &str, depth: usize) -> Option<String> {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let scopes = rust_scopes_of("src/lib.rs", cx).expect("the file is read");
    let at = SRC.find("let _last").expect("the body is written");
    let r: UnresolvedRef = source_ref(
        SRC,
        "let _last",
        "x",
        "from",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::References),
    );
    rust_value_type(value, at, &scopes, &r, cx, depth).map(|w| w.text)
}

#[test]
fn a_vec_macro_is_a_vec_of_unknown_items() {
    assert_eq!(type_of("vec![1, 2]", 0).as_deref(), Some("Vec<_>"));
}

#[test]
fn a_format_macro_is_a_string() {
    assert_eq!(type_of("format!(\"a\")", 0).as_deref(), Some("String"));
}

#[test]
fn a_struct_literal_is_its_own_type() {
    assert_eq!(type_of("Thing { x: 0 }", 0).as_deref(), Some("Thing"));
}

#[test]
fn an_associated_constructor_returns_the_type_its_signature_writes() {
    assert_eq!(type_of("Thing::new()", 0).as_deref(), Some("Thing"));
}

#[test]
fn a_parameter_in_scope_is_its_declared_type() {
    assert_eq!(type_of("x", 0).as_deref(), Some("Inner"));
}

#[test]
fn a_reference_to_a_parameter_is_that_parameters_type() {
    assert_eq!(type_of("&x", 0).as_deref(), Some("Inner"));
}

#[test]
fn a_try_on_a_result_parameter_is_its_success_type() {
    assert_eq!(type_of("r?", 0).as_deref(), Some("Inner"));
}

#[test]
fn a_try_on_a_function_returning_an_option_is_its_payload() {
    assert_eq!(type_of("lone()?", 0).as_deref(), Some("Inner"));
}

/// Enhanced control (wrapper recorded): `Box::new(x)` is `x`'s type, held in a `Box` the lookup can see through.
#[test]
fn a_box_new_is_its_argument_type_held_in_a_box() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let scopes = rust_scopes_of("src/lib.rs", cx).expect("the file is read");
    let at = SRC.find("let _last").expect("the body is written");
    let r = source_ref(
        SRC,
        "let _last",
        "x",
        "from",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::References),
    );
    let boxed = rust_value_type("Box::new(x)", at, &scopes, &r, cx, 0).expect("the boxed type");
    assert_eq!(boxed.text, "Inner");
    assert_eq!(boxed.wrappers, vec!["Box".to_string()]);
}

#[test]
fn a_name_nothing_declares_has_no_type() {
    assert_eq!(type_of("nothing", 0), None);
}

#[test]
fn a_value_past_the_depth_bound_has_no_type() {
    assert_eq!(type_of("x", 4), None);
}

fn unit_path_value(value: &str) -> Option<String> {
    let ctx = ::resolve_base::context::MemoryContext::default();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let scopes = crate::rust::scopes::read_rust_scopes("here");
    let r = source_ref("here", "here", "here", "f", "src/lib.rs", ReferenceKind::Edge(EdgeKind::References));
    rust_value_type(value, 0, &scopes, &r, cx, 0).map(|w| w.text)
}

#[test]
fn zut_path_lowercase_last_segment_has_no_type() {
    assert_eq!(unit_path_value("foo::bar"), None);
}

#[test]
fn zut_path_screaming_last_segment_has_no_type() {
    assert_eq!(unit_path_value("Foo::ONE"), None);
}

#[test]
fn zut_path_bare_none_is_option() {
    assert_eq!(unit_path_value("None").as_deref(), Some("Option<_>"));
}

mod integration {
    use super::*;

    // Fork 4fdda779 name-matcher.ts:12533-12542: path values distinguish bindings, constants, None and variants.
    #[test]
    fn zit_path_local_binding_including_underscore_uses_declared_type() {
        assert_eq!(type_of("x", 0).as_deref(), Some("Inner"));
        assert_eq!(type_of("_x", 0).as_deref(), Some("Thing"));
    }

    #[test]
    fn zit_path_lowercase_last_segment_has_no_type() {
        for path in ["foo::bar", "m::helper", "Type::lower"] {
            assert_eq!(type_of(path, 0), None, "{path}");
        }
    }

    #[test]
    fn zit_path_multi_character_screaming_case_has_no_type() {
        for path in ["Foo::ONE", "MAX", "Scalar::ZERO", "m::X1"] {
            assert_eq!(type_of(path, 0), None, "{path}");
        }
    }

    #[test]
    fn zit_path_bare_none_is_option() {
        assert_eq!(type_of("None", 0).as_deref(), Some("Option<_>"));
    }

    #[test]
    fn zit_path_unit_variant_is_its_enum() {
        assert_eq!(type_of("Mode::Fast", 0).as_deref(), Some("Mode"));
        assert_eq!(type_of("m::Mode::Fast", 0).as_deref(), Some("m::Mode"));
    }

    #[test]
    fn zit_path_other_uppercase_path_is_itself() {
        assert_eq!(type_of("m::Thing", 0).as_deref(), Some("m::Thing"));
        assert_eq!(type_of("A", 0).as_deref(), Some("A"));
    }
}
