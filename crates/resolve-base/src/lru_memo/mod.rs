//! `LruMemo`: the bounded least-recently-used map behind `StoreContext`'s memos, the `cached_regex` cache, and the
//! `resolve` crate's per-thread memos of `js_code_binds_name`, `js_function_code_through`, `class_member_lines_shared`,
//! `class_member_type` and `swift_decl_of`.

mod lru_memo;
mod lru_memo_get;
mod lru_memo_insert;
mod lru_memo_insert_evicting;
mod lru_memo_log_use;
mod lru_memo_new;
mod lru_memo_remove;
pub use lru_memo::LruMemo;
#[cfg(test)]
mod lru_memo_get_tests;
#[cfg(test)]
mod lru_memo_insert_evicting_tests;
#[cfg(test)]
mod lru_memo_insert_tests;
#[cfg(test)]
mod lru_memo_new_tests;
#[cfg(test)]
mod lru_memo_remove_tests;
