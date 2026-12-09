use super::seed_worktree_index_in::seed_worktree_index_in;
use super::session_builder_support_tests::marker;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use crate::engine::Engine;
use ::server_core::anchor::resolve_repo_anchor;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// Records each `ensure_in` as `(project_path, anchor_root, folder)`.
#[derive(Default)]
struct FolderEnsures(Mutex<Vec<(String, String, Option<String>)>>);

impl ProjectBuilder for FolderEnsures {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        panic!("the gate asks ensure_in")
    }

    fn ensure_in(&self, project_path: &Path, anchor_root: &Path, folder: Option<&str>) -> ProjectEnsureOutcome {
        let paths = (project_path.display().to_string(), anchor_root.display().to_string());
        self.0.lock().unwrap().push((paths.0, paths.1, folder.map(str::to_string)));
        ProjectEnsureOutcome::default()
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

mod integration {
    use super::*;

    #[test]
    fn zit_a_cli_index_root_in_a_named_folder_is_ensured_in_that_folder() {
        let tmp = TempDir::new("seed-gate-in-folder");
        let root = tmp.join("plain");
        std::fs::create_dir_all(&root).unwrap();
        marker(&root);
        let builder = Arc::new(FolderEnsures::default());
        let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None)).with_builder(builder.clone());
        let anchor = resolve_repo_anchor(&root);
        assert_eq!(seed_worktree_index_in(&engine, &root, &anchor, Some(&root), Some(".custom")), None);
        let root = root.display().to_string();
        assert_eq!(*builder.0.lock().unwrap(), [(root.clone(), anchor.root.display().to_string(), Some(".custom".to_string()))]);
    }
}
