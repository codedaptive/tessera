//! The `cycles --json` report (fork 4fdda779 src/bin/codegraph.ts:3176).

use serde::Serialize;
use std::io::{self, Write};

/// `{ count, cycles }`, in that key order.
#[derive(Serialize)]
struct CyclesReport<'a> {
    count: usize,
    cycles: &'a [Vec<String>],
}

/// Prints `JSON.stringify({ count, cycles }, null, 2)` and a newline: every file of every group.
pub(super) fn print_cycles_json(cycles: &[Vec<String>], out: &mut dyn Write) -> io::Result<()> {
    let report = CyclesReport {
        count: cycles.len(),
        cycles,
    };
    serde_json::to_writer_pretty(&mut *out, &report).map_err(io::Error::other)?;
    writeln!(out)
}
