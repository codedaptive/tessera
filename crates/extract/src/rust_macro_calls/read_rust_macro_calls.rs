//! `read_rust_macro_calls`: every call shape in a Rust file's macro token trees and `macro_rules!` transcribers.

use ::kernel::textutil::{col16, line_starts};

use super::{find_macro_bodies, group_rust_tokens, lex_rust_tokens, read_macro_calls, MacroCall};

/// The calls read from every macro body in `source`, ordered by `byte`, named and placed as the kernel names and
/// places calls outside macros. One lexing pass over the text; the file is not parsed again.
pub(crate) fn read_rust_macro_calls(source: &str) -> Vec<MacroCall> {
    let tree = group_rust_tokens(lex_rust_tokens(source));
    let mut bodies = Vec::new();
    find_macro_bodies(source, &tree, &mut bodies);
    let mut calls = Vec::new();
    for body in bodies {
        read_macro_calls(source, body, &mut calls);
    }
    calls.sort_by_key(|(byte, _)| *byte);
    let starts = line_starts(source);
    calls
        .into_iter()
        .map(|(byte, name)| {
            let row = starts.partition_point(|&start| start <= byte) - 1;
            MacroCall {
                name,
                line: row as u32 + 1,
                column: col16(source, &starts, row, byte),
                byte,
            }
        })
        .collect()
}
