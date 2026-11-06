//! `resolve_aliased_import`: aliases, workspace packages, conventions, then a direct path.

use serde_json::json;

use super::resolve_aliased_import::resolve_aliased_import;
use super::test_fixture::project;
use crate::resolve::project_config::ProjectConfig;
use crate::shared::Language;

fn resolve(
    import: &str,
    from: &str,
    indexed: &[&str],
    disk: &[(&str, serde_json::Value)],
) -> Option<String> {
    let ctx = project(indexed, disk);
    resolve_aliased_import(
        import,
        from,
        Language::Typescript,
        &ctx,
        &ProjectConfig::default(),
    )
}

#[test]
fn the_nearest_apps_aliases_come_before_the_roots() {
    let disk = [
        (
            "tsconfig.json",
            json!({"compilerOptions": {"baseUrl": ".", "paths": {"@/*": ["root/*"]}}}),
        ),
        (
            "app/tsconfig.json",
            json!({"compilerOptions": {"baseUrl": ".", "paths": {"@/*": ["src/*"]}}}),
        ),
    ];
    let indexed = ["app/src/a.ts", "root/a.ts", "app/main.ts"];
    assert_eq!(
        resolve("@/a", "app/main.ts", &indexed, &disk).as_deref(),
        Some("app/src/a.ts")
    );
    assert_eq!(
        resolve("@/a", "other/main.ts", &indexed, &disk).as_deref(),
        Some("root/a.ts")
    );
}

#[test]
fn a_workspace_package_prefers_an_indexed_directory_to_a_directory_only_on_disk() {
    let disk = [
        ("package.json", json!({"workspaces": ["packages/*"]})),
        ("packages/ui/package.json", json!({"name": "@acme/ui"})),
    ];
    assert_eq!(
        resolve(
            "@acme/ui/widgets",
            "apps/a.ts",
            &["packages/ui/widgets/index.ts"],
            &disk
        )
        .as_deref(),
        Some("packages/ui/widgets/index.ts")
    );
    assert_eq!(resolve("@acme/ui/widgets", "apps/a.ts", &[], &disk), None);
}

#[test]
fn conventions_then_a_direct_path_and_a_miss_is_none() {
    assert_eq!(
        resolve("~/a", "src/m.ts", &["src/a.ts"], &[]).as_deref(),
        Some("src/a.ts")
    );
    assert_eq!(
        resolve("@src/a", "src/m.ts", &["src/a.ts"], &[]).as_deref(),
        Some("src/a.ts")
    );
    assert_eq!(
        resolve("lib/a", "src/m.ts", &["lib/a.ts"], &[]).as_deref(),
        Some("lib/a.ts")
    );
    assert_eq!(resolve("nothing/here", "src/m.ts", &[], &[]), None);
}
