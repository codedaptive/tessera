//! Settling a root's record only while it is unchanged (fork 4fdda779 project-registry.ts:376-405, with
//! `sameRecord` at :362-365).

use super::{
    parse_record, record_lock_wait::LOCK_WAIT, record_path, remove_record_and_layer::remove_record_and_layer,
    with_record_lock, write_record::write_record, RecordSettlement, RegisteredProject, SettleOutcome,
};
use std::io;
use std::path::Path;

/// Settles `expected.root`'s record under its record lock, only while the record is still exactly `expected` (every
/// field). `expected.root` is used as the canonical root it already is, not canonicalized again, so the record of a
/// folder that is gone is still found. A record file that does not parse is `Changed`, no file is `Gone`, and a
/// record that differs is `Changed`; each is left as it is and `decide` is not run. Otherwise `decide` runs under the
/// same lock and its answer is applied: `Keep` is `Kept`; `UpdateCommonDir` writes the record with that common dir
/// and every other field kept, `Updated`; `Remove` removes the record and then its layer record, `Removed` (or
/// `Gone` when the record file had already gone). An error from `decide` is returned and the record stays.
pub fn settle_project_if_unchanged(
    state_dir: &Path,
    expected: &RegisteredProject,
    decide: impl FnOnce() -> io::Result<RecordSettlement>,
) -> io::Result<SettleOutcome> {
    let root = expected.root.as_str();
    with_record_lock(state_dir, root, LOCK_WAIT, || {
        let file = record_path(state_dir, root);
        let Some(current) = std::fs::read_to_string(&file).ok().and_then(|text| parse_record(&text, root)) else {
            return Ok(if file.exists() { SettleOutcome::Changed } else { SettleOutcome::Gone });
        };
        if current != *expected {
            return Ok(SettleOutcome::Changed);
        }
        match decide()? {
            RecordSettlement::Keep => Ok(SettleOutcome::Kept),
            RecordSettlement::UpdateCommonDir(dir) => {
                write_record(&file, &RegisteredProject { common_dir: Some(dir), ..current })?;
                Ok(SettleOutcome::Updated)
            }
            RecordSettlement::Remove => Ok(if remove_record_and_layer(state_dir, root)? {
                SettleOutcome::Removed
            } else {
                SettleOutcome::Gone
            }),
        }
    })
}
