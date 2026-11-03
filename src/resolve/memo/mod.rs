//! `Memo`: the keyed cache the per-language memos on the resolver are built from (`SwiftMemo`, `RustMemo`).

mod memo;
mod memo_get;
mod memo_put;

pub(crate) use memo::Memo;

#[cfg(test)]
mod memo_get_tests;
#[cfg(test)]
mod memo_put_tests;
