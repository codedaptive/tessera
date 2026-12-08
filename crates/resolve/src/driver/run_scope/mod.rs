//! A resolver run on this thread, and the memos kept for one run: each resolver run takes a run id
//! (`next_run_id`), enters it while it resolves (`RunScope`), and a `RunLruMemo` forgets its
//! answers when it is asked under a different run, so no answer is read by a run other than the
//! one that wrote it (the fork's per-context memos, cleared in `clearNameMatcherMemos`,
//! name-matcher.ts:22510-22615).

mod current_run;
mod next_run_id;
mod remembered_in_run;
mod run_lru_memo;
mod run_lru_memo_for_run;
mod run_lru_memo_get;
mod run_lru_memo_insert;
mod run_lru_memo_new;
mod run_scope;
mod run_scope_drop;
pub(crate) use next_run_id::next_run_id;
pub(crate) use remembered_in_run::remembered_in_run;
pub(crate) use run_lru_memo::RunLruMemo;
pub(crate) use run_scope::RunScope;
#[cfg(test)]
mod current_run_tests;
#[cfg(test)]
mod next_run_id_tests;
#[cfg(test)]
mod remembered_in_run_tests;
#[cfg(test)]
mod run_lru_memo_tests;
#[cfg(test)]
mod run_scope_tests;
