//! Control of the machine server from outside it, as the fork's `server-control`: who holds the server lock
//! and whether that holder is proven to be the server (its socket hello names the lock's pid and version).
//! A pid that fails the proof is never signalled. A CLI also asks the running server to release a project
//! (`request_project_release`) or to sync one through its builder (`request_project_sync`).

pub mod judge_lock_holder;
mod lock_holder;
pub mod may_start_server;
mod older_server;
pub mod probe_server;
pub mod probe_server_identity;
mod read_server_lock;
mod replace_older_server;
pub mod request_project_release;
pub mod request_project_sync;
mod stop_outcome;
mod stop_report;
pub mod stop_server;
mod sync_exchange;
mod sync_route_outcome;
pub use judge_lock_holder::judge_lock_holder;
pub use lock_holder::LockHolder;
pub use may_start_server::may_start_server;
pub use older_server::OlderServer;
pub use probe_server::probe_server;
pub use probe_server_identity::probe_server_identity;
pub use read_server_lock::read_server_lock;
pub use replace_older_server::replace_older_server;
pub use request_project_release::request_project_release;
pub use request_project_sync::request_project_sync;
pub use sync_route_outcome::SyncRouteOutcome;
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
mod replace_older_server_tests;
#[cfg(test)]
mod request_project_release_tests;
#[cfg(test)]
mod request_project_sync_tests;
#[cfg(test)]
mod sync_exchange_tests;
#[cfg(test)]
mod sync_route_outcome_tests;
#[cfg(test)]
mod stop_outcome_tests;
#[cfg(test)]
mod stop_report_tests;
#[cfg(test)]
mod stop_server_tests;
#[cfg(test)]
mod test_server;
