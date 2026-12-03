use std::path::Path;
use crate::handlers::orphans::OrphansArgs;
use crate::orphans::{run_orphans, OrphansIo, SearchHits};
use std::cell::RefCell;
use tool_support::queries_shared::ChangedFile;
use vcs::Revision;
use super::fake_file_reads_tests::FakeFileReads;
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{node, FakeStore};
use super::fake_vcs_tests::FakeVcs;
use super::orphans_completeness_tests::{record, Files};
use vcs::{ChangedPath, ChangeKind, Changes};

struct BorrowedIo<'a>(&'a FakeIo);

impl OrphansIo for BorrowedIo<'_> {
    fn pre_image(&self, file: &ChangedFile) -> Option<String> { self.0.pre_image(file) }
    fn source(&self, path: &str) -> Option<String> { self.0.source(path) }
    fn search(&self, pattern: &str, max_hits: usize) -> Result<SearchHits, String> { self.0.search(pattern, max_hits) }
}

fn run(vcs: &FakeVcs, store: &FakeStore, io: &FakeIo, base: Option<&str>, format: Option<&str>) -> String {
    run_orphans(vcs, store, &FakeFileReads, &|_| Box::new(BorrowedIo(io)), Path::new("/fixture"), &OrphansArgs { base: base.map(str::to_string), format: format.map(str::to_string) }).unwrap()
}

#[test]
fn run_orphans_calls_factory_once_with_trimmed_merge_base() {
    let revisions = RefCell::new(Vec::new());
    let vcs = FakeVcs { ancestor: Some(" 0123456789abcdef\n".into()), ..Default::default() };
    let io = FakeIo::default();
    let result = run_orphans(&vcs, &FakeStore::default(), &FakeFileReads, &|revision: &Revision| {
        revisions.borrow_mut().push(revision.0.clone());
        Box::new(BorrowedIo(&io))
    }, Path::new("/fixture"), &OrphansArgs { base: Some("base".into()), format: None }).unwrap();
    assert!(result.starts_with("orphans — base...HEAD (merge base 0123456)"));
    assert_eq!(*revisions.borrow(), ["0123456789abcdef"]);
}

#[test]
fn run_orphans_does_not_call_factory_on_guidance_failures() {
    let cases = [
        (FakeVcs::default(), None),
        (FakeVcs { exists: false, ..Default::default() }, Some("base")),
        (FakeVcs { ancestor: None, ..Default::default() }, Some("base")),
        (FakeVcs { changes: None, ..Default::default() }, Some("base")),
        (FakeVcs { changes: Some(Changes { paths: vec![ChangedPath { path: "a.ts".into(), kind: ChangeKind::Changed }], patch: None }), ..Default::default() }, Some("base")),
    ];
    for (vcs, base) in cases {
        let calls = RefCell::new(Vec::new());
        let io = FakeIo::default();
        let result = run_orphans(&vcs, &FakeStore::default(), &FakeFileReads, &|revision: &Revision| {
            calls.borrow_mut().push(revision.0.clone());
            Box::new(BorrowedIo(&io))
        }, Path::new("/fixture"), &OrphansArgs { base: base.map(str::to_string), format: None }).unwrap();
        assert!(result.starts_with('✗'), "{result}");
        assert!(calls.borrow().is_empty());
    }
}

#[test]
fn missing_base_precedes_invalid_format_and_unknown_ref() {
    let vcs = FakeVcs { exists: false, ..Default::default() };
    assert_eq!(run(&vcs, &FakeStore::default(), &FakeIo::default(), None, Some("xml")), "✗ --base <ref> is required: orphans lists the symbols added since the merge base of that ref and HEAD");
}

#[test]
fn invalid_format_precedes_unknown_ref() {
    let vcs = FakeVcs { exists: false, ..Default::default() };
    assert_eq!(run(&vcs, &FakeStore::default(), &FakeIo::default(), Some("bad"), Some("xml")), "✗ format must be text or json, got \"xml\"");
}

#[test]
fn unknown_ref_precedes_missing_merge_base() {
    let vcs = FakeVcs { exists: false, ancestor: None, ..Default::default() };
    assert_eq!(run(&vcs, &FakeStore::default(), &FakeIo::default(), Some("bad"), None), "✗ base ref \"bad\" is not in this checkout.\n  In CI, fetch enough history for the merge base: actions/checkout with `fetch-depth: 0`.");
}

#[test]
fn missing_merge_base_precedes_unreadable_diff() {
    let vcs = FakeVcs { ancestor: None, changes: None, ..Default::default() };
    assert_eq!(run(&vcs, &FakeStore::default(), &FakeIo::default(), Some("base"), None), "✗ \"base\" and HEAD have no merge base in /fixture");
}

