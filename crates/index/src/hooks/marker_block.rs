//! `marker_block`: the shell block written into each hook.

use super::marker_block_with::marker_block_with;
use ::shared::UNATTENDED_PROGRAM_NAME;

/// The hook block with its run-later lines naming `UNATTENDED_PROGRAM_NAME` (see `marker_block_with`).
pub(super) fn marker_block(root: &str) -> String {
    marker_block_with(root, UNATTENDED_PROGRAM_NAME)
}
