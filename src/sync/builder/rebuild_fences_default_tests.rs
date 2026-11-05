use super::RebuildFences;

// Fork fences.ts:91-96, 177-182: an empty registry has nothing to release.
#[test]
fn fence_default_registry_has_no_leases() {
    let mut fences = RebuildFences::default();
    assert!(fences.leases.is_empty());
    fences.release_all();
    assert!(fences.leases.is_empty());
}
