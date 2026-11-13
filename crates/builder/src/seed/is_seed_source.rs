//! `is_seed_source`: whether a sibling worktree's index may be copied.

/// True when the worktree has a database file (`has_database`), it holds an index schema (`initialized`), no
/// rebuild of it is running (`rebuild_held`) and no `rebuild.pid` is in its data directory (`rebuild_pid_file`).
/// The fork asks for `index_state = complete` instead (seed.ts:239-245); until Tessera records that state, a
/// build in progress or killed mid-way is told apart by its `rebuild.pid` (settled ruling S-119 in the team's register).
pub fn is_seed_source(
    has_database: bool,
    initialized: bool,
    rebuild_held: bool,
    rebuild_pid_file: bool,
) -> bool {
    has_database && initialized && !rebuild_held && !rebuild_pid_file
}
