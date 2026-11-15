//! `assemble_index_build_facts`: the index build facts from the stored values.

use super::{is_index_stale, parse_extraction_version, parse_index_state, IndexBuildFacts};

/// The fork's `getIndexState`, `getIndexBuildInfo` and `isIndexStale` (`4fdda779`, `src/index.ts`:2184-2215) over
/// the stored metadata values and the last-indexed time, with `current` as this build's extraction version.
pub(crate) fn assemble_index_build_facts(
    index_state: Option<&str>,
    indexed_with_version: Option<&str>,
    indexed_with_extraction_version: Option<&str>,
    last_indexed_at: Option<i64>,
    current: u32,
) -> IndexBuildFacts {
    let built_with_extraction_version = parse_extraction_version(indexed_with_extraction_version);
    IndexBuildFacts {
        state: parse_index_state(index_state),
        built_with_version: indexed_with_version.map(str::to_string),
        stale: is_index_stale(last_indexed_at, built_with_extraction_version, current),
        built_with_extraction_version,
    }
}
