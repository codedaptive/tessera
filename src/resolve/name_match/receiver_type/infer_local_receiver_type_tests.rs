//! A Swift receiver's type from its declaration in the function around the call.

use super::infer_local_receiver_type::infer_local_receiver_type;
use crate::resolve::test_support::{swift_project, uref};
use crate::shared::{EdgeKind, Language};

const FILE: &str = "struct Holder {
    let store = Store()
    func one() -> Bool {
        var heap = TopKHeap()
        return heap.sorted()
    }
    func two(_ p: ProjectType) -> Int { p.count() }
    func three() -> Bool { store.contains(1) }
    func four() {
        let heap = Other()
        heap = TopKHeap()
        heap.sorted()
    }
}
";

fn infer(receiver: &str, line: u32, language: Language) -> Option<String> {
    let ctx = swift_project(&[("Sources/A/H.swift", FILE)]);
    let r = uref(
        "c",
        "x.y",
        EdgeKind::Calls.into(),
        "Sources/A/H.swift",
        language,
        line,
    );
    infer_local_receiver_type(receiver, &r, &ctx)
}

#[test]
fn a_local_or_a_parameter_of_the_calling_function() {
    assert_eq!(
        infer("heap", 5, Language::Swift).as_deref(),
        Some("TopKHeap")
    );
    assert_eq!(
        infer("p", 7, Language::Swift).as_deref(),
        Some("ProjectType")
    );
}

#[test]
fn the_nearest_declaration_above_the_call_wins() {
    assert_eq!(
        infer("heap", 12, Language::Swift).as_deref(),
        Some("TopKHeap")
    );
}

#[test]
fn a_property_outside_the_function_is_not_read_here() {
    assert_eq!(infer("store", 8, Language::Swift), None);
}

#[test]
fn another_language_or_an_unknown_file_answers_nothing() {
    assert_eq!(infer("heap", 5, Language::Kotlin), None);
    let ctx = swift_project(&[("Sources/A/H.swift", FILE)]);
    let r = uref(
        "c",
        "x.y",
        EdgeKind::Calls.into(),
        "Sources/A/Gone.swift",
        Language::Swift,
        5,
    );
    assert_eq!(infer_local_receiver_type("heap", &r, &ctx), None);
}
