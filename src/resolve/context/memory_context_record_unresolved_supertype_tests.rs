//! Recorded unresolved supertype names read back through the trait.

use super::{MemoryContext, ResolutionContext};

#[test]
fn unresolved_names_are_sorted_per_node() {
    let ctx = MemoryContext::default();
    ctx.record_unresolved_supertype("A", "View");
    ctx.record_unresolved_supertype("A", "Codable");
    ctx.record_unresolved_supertype("B", "Error");
    assert_eq!(ctx.get_unresolved_supertype_names("A"), ["Codable", "View"]);
    assert_eq!(ctx.get_unresolved_supertype_names("B"), ["Error"]);
    assert!(ctx.get_unresolved_supertype_names("C").is_empty());
}
