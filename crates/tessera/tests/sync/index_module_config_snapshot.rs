//! A cold build stamps the module config snapshot: after `index_repo` over a project with a `tsconfig.json`, the
//! store's `MODULE_CONFIG_METADATA_KEY` metadata holds a JSON object giving `tsconfig.json` a digest and an absent
//! `jsconfig.json` the value `"absent"`, the snapshot a later sync compares against.
//! Joins a cold build (`index_repo`), the resolve lane's module config and the store.

use ::index::{index_repo, IndexOptions, NoSearchSink};
use ::repo_state::git::temp_dir;
use ::store::Store;

use crate::support::write;

#[test]
fn rit_cold_build_stamps_module_config_snapshot() {
    let dir = temp_dir("cold-build-module-config-snapshot");
    let root = dir.join("project");
    write(&root, "tsconfig.json", r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["src/*"]}}}"#);
    write(&root, "src/a.ts", "export function a() {}\n");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    let result = index_repo(&root, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "cold build failed: {result:?}");
    let snapshot = store.metadata(::resolve_base::module_config::MODULE_CONFIG_METADATA_KEY).unwrap();
    assert!(snapshot.is_some(), "cold build must store the module config snapshot");
    let snapshot: serde_json::Value = serde_json::from_str(snapshot.as_deref().unwrap()).unwrap();
    let entries = snapshot.as_object().unwrap();
    let tsconfig = entries.get("tsconfig.json").and_then(|value| value.as_str());
    assert!(tsconfig.is_some_and(|value| value != "absent"), "tsconfig.json must have a digest: {snapshot}");
    assert_eq!(entries.get("jsconfig.json").and_then(|value| value.as_str()), Some("absent"));
}
