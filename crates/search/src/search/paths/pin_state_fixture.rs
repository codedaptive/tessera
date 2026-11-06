//! A `PinState` as `extract_query_paths` starts one, for the unit tests of the passes and helpers. Test-only.

use std::collections::{HashMap, HashSet};

use super::lower_path_index::LowerPathIndex;
use super::pin_state::PinState;

/// The state for `query`'s whitespace tokens over `paths`, with the fork's default budgets (8 pins, 3 matches per
/// span) and no lookups.
pub(super) fn pin_state<'a>(query: &'a str, paths: &'a [String]) -> PinState<'a> {
    PinState {
        tokens: query.split_whitespace().collect(),
        indexed_paths: paths,
        index: LowerPathIndex::new(paths),
        max_pins: 8,
        max_matches_per_span: 3,
        exists_on_disk: None,
        symbol_files: None,
        consumed: HashSet::new(),
        pinned: Vec::new(),
        pinned_seen: HashSet::new(),
        unresolved: Vec::new(),
        anchors: Vec::new(),
        set_aside: Vec::new(),
        single_file_at: Vec::new(),
        symbol_tokens: None,
        definers_of: HashMap::new(),
    }
}

/// `paths` as owned strings.
pub(super) fn paths(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|p| p.to_string()).collect()
}
