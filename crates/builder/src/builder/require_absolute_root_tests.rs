use super::require_absolute_root;

// Fork service.ts:121-128.
#[test]
fn fence_requires_an_absolute_root() {
    assert_eq!(require_absolute_root("/project/../project"), Ok("/project/../project"));
    assert_eq!(require_absolute_root("project"), Err("the root must be an absolute path: project".into()));
    assert_eq!(require_absolute_root(""), Err("the root must be an absolute path: ".into()));
}
