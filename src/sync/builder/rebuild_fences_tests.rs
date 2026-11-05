use super::builder_test_support::{idle_shared, repo};
use super::FenceKind;

// Fork fences.ts:29-30: the registry belongs to a service, not the process.
#[test]
fn fence_registry_is_service_local() {
    let root = repo("fence-service-local");
    let (first, _) = idle_shared("fence-service-local-first");
    let (second, _) = idle_shared("fence-service-local-second");
    first.lock().fences.fence(&root.to_string_lossy(), FenceKind::Index, None).unwrap();
    assert!(first.lock().fences.is_fenced(&root));
    assert!(!second.lock().fences.is_fenced(&root));
    first.lock().fences.release_all();
}
