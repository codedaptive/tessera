//! Resolution in a cold build and in a sync, over the store: a small Swift and TypeScript repository is cold-built,
//! its calls and type references read back as edges by name, only the failures left as (parked) references; one
//! file is edited and synced, and the store equals a cold build of the final tree, edges included; a cold build
//! reports its resolution after each batch.

use std::path::Path;

use tessera::shared::{EdgeKind, Language, ReferenceKind};
use tessera::store::Store;
use tessera::sync::{index_repo, sync_repo, IndexOptions, IndexPhase, IndexProgress, NoSearchSink, ResolutionOutcome};

use crate::support::{temp_tree, write};

const SWIFT: &str = "class Repo {\n    func save() {}\n}\n\nfunc persist() {}\n\n\
func load(repo: Repo) {\n    persist()\n    vanish()\n}\n";
const UTIL: &str = "export function helper(): number {\n  return 1;\n}\n\nexport class Widget {}\n";
const APP: &str = "import { helper, Widget } from './util';\n\n\
export function render(w: Widget): number {\n  ghost();\n  return helper();\n}\n";

fn repository(root: &Path) {
    write(root, "Sources/App/Repo.swift", SWIFT);
    write(root, "web/util.ts", UTIL);
    write(root, "web/app.ts", APP);
}

fn options() -> IndexOptions<'static> {
    IndexOptions { indexed_at: Some(1_000), threads: 2, resolve_batch: 2, ..IndexOptions::default() }
}

fn build(root: &Path, db: &Path) -> Store {
    let store = Store::open_writer(db).unwrap();
    let result = index_repo(root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success && matches!(result.resolution, ResolutionOutcome::Ran(_)), "{result:?}");
    store
}

/// The id of the one node called `name`.
fn id(store: &Store, name: &str) -> String {
    let nodes = store.nodes_by_name(name).unwrap();
    assert_eq!(nodes.len(), 1, "{name}: {nodes:?}");
    nodes[0].id.clone()
}

/// The names of the targets of `from`'s edges of `kind`, sorted.
fn targets(store: &Store, from: &str, kind: EdgeKind) -> Vec<String> {
    let edges = store.edges_out(&id(store, from), &[kind]).unwrap();
    let mut names: Vec<String> =
        edges.iter().map(|e| store.node_by_id(&e.target).unwrap().unwrap().name).collect();
    names.sort();
    names
}

/// The names of the nodes with an edge of `kind` into `to` (its callers, for `calls`), sorted.
fn sources(store: &Store, to: &str, kind: EdgeKind) -> Vec<String> {
    let edges = store.edges_in(&id(store, to), &[kind]).unwrap();
    let mut names: Vec<String> =
        edges.iter().map(|e| store.node_by_id(&e.source).unwrap().unwrap().name).collect();
    names.sort();
    names
}

/// Every file record, node and edge, and every reference row left, as sorted lines.
fn snapshot(store: &Store) -> Vec<String> {
    let mut rows = Vec::new();
    for file in store.all_files().unwrap() {
        rows.push(format!("{file:?}"));
        let nodes = store.nodes_by_file(&file.path).unwrap();
        let ids: Vec<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
        rows.extend(store.edges_out_of(&ids, &[]).unwrap().iter().map(|e| format!("{e:?}")));
        for node in &nodes {
            let calls = store.references_from(&node.id, &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap();
            rows.extend(calls.iter().map(|r| format!("{} {} {:?} {:?}", r.from_node_id, r.reference_name, r.file_path, r.language)));
        }
        rows.extend(nodes.iter().map(|n| format!("{n:?}")));
    }
    rows.sort();
    rows
}

/// The calls left as reference rows from `from`: with nothing pending, the parked failures.
fn parked_calls(store: &Store, from: &str) -> Vec<(String, Option<String>, Option<Language>)> {
    let rows = store.references_from(&id(store, from), &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap();
    rows.into_iter().map(|r| (r.reference_name, r.file_path, r.language)).collect()
}

#[test]
fn a_cold_build_resolves_calls_and_type_references_and_parks_only_the_failures() {
    let tree = temp_tree("index-resolution");
    let root = tree.root.join("repo");
    repository(&root);
    let store = build(&root, &tree.root.join("index.db"));

    assert_eq!(targets(&store, "load", EdgeKind::Calls), ["persist"]);
    assert_eq!(sources(&store, "persist", EdgeKind::Calls), ["load"]);
    assert_eq!(targets(&store, "render", EdgeKind::Calls), ["helper"], "through the import");
    assert_eq!(sources(&store, "helper", EdgeKind::Calls), ["render"]);
    assert_eq!(targets(&store, "render", EdgeKind::References), ["Widget"], "the parameter's type");
    assert_eq!(store.counts().unwrap().pending_references, 0);
    let swift = Some("Sources/App/Repo.swift".to_string());
    assert_eq!(parked_calls(&store, "load"), [("vanish".to_string(), swift, Some(Language::Swift))]);
    let ts = Some("web/app.ts".to_string());
    assert_eq!(parked_calls(&store, "render"), [("ghost".to_string(), ts, Some(Language::Typescript))]);
}

#[test]
fn an_edit_one_file_sync_stores_what_a_cold_build_of_the_final_tree_does() {
    let tree = temp_tree("index-resolution-sync");
    let root = tree.root.join("repo");
    repository(&root);
    let store = build(&root, &tree.root.join("index.db"));
    // `render` moves down two lines and calls `helper` twice; `ghost` stays a failure.
    write(&root, "web/app.ts", &format!("// edited\n\n{}", APP.replace("return helper();", "helper();\n  return helper();")));
    let result = sync_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(result.modified, ["web/app.ts"]);
    let ResolutionOutcome::Ran(run) = &result.extraction.resolution else {
        panic!("{:?}", result.extraction.resolution)
    };
    assert_eq!(run.counts.pending_references, 0, "{run:?}");

    let cold = build(&root, &tree.root.join("cold.db"));
    assert_eq!(snapshot(&store), snapshot(&cold));
    assert_eq!(store.counts().unwrap(), cold.counts().unwrap());
    assert_eq!(targets(&store, "render", EdgeKind::Calls), ["helper", "helper"]);
    assert_eq!(targets(&store, "load", EdgeKind::Calls), ["persist"]);
}

#[test]
fn a_cold_build_reports_its_resolution_batch_by_batch() {
    let tree = temp_tree("index-resolution-progress");
    let root = tree.root.join("repo");
    repository(&root);
    let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
    let mut resolving = Vec::new();
    let mut progress = |p: &IndexProgress| {
        if p.phase == IndexPhase::Resolving {
            resolving.push((p.current, p.total));
        }
    };
    let result = index_repo(&root, &store, &options(), &mut NoSearchSink, &mut progress, None).unwrap();
    let ResolutionOutcome::Ran(run) = &result.resolution else {
        panic!("{:?}", result.resolution)
    };
    // `resolve_batch` 2: one report before the run, then one after each batch, more than the start and the end.
    assert!(resolving.len() > 2, "{resolving:?}");
    assert_eq!(resolving.first(), Some(&(0, result.references_stored)));
    assert_eq!(resolving.last().map(|r| r.0), Some(run.stats.total));
    assert!(resolving.windows(2).all(|w| w[0].0 < w[1].0), "the count only grows: {resolving:?}");
    assert!(resolving.iter().all(|r| r.1 == result.references_stored));
}
