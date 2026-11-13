//! Watched pool: `run_watched_pool`, the extraction pool that reports late items and stops waiting for stuck ones.

mod abandon_multiplier;
mod lock_pool;
mod pool_clock;
mod pool_events;
mod pool_slot;
mod run_watched_pool;
mod settle_watched_pool;
mod spawn_watched_worker;
mod system_clock;
mod system_clock_new;
mod system_clock_pool_clock;
#[cfg(test)]
mod virtual_clock;
#[cfg(test)]
mod virtual_clock_new;
#[cfg(test)]
mod virtual_clock_pool_clock;
mod wait_changed;
mod wait_for_head;
mod watched_pool;
mod watched_state;
pub(crate) use pool_clock::PoolClock;
pub(crate) use pool_events::PoolEvents;
pub(crate) use run_watched_pool::run_watched_pool;
pub(crate) use system_clock::SystemClock;
#[cfg(test)]
pub(crate) use virtual_clock::VirtualClock;
#[cfg(test)]
mod watched_test_support;
#[cfg(test)]
mod lock_pool_tests;
#[cfg(test)]
mod run_watched_pool_tests;
#[cfg(test)]
mod settle_watched_pool_tests;
#[cfg(test)]
mod spawn_watched_worker_tests;
#[cfg(test)]
mod system_clock_new_tests;
#[cfg(test)]
mod system_clock_pool_clock_tests;
#[cfg(test)]
mod virtual_clock_new_tests;
#[cfg(test)]
mod virtual_clock_pool_clock_tests;
#[cfg(test)]
mod wait_changed_tests;
#[cfg(test)]
mod wait_for_head_tests;
