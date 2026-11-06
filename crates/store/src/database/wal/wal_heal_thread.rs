//! Ownership of a writer open's optional background heal.
//! Tested in `wal_heal_thread_tests.rs`; each method is tested in its own `wal_heal_thread_*_tests.rs` sibling.

use std::thread::JoinHandle;

use super::wal_heal_report::WalHealReport;

/// A writer's heal worker, joined explicitly or on drop so maintenance never outlives its store.
pub(in crate::store::database) struct WalHealThread {
    pub(super) thread: Option<JoinHandle<WalHealReport>>,
}
