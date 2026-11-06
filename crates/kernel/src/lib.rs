//! Parsing kernel: mounts the unchanged upstream kernel subtree.

// The kernel's five vendored grammars (kotlin, lua, scala, dart, swift) come compiled from the kernel-grammars crate.
// `kernel/src/langs.rs` declares and calls their functions itself; this line makes sure the crate is linked.
extern crate kernel_grammars;

/// First statement of every recursive walker function (see kernel/src/stack.rs): once the stack pointer is inside the
/// red zone, stop descending. Copied from upstream's `lib.rs`, where it is defined for these modules.
#[macro_export]
macro_rules! stack_guard {
    () => {
        if $crate::stack::exhausted() {
            return ::core::default::Default::default();
        }
    };
}

#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/buffers.rs"]
mod buffers;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/ccpp/mod.rs"]
mod ccpp;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/cfnptr.rs"]
mod cfnptr;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/csharp.rs"]
mod csharp;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/dart.rs"]
mod dart;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/docstring.rs"]
mod docstring;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/go.rs"]
mod go;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/ids.rs"]
mod ids;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/java.rs"]
mod java;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/kotlin.rs"]
mod kotlin;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/langs.rs"]
mod langs;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/lua.rs"]
mod lua;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/php.rs"]
mod php;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/python.rs"]
mod python;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/rlang.rs"]
mod rlang;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/ruby.rs"]
mod ruby;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/rustlang.rs"]
mod rustlang;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/scala.rs"]
mod scala;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/stack.rs"]
mod stack;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/swift.rs"]
mod swift;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/textutil.rs"]
mod textutil;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/tsjs/mod.rs"]
mod tsjs;

