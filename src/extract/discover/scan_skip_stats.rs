//! `ScanSkipStats`: caller-owned counts of visible files rejected by discovery.

use std::collections::HashMap;

/// Caller-owned counts of visible files rejected by `is_source_file`, after visibility and exclusion checks.
/// Keys use lowercase Node `path.extname` suffixes, including the leading dot: `.env` contributes nothing,
/// `.env.local` uses `.local`, and `notes.` uses `.`. Scans add to existing entries without resetting the map.
#[derive(Debug, Default)]
pub struct ScanSkipStats {
    pub unsupported_by_extension: HashMap<String, usize>,
}
