//! The lines that delimit and label the sync hook's block in a hook file.

/// First line of the block.
pub(super) const MARKER_BEGIN: &str = "# >>> codegraph sync hook >>>";
/// Last line of the block.
pub(super) const MARKER_END: &str = "# <<< codegraph sync hook <<<";
/// Names the project root a block syncs. Blocks written by older installs have none.
pub(super) const ROOT_PREFIX: &str = "# codegraph-root: ";
