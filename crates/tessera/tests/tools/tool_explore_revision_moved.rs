//! Explore catches up a moved or empty revision before reading source.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

use serde_json::json;
use ::cli::registry::tool_registry;
use ::index::{index_repo, sync_repo, IndexOptions, NoSearchSink};
use ::repo_state::GitVcs;
use ::search::search::corpus::SearchWriter;
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::{OpenProjects, ProjectOpener};
use ::server_core::protocol::{FreshSync, FreshSyncError, SessionCall, ToolCall};
use ::store::{location::database_path, schema::INDEXED_AT_COMMIT_KEY, Store};
use ::tool_support::project::open_indexed_project;

use crate::blast_repo::BlastRepo;

#[derive(Default)]
struct RevisionSync(Mutex<Vec<PathBuf>>);

impl FreshSync for RevisionSync {
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        self.0.lock().unwrap().push(root.to_path_buf());
        let store = Store::open_writer(&database_path(root)).map_err(|e| FreshSyncError::Failed(e.to_string()))?;
        let vcs = GitVcs::default();
        let options = IndexOptions { git: Some(&vcs), threads: 1, ..IndexOptions::default() };
        let result = sync_repo(root, &store, &options, &mut NoSearchSink, &mut |_| {}, None)
            .map_err(|e| FreshSyncError::Failed(e.to_string()))?;
        store.close().map_err(|e| FreshSyncError::Failed(e.to_string()))?;
        Ok(result.added.len() + result.modified.len() + result.removed.len())
    }
}

fn head(root: &Path) -> String {
    let output = Command::new("git").current_dir(root).args(["rev-parse", "HEAD"]).output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

fn run_case(case: &str) {
    let repo = BlastRepo::new(case);
    repo.write("src/x.rs", "pub fn x() {}\n");
    repo.write("src/y.rs", "pub fn y() {}\n");
    repo.commit("first");
    let first = head(&repo.root);
    repo.write("src/x.rs", "pub fn x() {}\npub fn only_second() {}\n");
    repo.commit("second");
    let second = head(&repo.root);
    let db = database_path(&repo.root);
    let store = Store::open_writer(&db).unwrap();
    let vcs = GitVcs::default();
    let options = IndexOptions { git: Some(&vcs), threads: 1, ..IndexOptions::default() };
    let mut search = SearchWriter::open(&db).unwrap();
    assert!(index_repo(&repo.root, &store, &options, &mut search, &mut |_| {}, None).unwrap().success);
    if case == "empty-revision" {
        store.set_metadata(INDEXED_AT_COMMIT_KEY, "", 1000).unwrap();
    }
    store.close().unwrap();
    if case != "empty-revision" {
        repo.git(&["checkout", "--detach", &first]);
    }
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let call = ToolCall {
        project_path: repo.root.clone(), focus: vec![],
        args: json!({"query": if case == "cannot-wait" { "src/x.rs" } else { "src/y.rs" }}).as_object().unwrap().clone(),
        anchor: RepoAnchor { launch_dir: repo.root.clone(), root: repo.root.clone(), common_dir: None },
        projects: Arc::new(OpenProjects::new(opener, None)),
    };
    let sync = RevisionSync::default();
    let slot = Mutex::new(None);
    let allowlist = ToolAllowlist::default();
    let session = SessionCall::new(&slot, true, &allowlist).with_fresh_sync(&sync);
    let registry = tool_registry();
    let tool = registry.get("codegraph_explore").unwrap();
    let result = if case == "cannot-wait" { tool.call(&call) } else { tool.call_in_session(&call, &session) }.unwrap();
    assert!(!result.is_error, "{case}: {:?}", result.content);
    let text = &result.content[0].text;
    if case == "cannot-wait" {
        assert!(text.ends_with(&format!("\n\nStale: src/x.rs\nIndex: {second} write 1")), "{case}: {text}");
        assert!(sync.0.lock().unwrap().is_empty());
    } else {
        assert_eq!(*sync.0.lock().unwrap(), [repo.root.clone()], "{case}: {text}");
        let (revision, writes) = if case == "empty-revision" { (&second, 1) } else { (&first, 2) };
        assert!(text.ends_with(&format!("\n\nIndex: {revision} write {writes}")), "{case}: {text}");
    }
}

#[test]
fn zit_explore_revision_catch_up() {
    let mut failures = Vec::new();
    for case in ["moved-unchanged-file", "empty-revision", "cannot-wait"] {
        if let Err(error) = std::panic::catch_unwind(|| run_case(case)) {
            failures.push(format!("{case}: {}", error.downcast_ref::<String>().map(String::as_str).or_else(|| error.downcast_ref::<&str>().copied()).unwrap_or("panic")));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
