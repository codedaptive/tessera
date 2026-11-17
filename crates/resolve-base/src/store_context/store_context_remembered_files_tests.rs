//! `StoreContext::remembered_files`: no unit tests here. Its tests built a `StoreContext` over a real store, which is
//! a repo integration test's job under S-174 (1); Nagatha writes them (resolve-base-store-tests-s174: with the memos
//! off the file list is never read; each lookup reads the store). Covered meanwhile by
//! crates/tessera/tests/resolve/store_context_resolution.rs `rit_a_second_call_is_a_memo_hit_and_reads_nothing`. The
//! file stays without tests because files are not deleted.
