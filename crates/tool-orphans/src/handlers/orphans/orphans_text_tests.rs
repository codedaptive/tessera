use super::orphans_text::orphans_text_over;
use super::OrphansArgs;
use crate::orphans::SearchHits;
use shared::{Edge, EdgeKind, FileRecord, Node, NodeKind, ReferenceKind, UnresolvedReference};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use store::{DominantFileResult, EdgeReads, FileReads, NameSubstringMatch, NameSubstringOptions, NodeReads, ReferenceReads, StoreError};
use vcs::{ChangeKind, ChangedPath, Changes, ChangesSince, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

struct FakeVcs {
    exists: bool,
    ancestor: Option<String>,
    changes: Changes,
    resolution_calls: RefCell<Vec<(PathBuf, String)>>,
    changes_calls: RefCell<Vec<(PathBuf, ChangesSince)>>,
}

impl Default for FakeVcs {
    fn default() -> Self {
        Self {
            exists: true,
            ancestor: Some("0123456789abcdef".into()),
            changes: Changes { paths: vec![], patch: Some(String::new()) },
            resolution_calls: RefCell::new(vec![]),
            changes_calls: RefCell::new(vec![]),
        }
    }
}

impl Vcs for FakeVcs {
    fn resolve_revision(&self, root: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
        self.resolution_calls.borrow_mut().push((root.to_path_buf(), name.into()));
        Ok(self.exists.then(|| Revision("base-id".into())))
    }
    fn common_ancestor(&self, _: &Path, _: &str) -> Result<Option<Revision>, VcsError> { Ok(self.ancestor.clone().map(Revision)) }
    fn changes(&self, root: &Path, since: &ChangesSince) -> Result<Option<Changes>, VcsError> {
        self.changes_calls.borrow_mut().push((root.to_path_buf(), since.clone()));
        Ok(Some(self.changes.clone()))
    }
    fn tracked_changes(&self, _: &Path) -> Result<bool, VcsError> { Ok(false) }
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

#[derive(Default)]
struct Reads {
    nodes: Vec<Node>,
    fail_file: bool,
    file_calls: RefCell<Vec<String>>,
}

impl NodeReads for Reads {
    fn node_by_id(&self, id: &str) -> Result<Option<Node>, StoreError> { Ok(self.nodes.iter().find(|n| n.id == id).cloned()) }
    fn nodes_by_ids(&self, ids: &[&str]) -> Result<Vec<Node>, StoreError> { Ok(self.nodes.iter().filter(|n| ids.contains(&n.id.as_str())).cloned().collect()) }
    fn nodes_by_file(&self, path: &str) -> Result<Vec<Node>, StoreError> { Ok(self.nodes.iter().filter(|n| n.file_path == path).cloned().collect()) }
    fn nodes_by_name(&self, name: &str) -> Result<Vec<Node>, StoreError> { Ok(self.nodes.iter().filter(|n| n.name == name).cloned().collect()) }
    fn nodes_by_qualified_name(&self, _: &str) -> Result<Vec<Node>, StoreError> { unimplemented!() }
    fn nodes_by_lower_name(&self, _: &str) -> Result<Vec<Node>, StoreError> { unimplemented!() }
    fn nodes_by_kind(&self, _: NodeKind) -> Result<Vec<Node>, StoreError> { unimplemented!() }
    fn nodes_by_name_prefix(&self, _: &str, _: usize) -> Result<Vec<Node>, StoreError> { unimplemented!() }
    fn nodes_by_name_substring(&self, _: &str, _: &NameSubstringOptions) -> Result<Vec<NameSubstringMatch>, StoreError> { unimplemented!() }
}
impl EdgeReads for Reads {
    fn edges_out(&self, _: &str, _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { Ok(vec![]) }
    fn edges_in(&self, _: &str, _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { Ok(vec![]) }
    fn edges_out_of(&self, _: &[&str], _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { Ok(vec![]) }
    fn edges_into(&self, _: &[&str], _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { Ok(vec![]) }
    fn edges_of_kind(&self, _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { Ok(vec![]) }
}
impl ReferenceReads for Reads {
    fn references_from(&self, _: &str, _: &[ReferenceKind]) -> Result<Vec<UnresolvedReference>, StoreError> { unimplemented!() }
    fn pending_references_after(&self, _: i64, _: usize, _: Option<bool>) -> Result<Vec<UnresolvedReference>, StoreError> { unimplemented!() }
    fn failed_references_named(&self, _: &[&str]) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> { Ok(vec![]) }
    fn failed_references_from_nodes(&self, _: &[&str], _: &[ReferenceKind]) -> Result<Vec<UnresolvedReference>, StoreError> { Ok(vec![]) }
}
impl FileReads for Reads {
    fn all_files(&self) -> Result<Vec<FileRecord>, StoreError> { unimplemented!() }
    fn file_by_path(&self, path: &str) -> Result<Option<FileRecord>, StoreError> {
        self.file_calls.borrow_mut().push(path.into());
        if self.fail_file {
            Err(StoreError::Unreadable { path: "/fake/index".into(), reason: "currency read failed".into() })
        } else {
            Ok(None)
        }
    }
    fn file_hashes(&self) -> Result<Vec<(String, String)>, StoreError> { unimplemented!() }
    fn cobol_files_by_stem(&self, _: &str) -> Result<Vec<Node>, StoreError> { unimplemented!() }
    fn dominant_file(&self) -> Result<Option<DominantFileResult>, StoreError> { unimplemented!() }
}

fn args() -> OrphansArgs { OrphansArgs { base: Some("base".into()), format: None } }
fn no_search(_: &str, _: usize) -> Result<SearchHits, String> { panic!("unexpected search") }
fn changed(kind: ChangeKind) -> Changes {
    Changes { paths: vec![ChangedPath { path: "a.ts".into(), kind }], patch: Some(String::new()) }
}

#[test]
fn zut_unknown_ref_uses_given_vcs_and_root() {
    let vcs = FakeVcs { exists: false, ..Default::default() };
    orphans_text_over(&vcs, &Reads::default(), &no_search, Path::new("/fake/root"), &args()).unwrap();
    assert_eq!(*vcs.resolution_calls.borrow(), [(PathBuf::from("/fake/root"), "base".into())]);
}

#[test]
fn zut_missing_merge_base_mentions_given_root() {
    let vcs = FakeVcs { ancestor: None, ..Default::default() };
    let text = orphans_text_over(&vcs, &Reads::default(), &no_search, Path::new("/fake/root"), &args()).unwrap();
    assert_eq!(text, "✗ \"base\" and HEAD have no merge base in /fake/root");
}

#[test]
fn zut_diff_uses_given_vcs_root_and_merge_base() {
    let vcs = FakeVcs::default();
    orphans_text_over(&vcs, &Reads::default(), &no_search, Path::new("/fake/root"), &args()).unwrap();
    assert_eq!(*vcs.changes_calls.borrow(), [(PathBuf::from("/fake/root"), ChangesSince::Revision(Revision("0123456789abcdef".into())))]);
}

#[test]
fn zut_file_read_error_is_returned_unchanged() {
    let vcs = FakeVcs { changes: changed(ChangeKind::Added), ..Default::default() };
    let reads = Reads { fail_file: true, ..Default::default() };
    let error = orphans_text_over(&vcs, &reads, &no_search, Path::new("/fake/root"), &args()).unwrap_err();
    match error {
        StoreError::Unreadable { path, reason } => {
            assert_eq!(path, PathBuf::from("/fake/index"));
            assert_eq!(reason, "currency read failed");
        }
        other => panic!("wrong error: {other:?}"),
    }
    assert_eq!(*reads.file_calls.borrow(), ["a.ts"]);
}

