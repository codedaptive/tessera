//! Swift's mappings and hooks are stateless; each file gets its own walker context.

#[derive(Default)]
pub(crate) struct SwiftExtractor;
