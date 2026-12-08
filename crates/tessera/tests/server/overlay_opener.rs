//! The machine server opens a registered overlay over its base for callers.

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::index::overlay::build_overlay;
use ::index::{index_repo, IndexOptions, NoSearchSink, INDEXED_AT_COMMIT_KEY};
use ::repo_state::{GitVcs, Revision};
use ::shared::{Edge, EdgeKind};
use ::store::{location::database_path, LayeredStore, Store, StoreBatch};
use serde_json::Value;

use crate::cli_server::Server;
use crate::fixture::{git, TempDir};
use crate::process_slot::process_slot;

#[test]
fn zit_registered_overlay_answers_callers_with_merged_rows() {
    let _slot = process_slot(false);
    let tree = TempDir::new("registered-overlay-opener");
    let base_root = tree.path.join("base");
    std::fs::create_dir_all(&base_root).unwrap();
    std::fs::write(base_root.join("base.ts"),
        "export function target() {}\nexport function baseCaller() { target(); }\n").unwrap();
    git(&base_root, &["init", "-q"]);
    std::fs::write(base_root.join(".git/info/exclude"), ".codegraph/\n").unwrap();
    git(&base_root, &["add", "."]);
    git(&base_root, &["commit", "-q", "-m", "base"]);

    let vcs = GitVcs::default();
    let options = IndexOptions { indexed_at: Some(1_000), threads: 1, files_per_batch: 1,
        git: Some(&vcs), ..IndexOptions::default() };
    let base = Store::open_writer(&database_path(&base_root)).unwrap();
    assert!(index_repo(&base_root, &base, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    let commit = base.metadata(INDEXED_AT_COMMIT_KEY).unwrap().unwrap();
    let overlay = tree.path.join("worktree");
    git(&base_root, &["worktree", "add", "-q", "--detach", overlay.to_str().unwrap(), "HEAD"]);
    std::fs::write(overlay.join("added.ts"),
        "import { target } from './base';\nexport function overlayCaller() { target(); }\n").unwrap();
    git(&overlay, &["add", "added.ts"]);
    git(&overlay, &["commit", "-q", "-m", "overlay"]);
    let state = tree.path.join("state");
    register_project_over(&state, &overlay, &RegisterOptions {
        base: Some(base_root.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay),
        ..RegisterOptions::default()
    }, &vcs).unwrap();
    let layer = LayeredStore::create(&database_path(&overlay),
        Box::new(Store::open_reader(base.path()).unwrap())).unwrap();
    let (layer, built) = build_overlay(layer, base.content_revision().unwrap(), &vcs, &overlay,
        &Revision(commit), &options, &mut |_| {}, None).unwrap();
    assert!(built.success, "{built:?}");

    // Overlay builds defer cross-file resolution, so seed this fixture's known call edge.
    let edge = Edge {
        source: layer.nodes_by_name("overlayCaller").unwrap()[0].id.clone(),
        target: layer.nodes_by_name("target").unwrap()[0].id.clone(),
        kind: EdgeKind::Calls, metadata: None, line: Some(2), column: None, provenance: None,
    };
    layer.write_batch(&StoreBatch { edges: &[edge], ..StoreBatch::default() }).unwrap();
    drop(layer);
    drop(base);

    let server = Server::new(state);
    let output = server.command(&overlay).args(["callers", "target", "-p", overlay.to_str().unwrap(), "--json"])
        .env("CODEGRAPH_NO_WATCH", "1").output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    let answer: Value = serde_json::from_slice(&output.stdout).unwrap();
    let callers = answer["callers"].as_array().unwrap();
    for expected in ["baseCaller", "overlayCaller"] {
        assert!(callers.iter().any(|caller| caller["name"] == expected), "missing {expected}: {answer}");
    }
}
