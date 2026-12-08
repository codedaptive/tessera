//! The tools this crate serves, one folder each: `orphans` (`codegraph_orphans`: its definition, its call's inputs,
//! its handler and the `Tool` that serves it), `references` (`codegraph_references`), `reachable`
//! (`codegraph_reachable`), `orphaned_by` (`codegraph_orphaned_by`) and `inline_check` (`codegraph_inline_check`).

pub mod inline_check;
pub mod orphaned_by;
pub mod orphans;
pub mod reachable;
pub mod references;
