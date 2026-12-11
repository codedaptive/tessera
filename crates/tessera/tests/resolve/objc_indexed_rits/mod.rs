//! Eight fork 4fdda779 Objective-C cases, real extract -> store -> resolve.
//! Six mapped cases adapt resolve's d1648519 draft, with explore (:144) and incremental sync (:176)
//! from objc-member-type-refs.test.ts. Assertions outside the requested cases remain unspecified.

mod explore;
mod incremental;
mod ported;

// Reuse the existing real-index/registered-tool fixture; leave that shared fixture's formatting alone.
#[rustfmt::skip]
#[path = "../../tools/indexed_repo.rs"]
mod indexed_repo;

// Bridge for indexed_repo.rs's `super::served_name` import (tools/indexed_repo.rs:23); it goes once tools drops that import.
#[allow(dead_code)]
#[path = "../support/served_name.rs"]
mod served_name;
