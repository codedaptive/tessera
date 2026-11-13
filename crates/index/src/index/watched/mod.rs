//! Watched pool: `run_watched_pool`, the extraction pool that reports late items and stops waiting for stuck ones.

mod abandon_multiplier;
mod lock_pool;
mod pool_events;
mod pool_slot;
mod run_watched_pool;
mod settle_watched_pool;
mod spawn_watched_worker;
mod wait_changed;
mod wait_for_head;
mod watched_pool;
mod watched_state;
pub(crate) use pool_events::PoolEvents;
pub(crate) use run_watched_pool::run_watched_pool;
#[cfg(test)]
mod run_watched_pool_tests;
