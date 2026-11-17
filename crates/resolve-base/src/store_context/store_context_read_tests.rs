//! `StoreContext::read`: no unit tests here. Its tests built a `StoreContext` over a real store, which is a repo
//! integration test's job under S-174 (1); Nagatha writes them (resolve-base-store-tests-s174: a method call and its
//! store read each counted in their own profile table, never in the other's). Covered meanwhile by
//! crates/tessera/tests/resolve/store_context_resolution.rs `rit_a_second_call_is_a_memo_hit_and_reads_nothing`. The
//! file stays without tests because files are not deleted.
