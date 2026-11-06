//! A builder hold's search writer returned with its generation check (`put_back_search`).
//! Shared open/compact/settle helpers are imported only for the unchanged builder sibling tests.

mod put_back_search;
pub(super) use put_back_search::put_back_search;

#[cfg(test)]
mod compact_search;
#[cfg(test)]
mod compact_search_tests;
#[cfg(test)]
mod open_hold_search;
#[cfg(test)]
mod open_hold_search_tests;
#[cfg(test)]
mod put_back_search_tests;
#[cfg(test)]
mod settle_search;
#[cfg(test)]
mod settle_search_tests;
