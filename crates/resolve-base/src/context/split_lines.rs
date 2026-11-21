//! `split_lines`: a file's text as its lines.

use std::sync::Arc;

/// `text` split at `\n`, one trailing `\r` dropped from each line: the split every `read_lines` makes.
pub(crate) fn split_lines(text: &str) -> Arc<[String]> {
    text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect()
}
