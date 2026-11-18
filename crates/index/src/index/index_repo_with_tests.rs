mod integration {
    use std::collections::HashMap;
    use std::path::Path;
    use std::sync::{mpsc, Arc, Mutex};
    use std::time::Duration;

    use ::repo_state::git::temp_dir;
    use ::resolve::frameworks::FrameworkResolver;
    use ::shared::Language;
    use ::store::Store;

    use super::super::index_seams::IndexSeams;
    use super::super::index_test_support::{timeout_entry, write};
    use super::super::watched::VirtualClock;
    use super::super::{extract_one, index_repo_with, IndexOptions, IndexPhase, IndexProgress};
    use crate::NoSearchSink;

    const SLOW_TEXT: &str = "pub fn slow() {}\n";

    #[test]
    fn zit_cold_build_stamps_module_config_snapshot() {
        let dir = temp_dir("cold-build-module-config-snapshot");
        let root = dir.join("project");
        write(&root, "tsconfig.json", r#"{"compilerOptions":{"baseUrl":".","paths":{"@project/*":["src/*"]}}}"#);
        write(&root, "src/a.ts", "export function a() {}\n");
        let store = Store::open_writer(&dir.join("index.db")).unwrap();
        let result = crate::index_repo(&root, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success, "cold build failed: {result:?}");
        let snapshot = store.metadata(::resolve_base::module_config::MODULE_CONFIG_METADATA_KEY).unwrap();
        assert!(snapshot.is_some(), "cold build must store the module config snapshot");
        let snapshot: serde_json::Value = serde_json::from_str(snapshot.as_deref().unwrap()).unwrap();
        let entries = snapshot.as_object().unwrap();
        let tsconfig = entries.get("tsconfig.json").and_then(|value| value.as_str());
        assert!(tsconfig.is_some_and(|value| value != "absent"), "tsconfig.json must have a digest: {snapshot}");
        assert_eq!(entries.get("jsconfig.json").and_then(|value| value.as_str()), Some("absent"));
    }

    #[test]
    fn rit_a_file_silent_for_three_budgets_is_recorded_timed_out_and_its_late_result_dropped() {
        let dir = temp_dir("index-repo-cold-build-timeout");
        let root = dir.join("project");
        write(&root, "src/a.rs", "pub fn a() {}\n");
        write(&root, "src/slow.rs", SLOW_TEXT);
        write(&root, "src/c.rs", "pub fn c() {}\n");
        let store = Store::open_writer(&dir.join("index.db")).unwrap();
        let (release, held) = mpsc::channel::<()>();
        let held = Mutex::new(held);
        let (done, late_nodes) = mpsc::channel::<usize>();
        let done = Mutex::new(done);
        let seams = IndexSeams {
            extract: Arc::new(
                move |root: &Path,
                      path: &str,
                      overrides: &HashMap<String, Language>,
                      at: i64,
                      frameworks: &[Arc<dyn FrameworkResolver>],
                      _cancel: &::extract_base::ExtractCancel| {
                    if path != "src/slow.rs" {
                        return extract_one(root, path, overrides, at, frameworks);
                    }
                    held.lock().unwrap().recv().unwrap();
                    let bundle = extract_one(root, path, overrides, at, frameworks);
                    done.lock().unwrap().send(bundle.nodes.len()).unwrap();
                    bundle
                },
            ),
            budget: Arc::new(|_: &Path, path: &str| (path == "src/slow.rs").then_some(Duration::from_secs(10))),
            clock: Arc::new(VirtualClock::new()),
        };
        // Sorted, src/slow.rs is the third file: its handover report is the one whose `current` reaches 3. Its late
        // report names it with `current` 2, and releasing there would race the abandonment.
        let mut release = Some(release);
        let mut progress = |p: &IndexProgress| {
            if p.phase == IndexPhase::Parsing && p.current == 3 && p.current_file.as_deref() == Some("src/slow.rs") {
                if let Some(release) = release.take() {
                    release.send(()).unwrap();
                }
            }
        };
        let options = IndexOptions::default();
        let result = index_repo_with(&root, &store, &options, &mut NoSearchSink, &mut progress, None, seams).unwrap();
        assert!(late_nodes.recv().unwrap() > 0, "the late result had nodes");

        let row = store.file_by_path("src/slow.rs").unwrap().unwrap();
        assert_eq!(row.content_hash, ::source_files::hash_content(SLOW_TEXT));
        assert_eq!(row.node_count, 0);
        assert_eq!(row.errors, Some(vec![timeout_entry("src/slow.rs")]));
        assert!(store.nodes_by_file("src/slow.rs").unwrap().is_empty());
        assert!(!store.nodes_by_file("src/a.rs").unwrap().is_empty());
        assert!(!store.nodes_by_file("src/c.rs").unwrap().is_empty());
        assert_eq!((result.files_errored, result.files_indexed), (1, 2));
        assert!(result.errors.contains(&timeout_entry("src/slow.rs")));
    }
}
