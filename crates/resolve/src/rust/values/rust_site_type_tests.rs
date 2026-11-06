//! Sibling unit tests of `rust_site_type`: a pattern name takes the type its pattern site declares. `Some` and `Ok` read the
//! first argument of an `Option` or `Result`, `Err` the second of a `Result`, a tuple position its element, a struct field
//! the declared field. An enum variant needs an enum owner, and a field the struct does not declare has no type.

use super::rust_site_type::rust_site_type;
use crate::rust::scope::rust_scopes_of;
use crate::rust::scopes::RustPatternSite;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SRC: &str = "pub struct Inner;\npub struct Thing { pub x: u8 }\npub struct Other;\npub enum Mode { Fast }\nfn f(o: Option<Inner>, r: Result<Inner, Error>, t: (u8, Inner), th: Thing, m: Mode) {\n    let _a = o;\n}\n";

fn site(path: &str, index: Option<usize>, field: Option<&str>) -> RustPatternSite {
    RustPatternSite {
        path: path.into(),
        index,
        field: field.map(String::from),
    }
}

/// The written type `site` declares, with `scrutinee` the bound value's name.
fn declared_by(pattern: &RustPatternSite, scrutinee: Option<&str>) -> Option<String> {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let scopes = rust_scopes_of("src/lib.rs", cx).expect("the file is read");
    let r: UnresolvedRef = source_ref(
        SRC,
        "let _a",
        "o",
        "from",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::References),
    );
    let at = SRC.find("let _a").expect("the site is written");
    rust_site_type(pattern, scrutinee, at, &scopes, &r, cx, 0).map(|w| w.text)
}

#[test]
fn a_some_pattern_is_the_option_payload() {
    assert_eq!(
        declared_by(&site("Some", Some(0), None), Some("o")).as_deref(),
        Some("Inner")
    );
}

#[test]
fn an_err_pattern_is_the_result_error_type() {
    assert_eq!(
        declared_by(&site("Err", Some(0), None), Some("r")).as_deref(),
        Some("Error")
    );
}

/// Enhanced control: `Err` names the second argument of a `Result`, so on an `Option` it has no type.
#[test]
fn an_err_pattern_on_an_option_has_no_type() {
    assert_eq!(declared_by(&site("Err", Some(0), None), Some("o")), None);
}

#[test]
fn a_tuple_position_is_the_tuple_element() {
    assert_eq!(
        declared_by(&site("", Some(1), None), Some("t")).as_deref(),
        Some("Inner")
    );
}

#[test]
fn a_struct_field_is_the_declared_field_type() {
    assert_eq!(
        declared_by(&site("Thing", None, Some("x")), Some("th")).as_deref(),
        Some("u8")
    );
}

/// Enhanced control (variant namesake): `Thing::Fast` names a variant only of an enum, and `Thing` is a struct.
#[test]
fn a_variant_path_on_a_struct_is_no_type() {
    assert_eq!(
        declared_by(&site("Thing::Fast", None, Some("x")), Some("th")),
        None
    );
}

#[test]
fn a_field_the_struct_does_not_declare_has_no_type() {
    assert_eq!(
        declared_by(&site("Thing", None, Some("missing")), Some("th")),
        None
    );
}

#[test]
fn a_tuple_position_with_no_scrutinee_has_no_type() {
    assert_eq!(declared_by(&site("", Some(1), None), None), None);
}
