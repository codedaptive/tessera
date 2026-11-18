//! `ChunkRunner`: what a worker runs each message against.

use super::ChunkOut;
use ::shared::UnresolvedReference;

/// A worker's resolver: `StoreChunkRunner` in a pool, a fake in the unit tests of `serve`.
pub(crate) trait ChunkRunner {
    /// Resolves `refs` in input order, calling `tick(n)` as each `n` more are done; `Err` carries a store error's
    /// text.
    fn run(&self, refs: &[UnresolvedReference], tick: &mut dyn FnMut(usize)) -> Result<ChunkOut, String>;

    /// Drops the remembered supertype answers of `ids`.
    fn forget_supertypes(&self, ids: &[String]);
}
