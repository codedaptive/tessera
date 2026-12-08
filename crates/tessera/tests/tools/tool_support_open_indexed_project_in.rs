use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use ::graph::graph::reader::GraphReader;
use ::index::IndexOptions;
use ::store::location::database_path_in;
use ::tool_support::project::{open_indexed_project_in, with_indexed_project, IndexedProject};

pub(super) const NAME: &str = ".codegraph-alt";
static NEXT: AtomicUsize = AtomicUsize::new(0);

pub(super) struct Scratch(pub PathBuf);

impl Scratch {
    pub(super) fn new() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let path = root.join(format!(".opener-test-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir(&path).unwrap();
        Self(path.canonicalize().unwrap())
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

fn build(root: &Path, folder: Option<&str>, source: &str) {
    std::fs::write(root.join("sample.rs"), source).unwrap();
    let result = ::index::build_project_index(
        root, &database_path_in(root, folder),
        &IndexOptions { threads: 1, ..IndexOptions::default() },
        Duration::from_secs(5), &mut |_| {}, None,
    ).unwrap();
    assert!(result.success);
}

#[test]
fn zit_open_in_selects_index_and_its_search_sidecar() {
    let root = Scratch::new();
    build(&root.0, Some(NAME), "pub fn beta() {}\n");
    {
        let project = IndexedProject::open_in(&root.0, Some(NAME)).unwrap();
        assert_eq!(project.db_path(), root.0.join(".codegraph-alt/tessera.db"));
        let nodes = project.graph().nodes_by_name("beta");
        assert_eq!(nodes.len(), 1);
        let mut search = project.search().unwrap();
        let matches = search.as_mut().unwrap().phrase_matches(&["beta".into()], false).unwrap();
        assert_eq!(matches.ids, vec![nodes[0].id.clone()]);
    }
    build(&root.0, None, "pub fn alpha() {}\n");
    for (folder, present, absent, path) in [
        (None, "alpha", "beta", ".codegraph/tessera.db"),
        (Some(NAME), "beta", "alpha", ".codegraph-alt/tessera.db"),
    ] {
        let project = IndexedProject::open_in(&root.0, folder).unwrap();
        assert_eq!(project.db_path(), root.0.join(path));
        assert_eq!(project.graph().nodes_by_name(present).len(), 1, "{present}");
        assert!(project.graph().nodes_by_name(absent).is_empty(), "{absent}");
    }
}

#[test]
fn zit_open_indexed_project_in_returns_named_handle_or_refuses_missing_index() {
    let root = Scratch::new();
    build(&root.0, None, "pub fn alpha() {}\n");
    let Err(error) = open_indexed_project_in(&root.0, Some(NAME)) else {
        panic!("opened a missing named index");
    };
    assert!(error.starts_with("Could not open the CodeGraph database"), "{error}");
    build(&root.0, Some(NAME), "pub fn beta() {}\n");
    let handle = open_indexed_project_in(&root.0, Some(NAME)).unwrap();
    assert_eq!(with_indexed_project(handle.as_ref(), |p| p.graph().nodes_by_name("beta").len()), Some(1));
    assert_eq!(with_indexed_project(handle.as_ref(), |p| p.graph().nodes_by_name("alpha").len()), Some(0));
}
