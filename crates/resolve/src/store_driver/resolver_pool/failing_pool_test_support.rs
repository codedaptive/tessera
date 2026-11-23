use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::Scope;

use super::chunk_runner::ChunkRunner;
use super::pool_message::FromWorker;
use super::pool_worker::serve;
use super::store_chunk_runner::StoreChunkRunner;
use super::{ChunkOut, ResolverPool};
use crate::driver::ReferenceResolver;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::store_context::StoreContext;
use ::shared::UnresolvedReference;
use ::store::Store;

/// A store worker's runner that fails the `fail_at`-th chunk run across the pool (counted in `seen`) with
/// "injected failure", without resolving it.
struct FailingRunner<'r, 's> {
    store: StoreChunkRunner<'r, 's>,
    fail_at: usize,
    seen: Arc<AtomicUsize>,
}

impl ChunkRunner for FailingRunner<'_, '_> {
    fn run(
        &self,
        refs: &[UnresolvedReference],
        tick: &mut dyn FnMut(usize),
    ) -> Result<ChunkOut, String> {
        if self.seen.fetch_add(1, Ordering::SeqCst) + 1 == self.fail_at {
            return Err("injected failure".into());
        }
        self.store.run(refs, tick)
    }
    fn forget_supertypes(&self, ids: &[String]) {
        self.store.forget_supertypes(ids);
    }
}

pub(crate) fn start_failing<'scope, 'env>(
    scope: &'scope Scope<'scope, 'env>,
    db: &Path,
    root: &Path,
    workers: usize,
    fail_at: usize,
    seen: Arc<AtomicUsize>,
) -> Option<ResolverPool<'scope>> {
    let db = db.to_path_buf();
    let root = root.to_path_buf();
    ResolverPool::start_with(scope, workers, move |worker, inbox, outbox| {
        let store = Store::open_reader(&db).unwrap();
        let ctx = StoreContext::new(&store, &root);
        let imports = JsImportResolver::new();
        let resolver = ReferenceResolver::new(&ctx).with_imports(&imports);
        outbox.send(FromWorker::Ready { worker }).unwrap();
        let runner = FailingRunner {
            store: StoreChunkRunner {
                ctx: &ctx,
                resolver: &resolver,
            },
            fail_at,
            seen: Arc::clone(&seen),
        };
        serve(worker, &runner, inbox, &outbox);
    })
}
