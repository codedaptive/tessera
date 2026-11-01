//! The index builder's logic, in process (SPEC item 9; the fork's `builder/` `protocol.ts`, `service.ts`, `holder.ts`):
//! its JSON-line messages with the server, the held roots, and the job runner over the builder queue.
//!
//! `BuilderService` is the builder: `start` it with `BuilderServiceOptions` (`BuilderTimings` for its waits), feed it
//! `BuilderRequest` lines (`serve`), and it sends `BuilderToServer` messages (a `BuilderReply` or a `BuilderPush`);
//! `EnsureOutcome` and `BuilderFreshness` are what they carry, `format_job_line` its `builder.log` lines. The rest are
//! private: the state behind one lock (`ServiceState`, a `Hold` per root), the requests (`ensure_root`, `caught_up`,
//! `sync_root`, `release_root`), the job bodies (`run_job`), the threads (`run_jobs`, `poll_holds` over `poll_tick`),
//! and a hold's watcher: its queued sync, re-arm and stop (`queue_watch_sync`, `rearm_watch`, `stop_watch`).

mod await_job;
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
mod builder_service_serve;
mod builder_service_start;
mod builder_service_stop;
mod builder_timings;
mod builder_timings_default;
mod builder_to_server;
mod builder_to_server_to_line;
mod caught_up;
mod cold_build_job;
mod ensure_outcome;
mod ensure_root;
mod finish_job;
mod format_job_line;
mod freshness_of;
mod handle_request;
mod hold;
mod hold_phase;
mod hold_result;
mod hold_root;
mod housekeeping_hook;
mod job_event;
mod job_outcome;
mod kind_name;
mod lock_unavailable;
mod open_job;
mod poll_holds;
mod poll_tick;
mod queue_watch_sync;
mod rearm_watch;
mod release_root;
mod root_key;
mod run_job;
mod run_jobs;
mod service_shared;
mod service_state;
mod start_hold_watch;
mod stop_watch;
mod sync_job;
mod sync_root;

pub use builder_freshness::BuilderFreshness;
pub use builder_push::BuilderPush;
pub use builder_reply::BuilderReply;
pub use builder_request::BuilderRequest;
pub use builder_service::BuilderService;
pub use builder_service_options::BuilderServiceOptions;
pub use builder_timings::BuilderTimings;
pub use builder_to_server::BuilderToServer;
pub use ensure_outcome::EnsureOutcome;
pub use format_job_line::format_job_line;
pub use housekeeping_hook::HousekeepingHook;
pub use job_event::JobEvent;

#[cfg(test)]
mod builder_test_support;

#[cfg(test)]
mod await_job_tests;
#[cfg(test)]
mod builder_request_from_line_tests;
#[cfg(test)]
mod builder_request_id_tests;
#[cfg(test)]
mod builder_service_freshness_tests;
#[cfg(test)]
mod builder_service_handle_tests;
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
mod cold_build_job_tests;
#[cfg(test)]
mod ensure_outcome_tests;
#[cfg(test)]
mod ensure_root_tests;
#[cfg(test)]
mod finish_job_tests;
#[cfg(test)]
mod format_job_line_tests;
#[cfg(test)]
mod freshness_of_tests;
#[cfg(test)]
mod handle_request_tests;
#[cfg(test)]
mod hold_root_tests;
#[cfg(test)]
mod kind_name_tests;
#[cfg(test)]
mod lock_unavailable_tests;
#[cfg(test)]
mod open_job_tests;
#[cfg(test)]
mod poll_holds_tests;
#[cfg(test)]
mod poll_tick_tests;
#[cfg(test)]
mod queue_watch_sync_tests;
#[cfg(test)]
mod rearm_watch_tests;
#[cfg(test)]
mod release_root_tests;
#[cfg(test)]
mod root_key_tests;
#[cfg(test)]
mod run_job_tests;
#[cfg(test)]
mod run_jobs_tests;
#[cfg(test)]
mod service_shared_tests;
#[cfg(test)]
mod service_state_tests;
#[cfg(test)]
mod start_hold_watch_tests;
#[cfg(test)]
mod stop_watch_tests;
#[cfg(test)]
mod sync_job_tests;
#[cfg(test)]
mod sync_root_tests;
