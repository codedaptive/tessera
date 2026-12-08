//! Parses the run-records file bin/done-4.sh writes. Its schema:
//!
//! - UTF-8 text, one record per line, fields separated by one tab; blank lines and lines starting `#` are ignored.
//! - A run line, 13 fields:
//!   `run <order> <side> <exit> <wall_s> <user_s> <sys_s> <peak_rss_bytes> <load_start> <load_end> <files> <nodes> <edges>`
//!   - order: 1 to 4; side: `fork` or `tessera`. Exactly four run lines, in order 1, 2, 3, 4 with sides fork,
//!     tessera, tessera, fork.
//!   - exit: the indexing command's exit status, an integer; a signal death is written as 128+signal.
//!   - wall_s: the wall clock in seconds, a decimal with at most 3 places (`41.67`).
//!   - user_s, sys_s: user and system CPU seconds as /usr/bin/time -l printed them; non-empty, kept as written.
//!   - peak_rss_bytes: `maximum resident set size` from /usr/bin/time -l (bytes on macOS), an integer.
//!   - load_start, load_end: `sysctl -n vm.loadavg` before and after the run, braces removed (`30.12 28.40 25.01`);
//!     non-empty, kept as written.
//!   - files, nodes, edges: the index's counts after the run, integers, or `-` when the drive could not read them.
//! - A not-run line, 2 fields: `not-run <reason>`, reason non-empty: the runs could not happen (off macOS, for
//!   instance). It must then be the file's only record.
//!
//! Anything else is an error naming the 1-based line; an error about the file's end names the line after the last.
use std::str::FromStr;

use super::{side_name, ColdIndexRuns, RunRecord, Side};

/// The sides of runs 1 to 4: the interleave.
const INTERLEAVE: [Side; 4] = [Side::Fork, Side::Tessera, Side::Tessera, Side::Fork];

/// The runs or the not-run reason in `text`, or an error `line <n>: <what is wrong>`.
pub fn read_run_records(text: &str) -> Result<ColdIndexRuns, String> {
    let mut runs: Vec<RunRecord> = Vec::new();
    let mut not_run: Option<String> = None;
    let mut last = 0;
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        last = number;
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        let at = |what: String| format!("line {number}: {what}");
        match fields[0] {
            "run" if not_run.is_some() => return Err(at("a run line after the not-run line".into())),
            "run" => runs.push(read_run(&fields, runs.len()).map_err(at)?),
            "not-run" if !runs.is_empty() || not_run.is_some() => {
                return Err(at("a not-run line must be the file's only record".into()))
            }
            "not-run" => not_run = Some(read_not_run(&fields).map_err(at)?),
            first => return Err(at(format!("unknown record `{first}`"))),
        }
    }
    let end = last + 1;
    match not_run {
        Some(reason) => Ok(ColdIndexRuns::NotRun(reason)),
        None if runs.is_empty() => Err(format!("line {end}: the file has no records")),
        None if runs.len() < 4 => {
            Err(format!("line {end}: the file ends after {} run lines; Done 4 has four", runs.len()))
        }
        None => Ok(ColdIndexRuns::Ran(runs)),
    }
}

/// The run line `fields` as the run after `before` earlier runs, or what is wrong with it.
fn read_run(fields: &[&str], before: usize) -> Result<RunRecord, String> {
    if before == 4 {
        return Err("a fifth run line; Done 4 has four".into());
    }
    if fields.len() != 13 {
        return Err(format!("{} fields, a run line has 13", fields.len()));
    }
    let order: u8 = number(fields[1], "order")?;
    let side = match fields[2] {
        "fork" => Side::Fork,
        "tessera" => Side::Tessera,
        other => return Err(format!("side `{other}` is not fork or tessera")),
    };
    let (want_order, want_side) = (before + 1, INTERLEAVE[before]);
    if usize::from(order) != want_order || side != want_side {
        let want = side_name(want_side);
        return Err(format!("run {order} {} where run {want_order} {want} comes", side_name(side)));
    }
    Ok(RunRecord {
        order,
        side,
        exit: number(fields[3], "exit")?,
        wall_ms: wall_ms(fields[4])?,
        user_s: text(fields[5], "user_s")?,
        sys_s: text(fields[6], "sys_s")?,
        peak_rss_bytes: number(fields[7], "peak_rss_bytes")?,
        load_start: text(fields[8], "load_start")?,
        load_end: text(fields[9], "load_end")?,
        files: count(fields[10], "files")?,
        nodes: count(fields[11], "nodes")?,
        edges: count(fields[12], "edges")?,
    })
}

/// The reason on the not-run line `fields`, or what is wrong with it.
fn read_not_run(fields: &[&str]) -> Result<String, String> {
    match fields {
        [_, ""] => Err("the not-run reason is empty".into()),
        [_, reason] => Ok(reason.to_string()),
        _ => Err(format!("{} fields, a not-run line has 2", fields.len())),
    }
}

fn number<T: FromStr>(field: &str, name: &str) -> Result<T, String> {
    field.parse().map_err(|_| format!("{name} `{field}` is not an integer"))
}

fn text(field: &str, name: &str) -> Result<String, String> {
    match field {
        "" => Err(format!("{name} is empty")),
        _ => Ok(field.to_string()),
    }
}

fn count(field: &str, name: &str) -> Result<Option<u64>, String> {
    match field {
        "-" => Ok(None),
        _ => number(field, name).map(Some),
    }
}

/// `wall_s` in milliseconds, by integer arithmetic on its digits.
fn wall_ms(field: &str) -> Result<u64, String> {
    let bad = || format!("wall_s `{field}` is not seconds with at most 3 decimal places");
    let (whole, fraction) = field.split_once('.').unwrap_or((field, "000"));
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || !digits(fraction) || fraction.len() > 3 {
        return Err(bad());
    }
    let seconds: u64 = whole.parse().map_err(|_| bad())?;
    let millis: u64 = format!("{fraction:0<3}").parse().map_err(|_| bad())?;
    seconds.checked_mul(1000).and_then(|ms| ms.checked_add(millis)).ok_or_else(bad)
}
