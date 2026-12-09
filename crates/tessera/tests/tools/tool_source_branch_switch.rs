//! Symbol and node source answers after a checkout (server spec rules 53 and 55).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use ::cli::registry::tool_registry;
use ::index::{index_repo, sync_repo, IndexOptions, NoSearchSink};
use ::repo_state::GitVcs;
use ::search::search::corpus::SearchWriter;
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::{OpenProjects, ProjectOpener};
use ::server_core::protocol::{FreshSync, FreshSyncError, SessionCall, ToolCall};
use ::store::{location::database_path, Store};
use ::tool_support::project::open_indexed_project;
use serde_json::{json, Value};

use crate::blast_repo::BlastRepo;

struct CheckoutSync {
    calls: Mutex<Vec<PathBuf>>,
    catch_up: bool,
}

impl FreshSync for CheckoutSync {
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        self.calls.lock().unwrap().push(root.to_path_buf());
        if !self.catch_up {
            return Ok(0);
        }
        let store = Store::open_writer(&database_path(root)).map_err(|e| FreshSyncError::Failed(e.to_string()))?;
        let vcs = GitVcs::default();
        let options = IndexOptions { git: Some(&vcs), threads: 1, ..IndexOptions::default() };
        let result = sync_repo(root, &store, &options, &mut NoSearchSink, &mut |_| {}, None)
            .map_err(|e| FreshSyncError::Failed(e.to_string()))?;
        store.close().map_err(|e| FreshSyncError::Failed(e.to_string()))?;
        Ok(result.added.len() + result.modified.len() + result.removed.len())
    }
}

fn run_case(case: &str) {
    let repo = BlastRepo::new(case);
    repo.write("src/x.rs", "pub fn x() {}\n");
    repo.write("src/y.rs", "pub fn y() {}\n");
    repo.commit("old");
    let old = repo.head();
    repo.write("src/x.rs", "pub fn x() {}\npub fn only_pin() {}\n");
    repo.commit("pin");
    let pin = repo.head();
    let db = database_path(&repo.root);
    let store = Store::open_writer(&db).unwrap();
    let vcs = GitVcs::default();
    let options = IndexOptions { git: Some(&vcs), threads: 1, ..IndexOptions::default() };
    let mut search = SearchWriter::open(&db).unwrap();
    assert!(index_repo(&repo.root, &store, &options, &mut search, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    drop(search);
    if case == "symbol_no_revision_folder" {
        repo.git(&["checkout", "--orphan", "unborn"]);
    } else {
        repo.git(&["checkout", "--detach", &old]);
    }

    let symbol_tool = case.starts_with("symbol_");
    let changed = case.contains("changed_file") && !case.contains("unchanged_file");
    let catch_up = case.ends_with("caught_up");
    let args = if symbol_tool {
        json!({"symbol": if changed { "src/x.rs::x" } else { "src/y.rs::y" }})
    } else {
        json!({"symbol": if changed { "x" } else { "y" }, "includeCode": true})
    };
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let call = ToolCall {
        project_path: repo.root.clone(), focus: vec![],
        args: args.as_object().unwrap().clone(),
        anchor: RepoAnchor { launch_dir: repo.root.clone(), root: repo.root.clone(), common_dir: None },
        projects: Arc::new(OpenProjects::new(opener, None)),
    };
    let sync = CheckoutSync { calls: Mutex::new(Vec::new()), catch_up };
    let slot = Mutex::new(None);
    let allowlist = ToolAllowlist::default();
    let session = SessionCall::new(&slot, true, &allowlist).with_fresh_sync(&sync);
    let registry = tool_registry();
    let tool = if symbol_tool { "codegraph_symbol" } else { "codegraph_node" };
    let result = registry.get(tool).unwrap().call_in_session(&call, &session).unwrap();
    let text = &result.content[0].text;
    assert!(!result.is_error, "{case}: {text}");
    assert_eq!(*sync.calls.lock().unwrap(), [repo.root.clone()], "{case}: {text}");

    if symbol_tool {
        let answer: Value = serde_json::from_str(text).unwrap();
        let state = &answer["indexState"][0];
        assert_eq!(state["revision"], json!(if catch_up { &old } else { &pin }), "{case}: {text}");
        assert_eq!(state["writes"], if catch_up { 2 } else { 1 }, "{case}: {text}");
        if catch_up {
            assert!(answer.get("folderRevision").is_none(), "{case}: {text}");
        } else {
            let expected = if case == "symbol_no_revision_folder" { Value::Null } else { json!(old) };
            assert_eq!(answer.get("folderRevision"), Some(&expected), "{case}: {text}");
            let index_pos = text.find("\"indexState\"").unwrap();
            let folder_pos = text.find("\"folderRevision\"").unwrap();
            let after_state = &text[index_pos..folder_pos];
            // A top-level key opens a line at two spaces; `indexState`'s own members sit deeper. None between the
            // two keys means `folderRevision` comes right after `indexState` (rules 53 and 55).
            assert!(!after_state.contains("\n  \""), "{case}: {text}");
            if changed {
                assert_eq!(answer["staleFiles"], json!(["src/x.rs"]), "{case}: {text}");
                assert!(text.find("\"staleFiles\"").unwrap() > folder_pos, "{case}: {text}");
                assert_eq!(answer["stale"], true, "{case}: {text}");
                assert!(answer.get("source").is_none(), "{case}: {text}");
            } else {
                assert!(answer.get("staleFiles").is_none(), "{case}: {text}");
            }
        }
    } else {
        let tail = if catch_up {
            format!("\n\nIndex: {old} write 2")
        } else if changed {
            format!("\n\nStale: src/x.rs\nFolder: {old}\nIndex: {pin} write 1")
        } else {
            format!("\n\nFolder: {old}\nIndex: {pin} write 1")
        };
        assert!(text.ends_with(&tail), "{case}: expected {tail:?}\n{text}");
        if catch_up {
            assert!(!text.lines().any(|line| line.starts_with("Folder:")), "{case}: {text}");
        }
    }
}

mod zit_source_branch_switch {
    use super::run_case;
    macro_rules! rows {
        ($($name:ident),+ $(,)?) => {
            $(#[test] fn $name() { run_case(stringify!($name)); })+
        };
    }
    rows!(
        symbol_unchanged_file_caught_up,
        symbol_unchanged_file_cannot_wait,
        symbol_changed_file_cannot_wait,
        node_unchanged_file_caught_up,
        node_unchanged_file_cannot_wait,
        node_changed_file_cannot_wait,
        symbol_no_revision_folder,
    );
}
