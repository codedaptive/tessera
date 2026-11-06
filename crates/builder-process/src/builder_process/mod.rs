//! builder-process's modules from the sync lane.

mod apply_message;
mod build_ask;
mod builder_client;
mod builder_client_caught_up;
mod builder_client_clean_up_queue;
mod builder_client_drop;
mod builder_client_ensure;
mod builder_client_freshness;
mod builder_client_options;
mod builder_client_options_new;
mod builder_client_pid;
mod builder_client_release;
mod builder_client_run_maintenance;
mod builder_client_start;
mod builder_client_stop;
mod builder_client_sync;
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
mod builder_client_start_tests;
#[cfg(test)]
mod builder_client_stop_tests;
#[cfg(test)]
mod builder_client_sync_tests;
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
