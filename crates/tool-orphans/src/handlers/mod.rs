//! The tools this crate serves, one folder each: `orphans` (`orphans`: its definition, its call's inputs,
//! its handler and the `Tool` that serves it), `references` (`references`), `reachable`
//! (`reachable`), `orphaned_by` (`orphaned_by`) and `inline_check` (`inline_check`).

pub mod inline_check;
pub mod orphaned_by;
pub mod orphans;
pub mod reachable;
pub mod references;
