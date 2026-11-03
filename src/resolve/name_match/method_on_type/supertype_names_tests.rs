//! The supertypes a type name has, by name.

use super::supertype_names::supertype_names;
use crate::resolve::swift::type_visibility::SwiftMemo;
use crate::resolve::test_support::swift_project;
use crate::shared::Language;

#[test]
fn the_resolved_supertypes_of_every_declaration_of_the_name() {
    let ctx = swift_project(&[(
        "Sources/A/T.swift",
        "class Base {}\nprotocol Marker {}\nclass Leaf: Base {}\nextension Leaf: Marker {}\n",
    )]);
    let memo = SwiftMemo::default();
    assert_eq!(
        supertype_names("Leaf", Language::Swift, &ctx, &memo),
        ["Base", "Marker"]
    );
    assert!(supertype_names("Base", Language::Swift, &ctx, &memo).is_empty());
}

#[test]
fn a_conformance_to_a_type_the_project_only_extends_counts() {
    let ctx = swift_project(&[
        (
            "App/Card.swift",
            "import SwiftUI\nextension View {\n    func cardStyle() -> some View { padding() }\n}\n",
        ),
        (
            "App/Home.swift",
            "import SwiftUI\nstruct HomeView: View {\n    var body: some View { Text(\"a\") }\n}\n",
        ),
    ]);
    let memo = SwiftMemo::default();
    assert_eq!(
        supertype_names("HomeView", Language::Swift, &ctx, &memo),
        ["View"]
    );
}

#[test]
fn another_languages_type_of_the_name_is_not_asked() {
    let ctx = swift_project(&[("Sources/A/T.swift", "class Base {}\nclass Leaf: Base {}\n")]);
    let memo = SwiftMemo::default();
    assert!(supertype_names("Leaf", Language::Kotlin, &ctx, &memo).is_empty());
}
