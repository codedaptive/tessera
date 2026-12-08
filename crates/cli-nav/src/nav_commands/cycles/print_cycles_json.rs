//! The `cycles --json` report (fork 4fdda779 src/bin/codegraph.ts:3176), naming its index state
//! (SPEC-codegraph-server rule 53).

use ::store::LayerState;
use ::tool_support::completeness::index_state_json;
use serde::Serialize;
use serde_json::Value;
use std::io::{self, Write};

/// `{ count, cycles, indexState, staleFiles }`, in that key order; `staleFiles` only when any.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CyclesReport<'a> {
    count: usize,
    cycles: &'a [Vec<String>],
    index_state: Value,
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    stale_files: &'a [String],
}

/// Prints the fork's `JSON.stringify({ count, cycles }, null, 2)`, every file of every group, with
/// `indexState` (`states`) and `staleFiles` (`stale`) appended, and a newline.
pub(super) fn print_cycles_json(
    cycles: &[Vec<String>],
    states: &[LayerState],
    stale: &[String],
    out: &mut dyn Write,
) -> io::Result<()> {
    let report = CyclesReport {
        count: cycles.len(),
        cycles,
        index_state: index_state_json(states),
        stale_files: stale,
    };
    serde_json::to_writer_pretty(&mut *out, &report).map_err(io::Error::other)?;
    writeln!(out)
}
