//! Test-only wrappers around the real store runner: a pool of real store workers whose runner adds hooks (a failure,
//! a gate, a signal or a count) around every real chunk run and forget. A test fixture, so its pieces (the hooks,
//! the runner, the starters and the gate) stay in one file, as pool_test_support.rs keeps the pool's other fixtures.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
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

/// What a `FailingRunner` adds around the real runner; each hook is optional.
#[derive(Clone, Default)]
pub(crate) struct Hooks {
    /// Called with the worker number and the chunk before the real run; `Err(text)` fails the chunk with that text
    /// without resolving it. It may also block (a gate) or panic.
    pub(crate) before_run:
        Option<Arc<dyn Fn(usize, &[UnresolvedReference]) -> Result<(), String> + Send + Sync>>,
    /// Called with the worker number and the chunk once the real run has returned, before `serve` sends the reply.
    pub(crate) after_run: Option<Arc<dyn Fn(usize, &[UnresolvedReference]) + Send + Sync>>,
    /// Called with the worker number and the ids before the real forget; it may count or panic.
    pub(crate) before_forget: Option<Arc<dyn Fn(usize, &[String]) + Send + Sync>>,
    /// Called with the worker number once `serve` returns (the queue closed); not reached after a panic.
    pub(crate) after_serve: Option<Arc<dyn Fn(usize) + Send + Sync>>,
}

/// A store worker's runner that passes every chunk and forget to the real `StoreChunkRunner` and adds only `hooks`.
struct FailingRunner<'r, 's> {
    store: StoreChunkRunner<'r, 's>,
    worker: usize,
    hooks: Hooks,
}

impl ChunkRunner for FailingRunner<'_, '_> {
    fn run(
        &self,
        refs: &[UnresolvedReference],
        tick: &mut dyn FnMut(usize),
    ) -> Result<ChunkOut, String> {
        if let Some(before) = &self.hooks.before_run {
            before(self.worker, refs)?;
        }
        let out = self.store.run(refs, tick);
        if let Some(after) = &self.hooks.after_run {
            after(self.worker, refs);
        }
        out
    }
    fn forget_supertypes(&self, ids: &[String]) {
        if let Some(before) = &self.hooks.before_forget {
            before(self.worker, ids);
        }
        self.store.forget_supertypes(ids);
    }
}

/// A pool of `workers` real store workers over `db` and `root`, built as store_worker.rs builds them, each serving its
/// queue through a `FailingRunner` with a clone of `hooks`, then calling `after_serve`. Unlike store_worker, a reader
/// that cannot open panics here instead of sending `OpenFailed`: these tests need a store that opens.
pub(crate) fn start_hooked<'scope, 'env>(
    scope: &'scope Scope<'scope, 'env>,
    db: &Path,
    root: &Path,
    workers: usize,
    hooks: Hooks,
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
            worker,
            hooks: hooks.clone(),
        };
        serve(worker, &runner, inbox, &outbox);
        if let Some(after) = &hooks.after_serve {
            after(worker);
        }
    })
}

/// `start_hooked` with a runner that fails the `fail_at`-th chunk run across the pool (counted in `seen`) with
/// "injected failure", without resolving it.
pub(crate) fn start_failing<'scope, 'env>(
    scope: &'scope Scope<'scope, 'env>,
    db: &Path,
    root: &Path,
    workers: usize,
    fail_at: usize,
    seen: Arc<AtomicUsize>,
) -> Option<ResolverPool<'scope>> {
    let hooks = Hooks {
        before_run: Some(Arc::new(move |_, _| {
            if seen.fetch_add(1, Ordering::SeqCst) + 1 == fail_at {
                return Err("injected failure".into());
            }
            Ok(())
        })),
        ..Hooks::default()
    };
    start_hooked(scope, db, root, workers, hooks)
}

/// A gate: the chunk whose first reference is named `held` waits until a chunk whose first reference is named
/// `after` has run. Each `after` run releases one `held` run, so it holds across repeated batches. It keys on the
/// first reference's name because a runner sees no chunk index.
pub(crate) fn hold_until_done(held: &str, after: &str) -> Hooks {
    let (release, wait) = mpsc::channel::<()>();
    let wait = Arc::new(Mutex::new(wait));
    let held = held.to_owned();
    let after = after.to_owned();
    Hooks {
        before_run: Some(Arc::new(move |_, refs| {
            if refs[0].reference_name == held {
                wait.lock().unwrap().recv().unwrap();
            }
            Ok(())
        })),
        after_run: Some(Arc::new(move |_, refs| {
            if refs[0].reference_name == after {
                release.send(()).unwrap();
            }
        })),
        ..Hooks::default()
    }
}
