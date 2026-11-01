use super::swift_call_fits_labels::swift_call_fits_labels;
use crate::resolve::context::MemoryContext;
use crate::resolve::test_support::{node, uref};
use crate::shared::{EdgeKind, Language, NodeKind};

#[test]
fn the_calls_labels_are_read_against_the_declarations_parameters() {
    let mut c = MemoryContext::default();
    c.add_file(
        "A.swift",
        "enum R {\n    static func query(on db: Int) {}\n    static func query(on db: Int, limit: Int) {}\n}\n",
    );
    c.add_file(
        "B.swift",
        "let x = R.query(on: 1, limit: 2)\nlet y = R.query\n",
    );
    let one = node(
        "1",
        NodeKind::Method,
        "query",
        "R::query",
        "A.swift",
        Language::Swift,
        2,
    );
    let two = node(
        "2",
        NodeKind::Method,
        "query",
        "R::query",
        "A.swift",
        Language::Swift,
        3,
    );
    let mut r = uref(
        "f",
        "R.query",
        EdgeKind::Calls.into(),
        "B.swift",
        Language::Swift,
        1,
    );
    r.column = 8;
    assert_eq!(swift_call_fits_labels(&r, &one, &c), Some(false));
    assert_eq!(swift_call_fits_labels(&r, &two, &c), Some(true));
    let bare = uref(
        "f",
        "R.query",
        EdgeKind::Calls.into(),
        "B.swift",
        Language::Swift,
        2,
    );
    assert_eq!(swift_call_fits_labels(&bare, &one, &c), None);
}
