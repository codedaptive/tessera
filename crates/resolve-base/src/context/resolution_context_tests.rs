use super::{MemoryContext, ResolutionContext};

#[test]
fn project_root_defaults_to_none_without_a_disk_root() {
    let context: &dyn ResolutionContext = &MemoryContext::default();
    assert_eq!(context.project_root(), None);
}
