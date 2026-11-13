use super::{run_blast, BlastArgs};
use crate::blast::IncomingEdge;
use crate::test_support::{node, FakeStore};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use vcs::{ChangeKind, ChangedPath, Changes, ChangesSince, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

struct FakeVcs {
    known: bool,
    readable: bool,
}

impl Vcs for FakeVcs {
    fn resolve_revision(&self, _: &Path, _: &str) -> Result<Option<Revision>, VcsError> {
        Ok(self.known.then(|| Revision("abc123".into())))
    }
    fn changes(&self, _: &Path, _: &ChangesSince) -> Result<Option<Changes>, VcsError> {
        if !self.readable { return Err(VcsError::Unavailable); }
        Ok(Some(Changes { paths: vec![ChangedPath { path: "src/a.rs".into(), kind: ChangeKind::Changed }], patch: None }))
    }
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> { Err(VcsError::Unavailable) }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> { Err(VcsError::Unavailable) }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> { Err(VcsError::Unavailable) }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> { Err(VcsError::Unavailable) }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> { Err(VcsError::Unavailable) }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> { Err(VcsError::Unavailable) }
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> { Err(VcsError::Unavailable) }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { Err(VcsError::Unavailable) }
}

fn vcs() -> FakeVcs { FakeVcs { known: true, readable: true } }
fn run(args: BlastArgs) -> String {
    run_blast(&vcs(), &FakeStore::default(), Path::new("/work/repo"), &args).unwrap()
}
fn json_args() -> BlastArgs {
    BlastArgs { format: Some("json".into()), ..Default::default() }
}
fn json_depth(depth: Option<Value>) -> Value {
    let text = run(BlastArgs { depth, ..json_args() });
    serde_json::from_str::<Value>(&text).unwrap()["depth"].clone()
}

#[test]
fn format_defaults_to_text() {
    let output = run(BlastArgs::default());
    assert!(output.starts_with("blast radius — working tree vs HEAD (depth 2)"), "{output}");
}

#[test]
fn bad_format_returns_guidance_before_depth_or_diff() {
    let output = run(BlastArgs { format: Some("yaml".into()), depth: Some(json!("0")), ..Default::default() });
    assert_eq!(output, "✗ --format must be text, markdown or json, got \"yaml\"");
}

#[test]
fn depth_defaults_to_two() { assert_eq!(json_depth(None), json!(2)); }

#[test]
fn closure_depth_aliases_are_case_insensitive() {
    for raw in ["all", "FULL", "max"] { assert_eq!(json_depth(Some(json!(raw))), Value::Null, "{raw}"); }
}

#[test]
fn invalid_depths_include_the_original_text() {
    for raw in ["0", "-1", "abc", ""] {
        assert_eq!(run(BlastArgs { depth: Some(json!(raw)), ..Default::default() }),
            format!("✗ --depth must be a positive number or \"all\", got \"{raw}\""));
    }
}

#[test]
fn numeric_depths_are_floored() {
    for (raw, expected) in [(json!(3), 3), (json!("2.7"), 2), (json!(1.5), 1)] {
        assert_eq!(json_depth(Some(raw)), json!(expected));
    }
}

#[test]
fn unknown_base_explains_how_to_fetch_history() {
    let vcs = FakeVcs { known: false, readable: true };
    let args = BlastArgs { base: Some("origin/main".into()), ..Default::default() };
    assert_eq!(run_blast(&vcs, &FakeStore::default(), Path::new("/work/repo"), &args).unwrap(),
        "✗ base ref \"origin/main\" is not in this checkout.\n  In CI, fetch enough history for the merge base: actions/checkout with `fetch-depth: 0`.");
}

#[test]
fn unreadable_diff_explains_the_repository_requirement() {
    let vcs = FakeVcs { known: true, readable: false };
    assert_eq!(run_blast(&vcs, &FakeStore::default(), Path::new("/work/repo"), &BlastArgs::default()).unwrap(),
        "✗ could not read a diff in /work/repo — is this a git repository?");
}

#[test]
fn json_has_exactly_one_trailing_newline() {
    let output = run(json_args());
    assert!(output.ends_with('\n'));
    assert!(!output.ends_with("\n\n"));
    assert!(serde_json::from_str::<Value>(&output).unwrap().is_object());
}

#[test]
fn strict_excludes_a_questionable_dependent() {
    let store = FakeStore {
        nodes: vec![node("file", "src/a.rs", "file", "L1-L9"), node("caller", "lib/c.rs", "function", "L1-L2")],
        edges: vec![IncomingEdge { source: "caller".into(), target: "file".into(), kind: "calls".into(), questionable: true }],
        ..Default::default()
    };
    let loose = run_blast(&vcs(), &store, Path::new("/work/repo"), &json_args()).unwrap();
    let loose: Value = serde_json::from_str(&loose).unwrap();
    assert_eq!(loose["impacted"].as_array().unwrap().len(), 1);
    assert_eq!(loose["impacted"][0]["questionable"], true);
    let args = BlastArgs { strict: true, ..json_args() };
    let output = run_blast(&vcs(), &store, Path::new("/work/repo"), &args).unwrap();
    let report: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(report["strict"], true);
    assert_eq!(report["impacted"], json!([]));
}