#[test]
fn unreadable_diff_is_guidance() {
    let vcs = FakeVcs { changes: None, ..Default::default() };
    assert_eq!(run(&vcs, &FakeStore::default(), &FakeIo::default(), Some("base"), None), "✗ could not read a diff in /fixture — is this a git repository?");
}

#[test]
fn unread_ranges_in_modified_and_renamed_files_are_refused() {
    for kind in [ChangeKind::Changed, ChangeKind::Renamed { from: "old.ts".into() }] {
        let vcs = FakeVcs { changes: Some(Changes { paths: vec![ChangedPath { path: "a.ts".into(), kind }], patch: None }), ..Default::default() };
        assert_eq!(run(&vcs, &FakeStore::default(), &FakeIo::default(), Some("base"), None), "✗ git could not read the changed lines of the diff (a very large diff can exceed the buffer the read allows), so no added symbol was checked; narrow the diff and run again");
    }
}

#[test]
fn output_format_is_selected_and_json_ends_with_newline() {
    let vcs = FakeVcs::default(); let store = FakeStore::default(); let io = FakeIo::default();
    let text = run(&vcs, &store, &io, Some("base"), None);
    assert_eq!(text, "orphans — base...HEAD (merge base 0123456)\n\nsymbols with no callers found (0)\n\nsymbols with no callers found unless the guess is right (0)\n\nexcluded: test 0, implementation 0, constructor 0, entry 0\nadded symbols: 0\nchecked: functions, methods and types; variables, constants and fields are not (their reads are under-edged)\nComplete.\n");
    let json = run(&vcs, &store, &io, Some("base"), Some("json"));
    assert_eq!(json, "{\n  \"basis\": \"base...HEAD\",\n  \"mergeBase\": \"0123456789abcdef\",\n  \"added\": 0,\n  \"orphans\": [],\n  \"guessed\": [],\n  \"excluded\": {\n    \"test\": 0,\n    \"implementation\": 0,\n    \"constructor\": 0,\n    \"entry\": 0\n  },\n  \"preImageUnread\": 0,\n  \"searchUnread\": 0,\n  \"completeness\": {\n    \"complete\": true,\n    \"reasons\": []\n  }\n}\n");
}

#[test]
fn search_error_becomes_guidance() {
    let vcs = FakeVcs { changes: Some(Changes { paths: vec![ChangedPath { path: "a.ts".into(), kind: ChangeKind::Added }], patch: Some(String::new()) }), ..Default::default() };
    let store = FakeStore { nodes: vec![node("a", "alpha", "function", "a.ts", 1, 1, "typescript")], ..Default::default() };
    let io = FakeIo::default(); io.answers.borrow_mut().push_back(Err("ripgrep unavailable".into()));
    assert_eq!(run(&vcs, &store, &io, Some("base"), None), "✗ ripgrep unavailable");
}

#[test]
fn incomplete_search_becomes_guidance() {
    let vcs = FakeVcs { changes: Some(Changes { paths: vec![ChangedPath { path: "a.ts".into(), kind: ChangeKind::Added }], patch: Some(String::new()) }), ..Default::default() };
    let store = FakeStore { nodes: vec![node("a", "alpha", "function", "a.ts", 1, 1, "typescript")], ..Default::default() };
    let io = FakeIo::default();
    for _ in 0..2 { io.answers.borrow_mut().push_back(Ok(SearchHits { hits: vec![], truncated: true, unread: 0 })); }
    assert_eq!(run(&vcs, &store, &io, Some("base"), None), "✗ the text-mention search for \"alpha\" dropped hits past its cap and kept none outside the symbol's own span (a file changed during the run?); orphans will not call it orphaned without that check — run it again");
}

#[test]
fn run_orphans_judges_completeness_from_the_file_reads() {
    let vcs = FakeVcs::default(); let io = FakeIo::default();
    let files = Files(vec![record("a.rs", true), record("b.rs", true)]);
    let answer = |format: &str| run_orphans(&vcs, &FakeStore::default(), &files, &|_| Box::new(BorrowedIo(&io)), Path::new("/fixture"), &OrphansArgs { base: Some("base".into()), format: Some(format.into()) }).unwrap();
    assert!(answer("text").ends_with("under-edged)\nMay be missing edges: 2 files failed to parse\n"), "{}", answer("text"));
    let json: serde_json::Value = serde_json::from_str(&answer("json")).unwrap();
    assert_eq!(json["completeness"], serde_json::json!({"complete": false, "reasons": [{"kind": "not-indexed", "detail": "2 files failed to parse"}]}));
}
