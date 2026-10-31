//! `extends` targets: relative with and without `.json`, a directory's tsconfig, and node_modules by walking up.

use super::resolve_extends_target::resolve_extends_target;
use crate::resolve::test_support::disk_context;

fn ctx() -> crate::resolve::context::MemoryContext {
    disk_context(&[
        ("base.json", "{}".into()),
        ("shared/tsconfig.json", "{}".into()),
        ("node_modules/@acme/cfg/tsconfig.json", "{}".into()),
        ("node_modules/plain.json", "{}".into()),
        ("apps/web/tsconfig.json", "{}".into()),
    ])
}

#[test]
fn a_relative_target_is_tried_as_written_then_with_json_then_as_a_directory() {
    let c = ctx();
    assert_eq!(
        resolve_extends_target(&c, "./base.json", "").as_deref(),
        Some("base.json")
    );
    assert_eq!(
        resolve_extends_target(&c, "./base", "").as_deref(),
        Some("base.json")
    );
    assert_eq!(
        resolve_extends_target(&c, "./shared", "").as_deref(),
        Some("shared/tsconfig.json")
    );
    assert_eq!(
        resolve_extends_target(&c, "../base", "apps").as_deref(),
        Some("base.json")
    );
    assert_eq!(resolve_extends_target(&c, "./nope", ""), None);
}

#[test]
fn a_package_specifier_is_found_by_walking_up_from_the_config() {
    let c = ctx();
    assert_eq!(
        resolve_extends_target(&c, "@acme/cfg", "apps/web").as_deref(),
        Some("node_modules/@acme/cfg/tsconfig.json")
    );
    assert_eq!(
        resolve_extends_target(&c, "plain", "").as_deref(),
        Some("node_modules/plain.json")
    );
    assert_eq!(resolve_extends_target(&c, "missing-pkg", "apps/web"), None);
}
