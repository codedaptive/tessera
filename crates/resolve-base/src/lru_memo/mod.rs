//! `LruMemo`: the bounded least-recently-used map behind `StoreContext`'s memos and the `cached_regex` cache.

mod lru_memo;
mod lru_memo_get;
mod lru_memo_insert;
mod lru_memo_new;
mod lru_memo_remove;
pub(crate) use lru_memo::LruMemo;
#[cfg(test)]
mod lru_memo_get_tests;
#[cfg(test)]
mod lru_memo_insert_tests;
#[cfg(test)]
mod lru_memo_new_tests;
#[cfg(test)]
mod lru_memo_remove_tests;
