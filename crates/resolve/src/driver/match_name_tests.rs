//! `match_name`: Swift type-path and type calls first, then the name matcher, then the label retarget.

use super::ReferenceResolver;
use crate::test_support::node_at;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

const A: &str = "A.swift";
const SRC: &str = "enum API {
    struct Route {
        static func query() {}
    }
}
struct Other {
    func query() {}
}
struct Helpers {
    static func make(a: Int) {}
    static func make(b: Int) {}
}
func free() {}
";
const B: &str = "B.swift";
const CALLS: &str = "func caller() {
    API.Route.query()
    Helpers.make(b: 1)
    free()
    JSONDecoder.decode()
}
";

fn target(name: &str, line: u32) -> Option<String> {
    let ctx = swift_project(&[(A, SRC), (B, CALLS)]);
    let resolver = ReferenceResolver::new(&ctx);
    let mut r = uref(
        "caller",
        name,
        EdgeKind::Calls.into(),
        B,
        Language::Swift,
        line,
    );
    r.column = 4;
    resolver.match_name(&r).map(|f| f.target_node_id)
}

#[test]
fn a_type_path_call_lands_on_its_types_member_only() {
    let ctx = swift_project(&[(A, SRC)]);
    assert_eq!(target("API.Route.query", 2), Some(node_at(&ctx, A, 3).id));
}

#[test]
fn a_type_call_moves_to_the_overload_its_labels_fit() {
    let ctx = swift_project(&[(A, SRC)]);
    assert_eq!(target("Helpers.make", 3), Some(node_at(&ctx, A, 11).id));
}

#[test]
fn other_names_go_to_the_name_matcher() {
    let ctx = swift_project(&[(A, SRC)]);
    assert_eq!(target("free", 4), Some(node_at(&ctx, A, 13).id));
    assert_eq!(target("JSONDecoder.decode", 5), None);
}
