use super::{StoreFacts, SuspectFacts};
use super::test_reads::{node, FakeReads};
use resolve_base::context::MemoryContext;

fn failing_reads() -> FakeReads {
    FakeReads { fail_name: true, fail_file: true, fail_ids: true, fail_edges: true, ..Default::default() }
}

#[test]
fn unit_a_new_reads_nothing_and_keeps_no_error_until_a_fact_is_asked() {
    let reads = failing_reads();
    let context = MemoryContext::default();
    let facts = StoreFacts::new(&reads, &context);
    assert!(facts.take_error().is_none());
    assert_eq!(facts.definitions("f", "rust"), 0);
    assert!(facts.take_error().is_some());
}

#[test]
fn unit_a_new_answers_over_the_reads_and_context_given() {
    let reads = FakeReads { nodes: vec![
        node("1", "f", "function", "rust", "crates/a-b/src/a.rs", 1),
        node("2", "f", "method", "rust", "crates/a-b/src/b.rs", 2),
    ], ..Default::default() };
    let mut context = MemoryContext::default();
    context.add_disk_file("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n");
    context.add_disk_file("crates/a-b/Cargo.toml", "[package]\nname = \"a-b\"\n");
    let facts = StoreFacts::new(&reads, &context);
    assert_eq!(facts.definitions("f", "rust"), 2);
    let mut map = facts.cargo_crate_map();
    map.sort();
    assert_eq!(map, vec![("a-b".into(), "crates/a-b".into()), ("a_b".into(), "crates/a-b".into())]);
}
