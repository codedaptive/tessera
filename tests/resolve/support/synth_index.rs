//! A project indexed into a real store in a temp folder, kept open for callback-edge synthesis: the store-keeping
//! variant of `store_index`. Files are written under a root, each file's extraction is written as one batch, the
//! pending references are resolved by `resolve_store_references` over a `StoreContext`, and the temp folder, the
//! `Store` and the root stay alive so a test can run one synthesis pass (`run`, over `graph` and `ctx`) or the whole
//! store entry (`synthesize`) and read the synthesized edges back through public `Store` reads (`synthesized`).

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use tessera::extract::{detect_language, extract_file};
use tessera::resolve::context::ResolutionContext;
use tessera::resolve::import_resolver::JsImportResolver;
use tessera::resolve::store_context::StoreContext;
use tessera::resolve::store_driver::resolve_store_references;
use tessera::resolve::synthesis::{synthesize_store, StoreSynthesisGraph, SynthesisGraph};
use tessera::shared::{Edge, EdgeKind, FileRecord, Node, NodeKind};
use tessera::store::{Store, StoreBatch};

/// One synthesis pass, as `tessera::resolve::synthesis::SynthPass::run` holds it.
pub type PassFn = fn(&dyn SynthesisGraph, &dyn ResolutionContext) -> Vec<Edge>;

/// A temp folder holding `root/` and `index/tessera.db`, removed on drop.
struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn temp_dir() -> TempDir {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("tessera-synth-it-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("root")).expect("create the root");
    TempDir(dir)
}

fn record(path: &str, content: &str, extraction: &tessera::shared::ExtractionResult) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: format!("{:x}", content.len()),
        language: detect_language(path, Some(content), None, None),
        size: content.len() as u64,
        modified_at: 0,
        indexed_at: 0,
        node_count: extraction.nodes.len() as u32,
        errors: None,
        generated: None,
    }
}

/// An indexed, resolved project. Fields drop in order: the store closes before the temp folder is removed.
pub struct SynthIndex {
    store: Store,
    root: PathBuf,
    _dir: TempDir,
}

/// The edge's metadata as JSON text: key order and values at once (serde_json keeps insertion order here).
pub fn metadata_json(edge: &Edge) -> String {
    serde_json::to_string(edge.metadata.as_ref().expect("synthesized metadata"))
        .expect("metadata as JSON")
}

impl SynthIndex {
    /// Indexes `files` into a fresh store and resolves it, with a `JsImportResolver` asked first when `with_imports`.
    pub fn new(files: &[(&str, &str)], with_imports: bool) -> Self {
        let dir = temp_dir();
        let root = dir.0.join("root");
        let store =
            Store::open_writer(&dir.0.join("index").join("tessera.db")).expect("open the store");
        for (path, content) in files {
            let full = root.join(path);
            std::fs::create_dir_all(full.parent().expect("a parent")).expect("create folders");
            std::fs::write(&full, content).expect("write the file");
            let language = detect_language(path, Some(content), None, None);
            let mut found = extract_file(path, content, language)
                .unwrap_or_else(|e| panic!("extracting {path}: {e:?}"));
            // As `store_index` (the fork's builder, `extraction/index.ts`): each reference is stored with its file and
            // language.
            for r in &mut found.unresolved_references {
                r.file_path.get_or_insert_with(|| path.to_string());
                r.language.get_or_insert(language);
            }
            let files = [record(path, content, &found)];
            store
                .write_batch(&StoreBatch {
                    nodes: &found.nodes,
                    edges: &found.edges,
                    references: &found.unresolved_references,
                    files: &files,
                })
                .expect("write the file's batch");
        }
        let index = SynthIndex {
            store,
            root,
            _dir: dir,
        };
        let imports = JsImportResolver::new();
        let imports: Option<&dyn tessera::resolve::driver::ImportStrategy> =
            with_imports.then_some(&imports as _);
        resolve_store_references(&index.store, &index.ctx(), imports, 1000).expect("resolve");
        index
    }

    pub fn store(&self) -> &Store {
        &self.store
    }

    /// A fresh `StoreContext` over the store and the root.
    pub fn ctx(&self) -> StoreContext<'_> {
        StoreContext::new(&self.store, self.root.clone())
    }

    /// The synthesis graph over the store.
    pub fn graph(&self) -> StoreSynthesisGraph<'_> {
        StoreSynthesisGraph::new(&self.store)
    }

    /// One pass over this index's graph and a fresh context, nothing written.
    pub fn run(&self, pass: PassFn) -> Vec<Edge> {
        pass(&self.graph(), &self.ctx())
    }

    /// `synthesize_store` over the store: the count it returns.
    pub fn synthesize(&self) -> usize {
        synthesize_store(&self.store, &self.ctx()).expect("synthesize the store")
    }

    /// Every stored edge whose metadata has `synthesizedBy`, in node order (kind, then the store's file, line, id
    /// order) and each node's outgoing-edge order.
    pub fn synthesized(&self) -> Vec<Edge> {
        let mut out = Vec::new();
        for kind in NodeKind::ALL {
            for n in self.store.nodes_by_kind(*kind).expect("read nodes") {
                let edges = self.store.edges_out(&n.id, &[]).expect("read edges");
                out.extend(edges.into_iter().filter(|e| {
                    e.metadata
                        .as_ref()
                        .is_some_and(|m| m.contains_key("synthesizedBy"))
                }));
            }
        }
        out
    }

    /// The stored `calls` edges out of `id`.
    pub fn calls_out(&self, id: &str) -> Vec<Edge> {
        self.store
            .edges_out(id, &[EdgeKind::Calls])
            .expect("read edges")
    }

    /// The one node with this qualified name and kind.
    pub fn node(&self, qualified: &str, kind: NodeKind) -> Node {
        let found: Vec<Node> = self
            .store
            .nodes_by_qualified_name(qualified)
            .expect("read nodes")
            .into_iter()
            .filter(|n| n.kind == kind)
            .collect();
        assert_eq!(found.len(), 1, "one {kind} {qualified}: {found:?}");
        found.into_iter().next().expect("the node")
    }

    /// The nodes named `name` in `file` that are not files or imports, by start line.
    pub fn nodes_named(&self, name: &str, file: &str) -> Vec<Node> {
        let mut found: Vec<Node> = self
            .store
            .nodes_by_name(name)
            .expect("read nodes")
            .into_iter()
            .filter(|n| n.file_path == file && !matches!(n.kind, NodeKind::File | NodeKind::Import))
            .collect();
        found.sort_by_key(|n| n.start_line);
        found
    }

    /// `file:line` of the node `id`, or `?id` when it is not stored.
    pub fn at(&self, id: &str) -> String {
        match self.store.node_by_id(id).expect("read a node") {
            Some(n) => format!("{}:{}", n.file_path, n.start_line),
            None => format!("?{id}"),
        }
    }

    /// Each edge as `(source at, target at)`.
    pub fn pairs(&self, edges: &[Edge]) -> Vec<(String, String)> {
        edges
            .iter()
            .map(|e| (self.at(&e.source), self.at(&e.target)))
            .collect()
    }
}
