//! The cold build end to end: a small repository in many languages, built into a store and read back through it.

use std::sync::atomic::AtomicBool;

use tessera::resolve::context::MemoryContext;
use tessera::shared::{EdgeKind, Language, NodeKind};
use tessera::store::Store;
use tessera::sync::{index_repo, resolve_pending, IndexOptions, NoSearchSink, ResolutionOutcome};

use crate::support::{temp_tree, write};

const MAPPER: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<mapper namespace=\"com.acme.UserMapper\">\n  <select id=\"findUser\">select * from users</select>\n</mapper>\n";

/// Rust (two files, a call across them, and one the kernel defers), Swift, TypeScript, yaml, a MyBatis mapper and a
/// Solidity file, which no extractor serves yet.
fn repository(root: &std::path::Path) {
    write(root, "src/greet.rs", "pub fn greet() {\n    helper();\n}\n");
    write(root, "src/helper.rs", "pub fn helper() {}\n");
    write(root, "src/broken.rs", "fn broken( {\n");
    write(
        root,
        "Sources/App/Model.swift",
        "class Model {\n    func load() {}\n}\n",
    );
    write(
        root,
        "web/app.ts",
        "export function render(): void {}\nexport class Widget {}\n",
    );
    write(root, "config/settings.yaml", "server:\n  port: 8080\n");
    write(root, "res/UserMapper.xml", MAPPER);
    write(root, "contracts/Token.sol", "contract Token {\n    function mint() public {}\n}\n");
}

#[test]
fn a_multi_language_repository_reads_back_through_the_store() {
    let tree = temp_tree("index-pipeline");
    let root = tree.root.join("repo");
    repository(&root);
    let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
    let options = IndexOptions {
        threads: 3,
        indexed_at: Some(1_000),
        ..IndexOptions::default()
    };
    let never = AtomicBool::new(false);
    let result = index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, Some(&never)).unwrap();

    assert!(result.success, "{result:?}");
    assert_eq!(result.files_discovered, 8);
    assert_eq!(
        (result.files_indexed, result.files_unsupported, result.files_errored),
        (6, 1, 1)
    );
    assert!(matches!(result.resolution, ResolutionOutcome::NotRun { .. }));
    let counts = store.counts().unwrap();
    assert_eq!(counts.files, 8);
    assert_eq!(
        (counts.nodes, counts.edges),
        (result.nodes_created, result.edges_created)
    );
    assert!(
        counts.pending_references >= 1,
        "the call to helper waits for resolution"
    );

    let files = store.all_files().unwrap();
    let languages: Vec<(&str, Language)> = files.iter().map(|f| (f.path.as_str(), f.language)).collect();
    for expected in [
        ("src/greet.rs", Language::Rust),
        ("Sources/App/Model.swift", Language::Swift),
        ("web/app.ts", Language::Typescript),
        ("config/settings.yaml", Language::Yaml),
        ("res/UserMapper.xml", Language::Xml),
        ("contracts/Token.sol", Language::Solidity),
    ] {
        assert!(languages.contains(&expected), "{expected:?} in {languages:?}");
    }
    let record = |path: &str| store.file_by_path(path).unwrap().unwrap();
    let code = |path: &str| record(path).errors.unwrap()[0].code.clone();
    assert_eq!(code("contracts/Token.sol").as_deref(), Some("no_extractor"));
    assert_eq!(code("src/broken.rs").as_deref(), Some("kernel_defer"));
    assert_eq!(
        (record("src/broken.rs").node_count, record("contracts/Token.sol").node_count),
        (0, 0)
    );
    assert!(files.iter().all(|f| f.indexed_at == 1_000));

    let render = store.nodes_by_name("render").unwrap();
    assert_eq!(render.len(), 1);
    assert_eq!(
        (render[0].kind, render[0].language),
        (NodeKind::Function, Language::Typescript)
    );
    assert_eq!(store.nodes_by_name("Model").unwrap()[0].language, Language::Swift);
    assert!(!store.nodes_by_file("res/UserMapper.xml").unwrap().is_empty());
    let into_render = store.edges_in(&render[0].id, &[EdgeKind::Contains]).unwrap();
    assert_eq!(into_render.len(), 1);
    let file_node = store.node_by_id(&into_render[0].source).unwrap().unwrap();
    assert_eq!(
        (file_node.kind, file_node.file_path.as_str()),
        (NodeKind::File, "web/app.ts")
    );
    let out_of_file = store.edges_out(&file_node.id, &[EdgeKind::Contains]).unwrap();
    assert!(out_of_file.iter().any(|e| e.target == render[0].id));
}

#[test]
fn resolution_over_the_built_store_links_the_call_across_files() {
    let tree = temp_tree("index-pipeline-resolve");
    let root = tree.root.join("repo");
    repository(&root);
    let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
    index_repo(&root, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();

    // Stands in for the store-backed context the resolve lane is building: the same nodes and files, in memory.
    let mut ctx = MemoryContext::default();
    for file in store.all_files().unwrap() {
        for node in store.nodes_by_file(&file.path).unwrap() {
            ctx.add_node(node);
        }
        ctx.add_file(&file.path, &std::fs::read_to_string(root.join(&file.path)).unwrap());
    }
    let outcome = resolve_pending(&store, &ctx, None, 100, &mut |_| {}).unwrap();
    let ResolutionOutcome::Ran { resolved, .. } = outcome else {
        panic!("{outcome:?}")
    };
    assert!(resolved >= 1, "{outcome:?}");
    let greet = &store.nodes_by_name("greet").unwrap()[0];
    let helper = &store.nodes_by_name("helper").unwrap()[0];
    let calls = store.edges_out(&greet.id, &[EdgeKind::Calls]).unwrap();
    assert!(calls.iter().any(|e| e.target == helper.id), "{calls:?}");
    assert!(store
        .edges_in(&helper.id, &[EdgeKind::Calls])
        .unwrap()
        .iter()
        .any(|e| e.source == greet.id));
}
