//! The text Done 4's step prints and writes as its verdict.
use super::{seconds_text, side_name, ColdIndexRuns, RunRecord, Side};
use crate::done::RuleOutcome;

/// The fork's environment for every run, named once beside its walls. Telemetry, Do Not Track and the update check
/// stay off on both sides; on the fork these variables are its one non-default, and Tessera reads none of them, so
/// the line never labels Tessera's walls.
const FORK_SETTINGS: &str = "done-4 fork settings: CODEGRAPH_TELEMETRY=0 DO_NOT_TRACK=1 CODEGRAPH_NO_UPDATE_CHECK=1 \
                             (telemetry, Do Not Track and the update check off, the fork's one non-default; \
                             Tessera reads none of them)\n";

/// For Ran: one `done-4 run ...` line per run, the `done-4 wall: tessera <T> s, fork <F> s` totals, the
/// `done-4 fork settings: ...` line naming the fork's environment variables, the verdict
/// `done-4 cold index: PASS`, `FAIL: <why>` or `NOT RUN: <why>`, then the summary
/// `done-4: judged <r> runs, <p> PASS, <f> FAIL, <n> NOT RUN`. For NotRun: the verdict and the summary, 0 runs.
pub fn render_done_4(runs: &ColdIndexRuns, outcome: &RuleOutcome) -> String {
    let mut text = String::new();
    let mut judged = 0;
    if let ColdIndexRuns::Ran(records) = runs {
        judged = records.len();
        records.iter().for_each(|run| text.push_str(&run_line(run)));
        let total =
            |side: Side| seconds_text(records.iter().filter(|run| run.side == side).map(|run| run.wall_ms).sum());
        text.push_str(&format!("done-4 wall: tessera {} s, fork {} s\n", total(Side::Tessera), total(Side::Fork)));
        text.push_str(FORK_SETTINGS);
    }
    let (said, counts) = match outcome {
        RuleOutcome::Pass => ("PASS".to_string(), (1, 0, 0)),
        RuleOutcome::Fail(why) => (format!("FAIL: {why}"), (0, 1, 0)),
        RuleOutcome::NotRun(why) => (format!("NOT RUN: {why}"), (0, 0, 1)),
    };
    let (passed, failed, not_run) = counts;
    text.push_str(&format!("done-4 cold index: {said}\n"));
    text.push_str(&format!("done-4: judged {judged} runs, {passed} PASS, {failed} FAIL, {not_run} NOT RUN\n"));
    text
}

fn run_line(run: &RunRecord) -> String {
    let count = |n: Option<u64>| n.map_or_else(|| "-".to_string(), |n| n.to_string());
    format!(
        "done-4 run {} {}: exit {}, wall {} s, user {} s, sys {} s, peak RSS {} bytes, load {} -> {}, files {}, \
         nodes {}, edges {}\n",
        run.order,
        side_name(run.side),
        run.exit,
        seconds_text(run.wall_ms),
        run.user_s,
        run.sys_s,
        run.peak_rss_bytes,
        run.load_start,
        run.load_end,
        count(run.files),
        count(run.nodes),
        count(run.edges),
    )
}
