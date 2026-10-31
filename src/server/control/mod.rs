//! Control of the machine server from outside it, as the fork's `server-control`: who holds the server lock
//! and whether that holder is proven to be the server (its socket hello names the lock's pid and version).
//! A pid that fails the proof is never signalled.

mod judge_lock_holder;
mod lock_holder;
mod may_start_server;
mod older_server;
mod probe_server;
mod probe_server_identity;
mod read_server_lock;
mod release_outcome;
mod replace_older_server;
mod request_project_release;
mod stop_outcome;
mod stop_report;
mod stop_server;

pub use judge_lock_holder::judge_lock_holder;
pub use lock_holder::LockHolder;
pub use may_start_server::may_start_server;
pub use older_server::OlderServer;
pub use probe_server::probe_server;
pub use probe_server_identity::probe_server_identity;
pub use read_server_lock::read_server_lock;
pub use release_outcome::ReleaseOutcome;
pub use replace_older_server::replace_older_server;
pub use request_project_release::request_project_release;
pub use stop_outcome::StopOutcome;
pub use stop_report::StopReport;
pub use stop_server::stop_server;

#[cfg(test)]
mod judge_lock_holder_tests;
#[cfg(test)]
mod lock_holder_tests;
#[cfg(test)]
mod may_start_server_tests;
#[cfg(test)]
mod older_server_tests;
#[cfg(test)]
mod probe_server_identity_tests;
#[cfg(test)]
mod probe_server_tests;
#[cfg(test)]
mod read_server_lock_tests;
#[cfg(test)]
mod release_outcome_tests;
#[cfg(test)]
mod replace_older_server_tests;
#[cfg(test)]
mod request_project_release_tests;
#[cfg(test)]
mod stop_outcome_tests;
#[cfg(test)]
mod stop_report_tests;
#[cfg(test)]
mod stop_server_tests;
#[cfg(test)]
mod test_server;
