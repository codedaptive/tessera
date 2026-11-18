//! The messages between the pool and its workers: only plain data crosses a thread.

mod from_worker;
mod to_worker;
pub(crate) use from_worker::FromWorker;
pub(crate) use to_worker::ToWorker;
#[cfg(test)]
mod from_worker_tests;
#[cfg(test)]
mod to_worker_tests;
