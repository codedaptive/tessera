//! Integration tests for `::index` over real temp folders: the live watcher on the OS's own file events
//! (create, modify, delete, a coalesced burst, ignored paths, the git-operation hold, a new folder), the git
//! hooks and worktree helpers against real git repositories, the cold build of a repository into a store
//! (a multi-language repository read back, resolution of a Swift and TypeScript one in a cold build and a sync,
//! determinism, and the measurement of `src/`, run by hand), and the
//! incremental sync (a synced store against a cold build of the same tree, a wiped row healed by a whole-tree
//! sync, named paths, git state, and the
//! one-file sync measurement on `src/`, run by hand), and the watch-driven sync (the store following live edits,
//! a held writer lock, a burst past the scoped-sync ceiling, and the edit-to-store measurement, run by hand), and
//! the builder queue on a real queue file (order, coalescing, recovery after a dropped builder, restart), and the
//! builder service over JSON lines (a cold build, a watcher's edit through a queued job with its freshness pushes, and
//! a second builder in another process that holds nothing until the first lets go), the builder's search sidecar
//! (built beside the index, following a sync, a sidecar failure that stays a warning), and the builder as a process
//! through its client (spawned, restarted after a kill with its roots held again, and its exit once the pipe closes).

mod builder_fences;
mod builder_process;
mod builder_process_support;
mod builder_signal;
mod builder_queue;
mod builder_search;
mod builder_service;
mod builder_service_support;
mod changes_since_index;
mod cold_build_synthesis;
mod frameworks_wiring;
mod git_hooks_real;
mod index_determinism;
mod index_discovery_summary;
mod index_measurement;
mod index_pipeline;
mod index_resolution;
mod support;
mod support_tests;
mod test_child;
mod test_child_drop;
mod test_child_drop_tests;
mod test_client;
mod test_client_drop;
mod test_client_start;
mod test_client_drop_tests;
mod test_client_start_tests;
mod test_service_thread;
mod test_service_thread_drop;
mod test_service_thread_finish;
mod test_service_thread_join;
mod test_service_thread_drop_tests;
mod test_service_thread_finish_tests;
mod test_service_thread_join_tests;
mod sync_engine;
mod sync_heal;
mod sync_measurement;
mod sync_rebind;
mod sync_rebind_sequence;
mod sync_rebind_support;
mod sync_synthesis;
mod sync_synthesis_flag;
mod watch_sync_live;
mod watch_sync_measurement;
mod watch_sync_support;
mod watcher_live;
mod worktree_real;
