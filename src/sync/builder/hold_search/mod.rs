//! A builder's search sidecar writers: a hold's writer opened with the startup check (`open_hold_search`), given back
//! to its hold after a sync job (`put_back_search`), and the sidecar discarded when it fell behind the store
//! (`settle_search`).

mod open_hold_search;
mod put_back_search;
mod settle_search;

pub(super) use open_hold_search::open_hold_search;
pub(super) use put_back_search::put_back_search;
pub(super) use settle_search::settle_search;

#[cfg(test)]
mod open_hold_search_tests;
#[cfg(test)]
mod put_back_search_tests;
#[cfg(test)]
mod settle_search_tests;
