//! Lead allowance (sync-maintenance-job, sync-builder-fences): a bridge allowed past 150 lines because it only
//! declares and re-exports this folder's files and their tests (small-files rule 3); maintenance files keep their
//! own folder.
//! The in-process index builder (SPEC item 9): held roots, a job runner, and JSON-line server messages.
//! `BuilderService` starts with `BuilderServiceOptions` and serves `BuilderRequest`s as `BuilderToServer` replies
//! or pushes carrying `EnsureOutcome` (including `UnbuiltDirectory`) and `BuilderFreshness`; the `seedWorktree`
//! request (or `BuilderService::seed_worktree` in process) answers a `SeedOutcome`; `format_job_line`
//! writes its job-log lines. `FenceKind` and `REBUILD_IN_PROGRESS_MESSAGE` belong to the rebuild fences the
//! `fence`, `drain` and `unfence` requests drive. State, jobs, threads, watchers, fences and search writers stay
//! private.

mod admit_cold_build;
mod await_job;
mod await_job_until;
mod builder_freshness;
mod builder_push;
mod builder_reply;
mod builder_request;
mod builder_request_from_line;
mod builder_request_id;
mod builder_service;
mod builder_service_drop;
mod builder_service_freshness;
mod builder_service_handle;
mod builder_service_options;
mod builder_service_queue_state;
mod builder_service_seed_worktree;
mod builder_service_serve;
mod builder_service_start;
mod builder_service_stop;
mod builder_timings;
mod builder_timings_default;
mod builder_to_server;
mod builder_to_server_to_line;
mod build_outcome;
mod caught_up;
mod clean_up_queue;
mod cold_build_delay;
mod cold_build_delay_wait;
mod cold_build_job;
mod cold_build_refusal;
mod cold_build_root;
mod cold_build_knob_delay;
mod cold_build_knob_wait;
mod discard_abandoned_root;
mod drain_root;
mod ensure_outcome;
mod ensure_root;
mod fence_kind;
mod fence_kind_parse;
mod finish_job;
mod format_job_line;
mod freshness_of;
mod handle_request;
mod hold;
mod hold_indexed;
mod hold_phase;
mod hold_result;
mod hold_search;
mod hold_root;
mod housekeeping_hook;
mod job_event;
mod job_outcome;
mod kind_name;
mod lock_unavailable;
mod maintenance;
mod nearest_source;
mod open_index_writer;
mod open_job;
mod poll_holds;
mod poll_tick;
mod queue_seed;
mod queue_watch_sync;
mod rearm_watch;
mod rebuild_fences;
mod rebuild_fences_default;
mod rebuild_fences_drop_locks;
mod rebuild_fences_fence;
mod rebuild_fences_is_fenced;
mod rebuild_fences_is_removing;
mod rebuild_fences_rebuild_held;
mod rebuild_fences_refuse_if_removing;
mod rebuild_fences_release_all;
mod rebuild_fences_require_live;
mod rebuild_in_progress_message;
mod rebuild_lease;
mod rebuild_lease_assert_live;
mod rebuild_lease_is_idle;
mod rebuild_lease_note_writer;
mod rebuild_lease_track;
mod rebuild_lease_writer;
mod refused_discard_outcome;
mod release_root;
mod require_absolute_root;
mod root_key;
mod run_job;
mod run_jobs;
mod seed_job;
mod seed_job_with;
mod seed_or_build;
mod seed_or_build_with;
mod seed_outcome;
mod seed_worktree;
mod service_home;
mod service_shared;
mod service_state;
mod start_hold_watch;
mod stop_watch;
mod sync_hold;
mod sync_hold_of;
mod sync_job;
mod sync_root;
mod unbuilt_directory;
mod unfence_root;
pub use builder_freshness::BuilderFreshness;
pub use builder_push::BuilderPush;
pub use builder_reply::BuilderReply;
pub use builder_request::BuilderRequest;
pub use builder_service::BuilderService;
pub use builder_service_options::BuilderServiceOptions;
pub use builder_timings::BuilderTimings;
pub use builder_to_server::BuilderToServer;
pub use ensure_outcome::EnsureOutcome;
pub use fence_kind::FenceKind;
pub use format_job_line::format_job_line;
pub(crate) use rebuild_fences::RebuildFences;
pub use rebuild_in_progress_message::REBUILD_IN_PROGRESS_MESSAGE;
pub(crate) use rebuild_lease::RebuildLease;
pub(crate) use require_absolute_root::require_absolute_root;
pub use housekeeping_hook::HousekeepingHook;
pub use job_event::JobEvent;
pub use maintenance::MaintenanceReport;
pub use maintenance::MaintenanceStep;
pub use maintenance::StepOutcome;
pub use seed_outcome::SeedOutcome;
pub use unbuilt_directory::UnbuiltDirectory;
#[cfg(any(test, feature = "test-support"))]
pub(crate) use self::stop_grace::StopGrace;
#[cfg(any(test, feature = "test-support"))]
pub use self::stop_grace_record::take_stop_graces;
#[cfg(any(test, feature = "test-support"))]
mod builder_service_await_teardown;
#[cfg(any(test, feature = "test-support"))]
mod stop_grace;
#[cfg(any(test, feature = "test-support"))]
mod stop_grace_record;
#[cfg(test)]
mod builder_test_support;
#[cfg(test)]
mod test_service;
#[cfg(test)]
mod builder_test_support_tests;
#[cfg(test)]
mod await_job_tests;
#[cfg(test)]
mod admit_cold_build_tests;
#[cfg(test)]
mod await_job_until_tests;
#[cfg(test)]
mod builder_request_fences_tests;
#[cfg(test)]
mod builder_request_from_line_tests;
#[cfg(test)]
mod builder_request_id_tests;
#[cfg(test)]
mod builder_service_await_teardown_tests;
#[cfg(test)]
mod builder_service_freshness_tests;
#[cfg(test)]
mod builder_service_handle_tests;
#[cfg(test)]
mod builder_service_queue_state_tests;
#[cfg(test)]
mod builder_service_serve_tests;
#[cfg(test)]
mod builder_service_start_tests;
#[cfg(test)]
mod builder_service_stop_tests;
#[cfg(test)]
mod builder_timings_default_tests;
#[cfg(test)]
mod builder_to_server_to_line_tests;
#[cfg(test)]
mod caught_up_tests;
#[cfg(test)]
mod clean_up_queue_tests;
#[cfg(test)]
mod build_outcome_tests;
#[cfg(test)]
mod cold_build_delay_tests;
#[cfg(test)]
mod cold_build_delay_wait_tests;
#[cfg(test)]
mod cold_build_job_tests;
#[cfg(test)]
mod cold_build_root_tests;
#[cfg(test)]
mod cold_build_knob_delay_tests;
#[cfg(test)]
mod cold_build_knob_wait_tests;
#[cfg(test)]
mod discard_abandoned_root_tests;
#[cfg(test)]
mod drain_root_tests;
#[cfg(test)]
mod ensure_outcome_tests;
#[cfg(test)]
mod ensure_root_tests;
#[cfg(test)]
mod fence_kind_parse_tests;
#[cfg(test)]
mod finish_job_tests;
#[cfg(test)]
mod format_job_line_tests;
#[cfg(test)]
mod freshness_of_tests;
#[cfg(test)]
mod handle_request_tests;
#[cfg(test)]
mod hold_indexed_tests;
#[cfg(test)]
mod hold_root_tests;
#[cfg(test)]
mod kind_name_tests;
#[cfg(test)]
mod lock_unavailable_tests;
#[cfg(test)]
mod nearest_source_tests;
#[cfg(test)]
mod open_index_writer_tests;
#[cfg(test)]
mod open_job_tests;
#[cfg(test)]
mod pending_push_tests;
#[cfg(test)]
mod poll_holds_tests;
#[cfg(test)]
mod poll_tick_tests;
#[cfg(test)]
mod queue_seed_tests;
#[cfg(test)]
mod queue_watch_sync_tests;
#[cfg(test)]
mod rearm_watch_tests;
#[cfg(test)]
mod rebuild_fences_default_tests;
#[cfg(test)]
mod rebuild_fences_drop_locks_tests;
#[cfg(test)]
mod rebuild_fences_fence_tests;
#[cfg(test)]
mod rebuild_fences_is_fenced_tests;
#[cfg(test)]
mod rebuild_fences_is_removing_tests;
#[cfg(test)]
mod rebuild_fences_rebuild_held_tests;
#[cfg(test)]
mod rebuild_fences_refuse_if_removing_tests;
#[cfg(test)]
mod rebuild_fences_release_all_tests;
#[cfg(test)]
mod rebuild_fences_require_live_tests;
#[cfg(test)]
mod rebuild_in_progress_message_tests;
#[cfg(test)]
mod rebuild_lease_assert_live_tests;
#[cfg(test)]
mod rebuild_lease_is_idle_tests;
#[cfg(test)]
mod rebuild_lease_note_writer_tests;
#[cfg(test)]
mod rebuild_lease_test_support;
#[cfg(test)]
mod rebuild_lease_track_tests;
#[cfg(test)]
mod rebuild_lease_writer_tests;
#[cfg(test)]
mod refused_discard_outcome_tests;
#[cfg(test)]
mod release_root_tests;
#[cfg(test)]
mod require_absolute_root_tests;
#[cfg(test)]
mod root_key_tests;
#[cfg(test)]
mod run_job_tests;
#[cfg(test)]
mod run_jobs_tests;
#[cfg(test)]
mod seed_job_tests;
#[cfg(test)]
mod seed_job_with_tests;
#[cfg(test)]
mod seed_or_build_tests;
#[cfg(test)]
mod seed_or_build_with_tests;
#[cfg(test)]
mod seed_outcome_tests;
#[cfg(test)]
mod seed_worktree_tests;
#[cfg(test)]
mod service_home_tests;
#[cfg(test)]
mod service_shared_tests;
#[cfg(test)]
mod service_state_tests;
#[cfg(test)]
mod start_hold_watch_tests;
#[cfg(test)]
mod stop_grace_tests;
#[cfg(test)]
mod stop_grace_record_tests;
#[cfg(test)]
mod stop_watch_tests;
#[cfg(test)]
mod sync_job_tests;
#[cfg(test)]
mod sync_hold_of_tests;
#[cfg(test)]
mod sync_root_tests;
#[cfg(test)]
mod unbuilt_directory_tests;
#[cfg(test)]
mod unfence_root_tests;
