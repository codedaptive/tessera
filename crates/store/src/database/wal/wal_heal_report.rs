//! The observed outcome of one shared WAL heal.
//! Tested in `wal_heal_report_tests.rs`; the lengths a heal reports are tested in `heal_oversized_wal_tests.rs`.

/// File lengths around a heal; busy checkpoints may leave the WAL unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::store::database) struct WalHealReport {
    pub healed: bool,
    pub before_bytes: u64,
    pub after_bytes: u64,
}
