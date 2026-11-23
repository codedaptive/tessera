//! Fixtures the pool's tests share: a reference, a fake chunk output, inboxes on a queue, fake and in-memory worker
//! bodies, and helpers over a real temporary store. Test-only.

use super::chunk_queue::ChunkQueue;
use super::chunk_runner::ChunkRunner;
use super::pool_message::{FromWorker, ToWorker};
use super::pool_worker;
use super::resolve_chunk::resolve_chunk;
use super::worker_inbox::WorkerInbox;
use super::ChunkOut;
use crate::driver::ReferenceResolver;
use ::extract::extract_file;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{context_of, TempStore};
use ::resolve_base::types::UnresolvedRef;
use ::shared::{EdgeKind, FileRecord, Language, Node, ReferenceKind, UnresolvedReference};
use ::store::StoreBatch;
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::Arc;

pub(crate) fn reference(name: &str) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: "caller".into(),
        reference_name: name.into(),
        reference_kind: EdgeKind::Calls.into(),
        line: 1,
        column: 1,
        file_path: Some("a.rs".into()),
        language: Some(Language::Rust),
        candidates: None,
        row_id: None,
    }
}

pub(crate) fn output(refs: &[UnresolvedReference]) -> ChunkOut {
    let mut out = ChunkOut::default();
    out.unresolved = refs
        .iter()
        .map(|r| UnresolvedRef {
            from_node_id: r.from_node_id.clone(),
            reference_name: r.reference_name.clone(),
            reference_kind: r.reference_kind,
            line: r.line,
            column: r.column,
            file_path: "a.rs".into(),
            language: Language::Rust,
            candidates: None,
            row_id: None,
            name_tail: None,
        })
        .collect();
    out.stats.total = refs.len();
    out.stats.unresolved = refs.len();
    out.stats.by_method.insert("fake".into(), refs.len());
    out
}

/// Worker `worker`'s inbox on `queue`.
pub(super) fn inbox(queue: &Arc<ChunkQueue>, worker: usize) -> WorkerInbox {
    WorkerInbox {
        queue: Arc::clone(queue),
        worker,
    }
}

/// One chunk of one reference per name.
pub(super) fn chunks(names: &[&str]) -> Vec<Vec<UnresolvedReference>> {
    names.iter().map(|name| vec![reference(name)]).collect()
}

/// `inbox`'s next message in words: `chunk <batch>/<index> <names>`, `forget <ids>`, or `closed`.
pub(super) fn received(inbox: &WorkerInbox) -> String {
    match inbox.recv() {
        Ok(ToWorker::Chunk { batch, index, refs }) => {
            let names: Vec<_> = refs.iter().map(|r| r.reference_name.as_str()).collect();
            format!("chunk {batch}/{index} {}", names.join(","))
        }
        Ok(ToWorker::ForgetSupertypes(ids)) => format!("forget {}", ids.join(",")),
        Err(_) => "closed".into(),
    }
}

/// A worker body that answers each chunk with one `Tick` of 1 per reference, then `Done` with `output(refs)`.
pub(crate) fn ticking_worker(worker: usize, inbox: WorkerInbox, out: Sender<FromWorker>) {
    out.send(FromWorker::Ready { worker }).unwrap();
    while let Ok(message) = inbox.recv() {
        if let ToWorker::Chunk { batch, index, refs } = message {
            refs.iter().for_each(|_| {
                out.send(FromWorker::Tick {
                    worker,
                    batch,
                    resolved: 1,
                })
                .unwrap()
            });
            out.send(FromWorker::Done {
                batch,
                index,
                out: output(&refs),
            })
            .unwrap();
        }
    }
}

/// A worker body that answers each chunk with `Failed`.
pub(crate) fn failing_worker(worker: usize, inbox: WorkerInbox, out: Sender<FromWorker>) {
    out.send(FromWorker::Ready { worker }).unwrap();
    while let Ok(message) = inbox.recv() {
        if let ToWorker::Chunk { batch, index, .. } = message {
            let _ = out.send(FromWorker::Failed {
                worker,
                batch,
                index,
                reason: "broken".into(),
            });
        }
    }
}

/// `source` extracted at `path`: its nodes, and its references tagged with the path and language, the prerequisite
/// kinds (imports, extends, implements) left out so one `resolve_all` phase covers them all.
pub(super) fn fixture(
    path: &str,
    source: &str,
    language: Language,
) -> (Vec<Node>, Vec<UnresolvedReference>) {
    let mut found = extract_file(path, source, language).unwrap();
    for reference in &mut found.unresolved_references {
        reference.file_path = Some(path.into());
        reference.language = Some(language);
    }
    found.unresolved_references.retain(|r| {
        !matches!(
            r.reference_kind,
            ReferenceKind::Edge(EdgeKind::Imports | EdgeKind::Extends | EdgeKind::Implements)
        )
    });
    (found.nodes, found.unresolved_references)
}

/// Runs chunks with `resolve_chunk` over a resolver on an in-memory context.
struct MemoryRunner<'a> {
    resolver: &'a ReferenceResolver<'a>,
}

impl ChunkRunner for MemoryRunner<'_> {
    fn run(
        &self,
        refs: &[UnresolvedReference],
        tick: &mut dyn FnMut(usize),
    ) -> Result<ChunkOut, String> {
        Ok(resolve_chunk(self.resolver, refs, tick))
    }
    fn forget_supertypes(&self, _ids: &[String]) {}
}

/// A worker body that serves the pool (`pool_worker::serve`) with a `MemoryRunner` over `nodes`, its own context and
/// resolver per worker, as a store worker has its own reader.
pub(super) fn memory_worker(
    nodes: Vec<Node>,
) -> impl Fn(usize, WorkerInbox, Sender<FromWorker>) + Clone + Send + Sync {
    move |worker, inbox, out| {
        let ctx = context_of(nodes.clone());
        let imports = JsImportResolver::new();
        let resolver = ReferenceResolver::new(&ctx).with_imports(&imports);
        out.send(FromWorker::Ready { worker }).unwrap();
        pool_worker::serve(
            worker,
            &MemoryRunner {
                resolver: &resolver,
            },
            inbox,
            &out,
        );
    }
}

pub(super) fn db(t: &TempStore) -> PathBuf {
    t.root().parent().unwrap().join("index/tessera.db")
}

pub(super) fn write_file(t: &TempStore, path: &str, content: &str, language: Language) {
    t.write(path, content);
    let mut found = extract_file(path, content, language).unwrap();
    for r in &mut found.unresolved_references {
        r.file_path = Some(path.into());
        r.language = Some(language);
    }
    let file = FileRecord {
        path: path.into(),
        content_hash: "h".into(),
        language,
        size: content.len() as u64,
        modified_at: 0,
        indexed_at: 0,
        node_count: found.nodes.len() as u32,
        errors: None,
        generated: None,
    };
    t.store
        .write_batch(&StoreBatch {
            nodes: &found.nodes,
            edges: &found.edges,
            references: &found.unresolved_references,
            files: &[file],
        })
        .unwrap();
}

pub(super) fn non_prerequisites(t: &TempStore) -> Vec<UnresolvedReference> {
    t.store
        .pending_references_after(0, 1000, None)
        .unwrap()
        .into_iter()
        .filter(|r| {
            !matches!(
                r.reference_kind,
                ReferenceKind::Edge(EdgeKind::Imports | EdgeKind::Extends | EdgeKind::Implements)
            )
        })
        .collect()
}
