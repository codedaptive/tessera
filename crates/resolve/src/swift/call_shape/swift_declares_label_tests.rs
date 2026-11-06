use super::swift_declares_label::swift_declares_label;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn a_project_label_identifies_the_method_and_a_std_label_does_not() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.swift", "extension W {\n    func contains(jpeg marker: Int) -> Bool { false }\n    func index(of x: Int) {}\n}\n");
    let contains = node(
        "1",
        NodeKind::Method,
        "contains",
        "W::contains",
        "A.swift",
        Language::Swift,
        2,
    );
    let index = node(
        "2",
        NodeKind::Method,
        "index",
        "W::index",
        "A.swift",
        Language::Swift,
        3,
    );
    assert!(swift_declares_label(&contains, "jpeg", &ctx));
    assert!(!swift_declares_label(&contains, "png", &ctx));
    assert!(!swift_declares_label(&contains, "", &ctx));
    assert!(!swift_declares_label(&index, "of", &ctx));
}
