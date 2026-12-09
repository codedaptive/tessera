//! What the CLI prints and returns for the builder's sync answer.

use super::print_sync_result;
use crate::index_support::IndexOptions;
use ::builder::SyncAnswer;
use ::cli_support::Glyphs;
use std::io::{self, Write};

/// Quiet: the exit status alone; otherwise the printed summary, or the failure it returns.
pub(super) fn report_sync_answer(
    answer: &SyncAnswer, options: &IndexOptions, g: &Glyphs, out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    if options.quiet { return Ok(i32::from(!answer.success)); }
    print_sync_result(answer, g, out, err)?;
    Ok(0)
}
