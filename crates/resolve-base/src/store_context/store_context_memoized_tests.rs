//! `StoreContext::memoized`: no unit tests here. Its tests built a `StoreContext` over a real store, which is a repo
//! integration test's job under S-174 (1); Nagatha writes them (resolve-base-store-tests-s174: a failed store read
//! answers empty, is kept for `take_error`, and is read again on the next call). Covered meanwhile by the memo-hit and
//! memos-off RITs in crates/tessera/tests/resolve/store_context_resolution.rs; the failed-load case has no test until
//! Nagatha's lands. The file stays without tests because files are not deleted.
