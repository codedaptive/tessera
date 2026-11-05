use super::require_absolute_root;

// Fork cli-jobs.ts:202-205: validation preserves the given spelling.
#[test]
fn fence_absolute_root_is_not_canonicalized_by_validation() {
    assert_eq!(require_absolute_root("/root/../project"), Ok("/root/../project"));
    for root in ["", ".", "relative"] {
        assert_eq!(require_absolute_root(root), Err(format!("the root must be an absolute path: {root}")));
    }
}
