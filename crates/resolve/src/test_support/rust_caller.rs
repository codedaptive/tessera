//! `RustCaller`: the Rust scope tests' crate, built by `RustCaller::new`.

use ::resolve_base::context::MemoryContext;

/// The crate `app`: `util` (`take`, a private `private_helper`, `other`), `models` (`enum Mode { Fast, Slow }` and an
/// `other` of its own), and a caller exercising local names, imports, paths and standard-library inheritance.
pub(crate) struct RustCaller {
    pub ctx: MemoryContext,
}
