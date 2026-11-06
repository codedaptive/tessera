use super::retarget_swift_overload::retarget_swift_overload;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

const SRC: &str = "class T {
    func tableView(_ t: Int, numberOfRowsInSection s: Int) -> Int { 0 }
    func tableView(_ t: Int, titleForHeaderInSection s: Int) -> Int {
        return self.tableView(t, numberOfRowsInSection: s)
    }
}
";

fn ctx() -> MemoryContext {
    let mut c = MemoryContext::default();
    c.add_file("T.swift", SRC);
    for (id, line) in [("rows", 2), ("title", 3)] {
        let mut n = node(
            id,
            NodeKind::Method,
            "tableView",
            "T::tableView",
            "T.swift",
            Language::Swift,
            line,
        );
        n.end_line = if id == "rows" { 2 } else { 5 };
        c.add_node(n);
    }
    c
}

#[test]
fn a_call_moves_to_the_one_overload_its_labels_fit() {
    let c = ctx();
    let mut r = uref(
        "title",
        "tableView",
        EdgeKind::Calls.into(),
        "T.swift",
        Language::Swift,
        4,
    );
    r.column = 20;
    let found = ResolvedRef::new(&r, "title", 0.9, ResolvedBy::ExactMatch);
    assert_eq!(
        retarget_swift_overload(found, &r, &c).target_node_id,
        "rows"
    );
    // A fitting answer, or another language, stays.
    let fits = ResolvedRef::new(&r, "rows", 0.9, ResolvedBy::ExactMatch);
    assert_eq!(retarget_swift_overload(fits, &r, &c).target_node_id, "rows");
    let mut kotlin = r.clone();
    kotlin.language = Language::Kotlin;
    let found = ResolvedRef::new(&kotlin, "title", 0.9, ResolvedBy::ExactMatch);
    assert_eq!(
        retarget_swift_overload(found, &kotlin, &c).target_node_id,
        "title"
    );
}
