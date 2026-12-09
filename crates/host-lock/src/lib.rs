//! Host lock files, project writer locks and release outcomes.

pub mod control;
pub mod lockfile;
#[cfg(windows)]
pub mod owner_only;
pub mod writer;
