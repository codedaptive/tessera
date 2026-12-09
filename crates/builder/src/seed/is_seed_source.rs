//! `is_seed_source`: whether a sibling worktree's index may be copied.

/// True when the worktree has a database file (`has_database`), it holds an index schema (`initialized`), no
/// rebuild of it is running (`rebuild_held`), no `rebuild.pid` is in its data directory (`rebuild_pid_file`) and
/// its index is not an overlay (`overlay`): an overlay holds only the paths that differ from its base, so a copy of
/// it alone would miss paths (SPEC rule 11). The fork asks for `index_state = complete` instead (`4fdda779`,
/// `src/extensions/host/worktree-lifecycle/seed.ts`: 223-235, `hasCompleteIndex`). Tessera's cold build records
/// `index_state` (`index_repo`), but this check does not read it: a build in progress or killed mid-way is told apart
/// by its `rebuild.pid`.
pub fn is_seed_source(
    has_database: bool,
    initialized: bool,
    rebuild_held: bool,
    rebuild_pid_file: bool,
    overlay: bool,
) -> bool {
    has_database && initialized && !rebuild_held && !rebuild_pid_file && !overlay
}
