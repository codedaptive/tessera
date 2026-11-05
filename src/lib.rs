//! Tessera: a full Rust rewrite of CodeGraph (docs/MISSION-tessera-2026-10-30.md).
//!
//! This file is the crate root, owned by the orchestrator. It does two things: it mounts the parsing kernel, and it
//! declares each lane's module folder.
//!
//! # The kernel mount
//!
//! `kernel/` is a git subtree of upstream's `codegraph-kernel/`, used unchanged. Upstream's own `lib.rs` is the Node
//! layer (napi wrappers around `extract_file` and friends), so it is not compiled here: this file takes its place. The
//! kernel's modules refer to each other as `crate::buffers`, `crate::langs` and so on, so each one is mounted at the
//! crate root, straight from its file under `kernel/src/`, and the `stack_guard!` macro is defined here as upstream's
//! `lib.rs` defines it. The modules are crate-private. `src/extract` is the entry point to them: it calls, for
//! example, `crate::stack::run_guarded` and `crate::java::extract` the way upstream's `extract_file` does.
//!
//! The kernel is vendored code that we do not edit, so its warnings (unused items, needless `mut`) are not ours:
//! each mount carries `allow(warnings)` and `rustfmt::skip` (so `make fmt` leaves `kernel/` as upstream wrote it).
//! A parser fix goes upstream as a pull request and comes back with `git subtree pull`.
//!
//! # The lanes' modules
//!
//! Each lane folder below is owned by one lane (the manifest's `owns`); the stub `mod.rs` files only make the crate
//! build before the lanes have written anything. The lane owns its folder from its first commit.
//!
//! # Shared code
//!
//! `shared` is product-shared code, owned by the orchestrator: the data model every lane uses. A lane never edits it;
//! it asks for a change or for a type to be moved there.

// The kernel's five vendored grammars (kotlin, lua, scala, dart, swift) come compiled from the kernel-grammars crate.
// `kernel/src/langs.rs` declares and calls their functions itself; this line makes sure the crate is linked.
extern crate kernel_grammars;

/// First statement of every recursive walker function (see kernel/src/stack.rs): once the stack pointer is inside the
/// red zone, stop descending. Copied from upstream's `lib.rs`, where it is defined for these modules.
macro_rules! stack_guard {
    () => {
        if $crate::stack::exhausted() {
            return ::core::default::Default::default();
        }
    };
}

#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/buffers.rs"]
mod buffers;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/ccpp/mod.rs"]
mod ccpp;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/cfnptr.rs"]
mod cfnptr;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/csharp.rs"]
mod csharp;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/dart.rs"]
mod dart;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/docstring.rs"]
mod docstring;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/go.rs"]
mod go;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/ids.rs"]
mod ids;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/java.rs"]
mod java;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/kotlin.rs"]
mod kotlin;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/langs.rs"]
mod langs;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/lua.rs"]
mod lua;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/php.rs"]
mod php;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/python.rs"]
mod python;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/rlang.rs"]
mod rlang;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/ruby.rs"]
mod ruby;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/rustlang.rs"]
mod rustlang;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/scala.rs"]
mod scala;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/stack.rs"]
mod stack;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/swift.rs"]
mod swift;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/textutil.rs"]
mod textutil;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../kernel/src/tsjs/mod.rs"]
mod tsjs;

pub mod cli;
pub mod extract;
pub mod resolve;
pub mod server;
pub mod shared;
pub mod store;
pub mod sync;
pub mod tools;
