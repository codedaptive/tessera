use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ::builder::{PathsSync, RefusalReason, RefusedPath};
use ::server_core::protocol::{FreshSync, FreshSyncError};
use ::tool_changed::handlers::xiu_changed::{changed_definition, handle_changed, ChangedTool};
use ::tool_support::registry::ProjectTool;
use serde_json::{json, Value};

use crate::changed_repo::IndexedRepo;

struct PathsFreshSync {
    result: Result<PathsSync, FreshSyncError>,
    asked: Mutex<Vec<Vec<String>>>,
    roots: Mutex<Vec<PathBuf>>,
}

impl FreshSync for PathsFreshSync {
    fn sync_now(&self, _root: &Path) -> Result<usize, FreshSyncError> {
        Ok(0)
    }

    fn sync_paths(&self, root: &Path, paths: &[String]) -> Result<PathsSync, FreshSyncError> {
        self.roots.lock().unwrap().push(root.to_path_buf());
        self.asked.lock().unwrap().push(paths.to_vec());
        self.result.clone()
    }
}

fn changed_tool() -> ChangedTool {
    ChangedTool {
        project: ProjectTool {
            name: "codegraph_changed",
            definition: changed_definition,
            answer: handle_changed,
            worktree_notice: false,
        },
    }
}

#[test]
fn zit_changed_json_answers() {
    let repo = IndexedRepo::new("xiu-changed-json", &[("src/a.rs", "fn a() {}\n")]);
    for (name, paths, result, expected) in [
        (
            "accepted",
            vec!["src/a.rs", "src/b.rs"],
            Ok(PathsSync {
                accepted: vec!["src/a.rs".into(), "src/b.rs".into()],
                refused: vec![],
                changed: 2,
            }),
            json!({"accepted": ["src/a.rs", "src/b.rs"], "refused": [], "changed": 2}),
        ),
        (
            "refusal reasons",
            vec!["src/a.rs", "../outside.rs", "image.png", "ignored.rs"],
            Ok(PathsSync {
                accepted: vec!["src/a.rs".into()],
                refused: vec![
                    RefusedPath { path: "../outside.rs".into(), reason: RefusalReason::OutsideRoot },
                    RefusedPath { path: "image.png".into(), reason: RefusalReason::NotIndexable },
                    RefusedPath { path: "ignored.rs".into(), reason: RefusalReason::Ignored },
                ],
                changed: 1,
            }),
            json!({"accepted": ["src/a.rs"], "refused": [
                {"path": "../outside.rs", "reason": "This path is outside the project's folder."},
                {"path": "image.png", "reason": "Tessera does not index this kind of file."},
                {"path": "ignored.rs", "reason": "The project's ignore rules leave this path out of the index."}
            ], "changed": 1}),
        ),
        (
            "lock contended",
            vec!["src/b.rs", "src/a.rs"],
            Err(FreshSyncError::LockContended("held".into())),
            json!({"accepted": [], "refused": [
                {"path": "src/b.rs", "reason": "Another process is writing this index; ask again."},
                {"path": "src/a.rs", "reason": "Another process is writing this index; ask again."}
            ], "changed": 0}),
        ),
    ] {
        let sync = PathsFreshSync { result, asked: Mutex::new(vec![]), roots: Mutex::new(vec![]) };
        let answer = repo.call(&changed_tool(), json!({"paths": paths}), Some(&sync));
        assert!(!answer.is_error, "{name}");
        let actual: Value = serde_json::from_str(&answer.content[0].text).unwrap();
        assert_eq!(actual, expected, "{name}");
        assert_eq!(*sync.asked.lock().unwrap(), vec![paths], "{name}");
        assert_eq!(*sync.roots.lock().unwrap(), vec![repo.root().to_path_buf()], "{name}");
    }
}

#[test]
fn zit_changed_plain_text_answers() {
    let repo = IndexedRepo::new("xiu-changed-text", &[("src/a.rs", "fn a() {}\n")]);
    for (name, result, expected) in [
        ("bare", None,
            "No builder runs for this session, so Tessera cannot re-read these paths; nothing was accepted. Ask again through the server."),
        ("no builder", Some(Err(FreshSyncError::NoBuilder)),
            "No builder runs for this session, so Tessera cannot re-read these paths; nothing was accepted. Ask again through the server."),
        ("failed", Some(Err(FreshSyncError::Failed("builder down".into()))),
            "The builder could not re-read these paths (builder down); nothing was accepted. Ask again."),
    ] {
        let sync = result.map(|result| PathsFreshSync {
            result, asked: Mutex::new(vec![]), roots: Mutex::new(vec![]),
        });
        let answer = repo.call(&changed_tool(), json!({"paths": ["src/a.rs"]}),
            sync.as_ref().map(|sync| sync as &dyn FreshSync));
        assert!(!answer.is_error, "{name}");
        assert_eq!(answer.content[0].text, expected, "{name}");
        if let Some(sync) = sync {
            assert_eq!(*sync.asked.lock().unwrap(), vec![vec!["src/a.rs"]], "{name}");
            assert_eq!(*sync.roots.lock().unwrap(), vec![repo.root().to_path_buf()], "{name}");
        }
    }
}
