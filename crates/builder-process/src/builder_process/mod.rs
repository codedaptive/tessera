//! The index builder as a process (SPEC item 9; the fork's `builder/` `main.ts` and `client.ts`).
//!
//! `run_builder` runs a `BuilderService` on JSON lines over stdin and stdout, one builder per machine state folder,
//! until a pipe closes or a stop signal arrives; `BuilderProcessOptions` supplies the settings (`new` for defaults).
//! Private to it: the state folder's lock (`take_state_lock`, a `StateLock` on `builder.pid`), the service's start
//! past a dead builder's queue lease (`start_service`), the pipe's two ends (`read_lines`, `line_sender`) and the
//! events between them (`ProcessEvent`), the job log file (`job_log_file`) and the exit grace setting (`exit_grace`).
//!
//! `BuilderClient` is the server's side: it runs the builder as a child (`BuilderClientOptions`, its waits in
//! `BuilderClientTimings`), restarts it, and asks it again for what it held. A reader asks it whether a layer root
//! can answer (`BuilderClient::layer_ready`, a `LayerReadiness`), which has the builder catch the layer up when it is
//! not current. Private to it: the state behind one lock
//! (`ClientShared`, `ClientState`, the `RunningBuilder` and each `BuildAsk`), the child's start and reader thread
//! (`spawn_builder`, `read_builder`, `supervise`), and the steps they share (`client_rpc`, `when_up`, `ensure_with`,
//! `apply_message`, `record_outcome`, `resend_asks`, `builder_exited`, `schedule_restart`, `client_key`).

mod apply_message;
mod build_ask;
mod builder_client;
mod builder_client_caught_up;
mod builder_client_clean_up_queue;
mod builder_client_drop;
mod builder_client_ensure;
mod builder_client_layer_ready;
mod builder_client_freshness;
mod builder_client_options;
mod builder_client_options_new;
mod builder_client_pid;
mod builder_client_release;
mod builder_client_run_maintenance;
mod builder_client_seed_worktree;
mod builder_client_start;
mod builder_client_stop;
mod builder_client_register;
mod builder_client_sync;
mod builder_client_sync_paths;
mod builder_client_timings;
mod builder_client_timings_default;
mod builder_exited;
mod builder_process_options;
mod builder_process_options_new;
mod client_key;
mod client_rpc;
mod client_shared;
mod client_state;
mod ensure_with;
mod exit_grace;
mod job_log_file;
mod layer_readiness;
mod install_stop_signals;
mod watch_stop_signal;
mod line_sender;
mod listen_for_stop;
mod process_event;
mod read_builder;
mod read_lines;
mod record_outcome;
mod resend_asks;
mod run_builder;
mod running_builder;
mod schedule_restart;
mod server_pid_value;
mod spawn_builder;
mod start_service;
mod start_until_stopped;
mod state_lock;
mod state_lock_drop;
mod supervise;
mod take_state_lock;
mod when_up;
pub use builder_client::BuilderClient;
pub use builder_client_options::BuilderClientOptions;
pub use builder_client_timings::BuilderClientTimings;
pub use builder_process_options::BuilderProcessOptions;
pub use layer_readiness::LayerReadiness;
pub use run_builder::run_builder;
#[cfg(test)]
mod builder_client_test_support;
#[cfg(test)]
mod apply_message_tests;
#[cfg(test)]
mod builder_client_caught_up_tests;
#[cfg(test)]
mod builder_client_clean_up_queue_tests;
#[cfg(test)]
mod builder_client_drop_tests;
#[cfg(test)]
mod builder_client_ensure_tests;
#[cfg(test)]
mod builder_client_freshness_tests;
#[cfg(test)]
mod builder_client_options_new_tests;
#[cfg(test)]
mod builder_client_pid_tests;
#[cfg(test)]
mod builder_client_release_tests;
#[cfg(test)]
mod builder_client_run_maintenance_tests;
#[cfg(test)]
mod builder_client_seed_worktree_tests;
#[cfg(test)]
mod builder_client_start_tests;
#[cfg(test)]
mod builder_client_stop_tests;
#[cfg(test)]
mod builder_client_register_tests;
#[cfg(test)]
mod builder_client_sync_tests;
#[cfg(test)]
mod builder_client_sync_paths_tests;
#[cfg(test)]
mod builder_client_timings_default_tests;
#[cfg(test)]
mod builder_exited_tests;
#[cfg(test)]
mod client_key_tests;
#[cfg(test)]
mod client_rpc_tests;
#[cfg(test)]
mod ensure_with_tests;
#[cfg(test)]
mod read_builder_tests;
#[cfg(test)]
mod record_outcome_tests;
#[cfg(test)]
mod resend_asks_tests;
#[cfg(test)]
mod schedule_restart_tests;
#[cfg(test)]
mod server_pid_value_tests;
#[cfg(test)]
mod spawn_builder_tests;
#[cfg(test)]
mod supervise_tests;
#[cfg(test)]
mod when_up_tests;
#[cfg(test)]
mod builder_process_options_new_tests;
#[cfg(test)]
mod exit_grace_tests;
#[cfg(test)]
mod job_log_file_tests;
#[cfg(test)]
mod line_sender_tests;
#[cfg(test)]
mod read_lines_tests;
#[cfg(test)]
mod run_builder_tests;
#[cfg(test)]
mod start_service_tests;
#[cfg(test)]
mod take_state_lock_tests;
#[cfg(test)]
mod install_stop_signals_tests;
#[cfg(test)]
mod watch_stop_signal_tests;
#[cfg(test)]
mod listen_for_stop_tests;
#[cfg(test)]
mod start_until_stopped_tests;
