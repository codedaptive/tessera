//! `format_job_line`: a job event as a line of `builder.log` (the fork's `formatJobLine` in
//! `src/extensions/host/builder/queue.ts`).

use super::kind_name::kind_name;
use super::JobEvent;

/// How many characters of a failure the line keeps, as the fork's `oneLine`.
const MAX_ERROR_CHARS: usize = 300;

/// `<ISO8601> job start <kind> <root>` or `<ISO8601> job end <kind> <root> ok|failed: <msg>`, stamped `now_ms`
/// (milliseconds since the epoch, UTC, written as JavaScript's `toISOString` does). The message is one line: its
/// whitespace runs become single spaces, and past 300 characters it is cut and ends in `...`.
pub fn format_job_line(event: &JobEvent, now_ms: u64) -> String {
    let stamp = iso_utc(now_ms);
    match event {
        JobEvent::Start { kind, root } => format!("{stamp} job start {} {root}", kind_name(*kind)),
        JobEvent::End { kind, root, error } => {
            let end = match error {
                None => "ok".to_string(),
                Some(error) => format!("failed: {}", one_line(error)),
            };
            format!("{stamp} job end {} {root} {end}", kind_name(*kind))
        }
    }
}

/// The fork's `oneLine` (an empty message stays empty).
fn one_line(error: &str) -> String {
    let line = error.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() > MAX_ERROR_CHARS {
        return format!("{}...", line.chars().take(MAX_ERROR_CHARS).collect::<String>());
    }
    line
}

/// `YYYY-MM-DDTHH:MM:SS.mmmZ` for `ms` since the epoch, by the civil-from-days count (proleptic Gregorian).
fn iso_utc(ms: u64) -> String {
    let secs = ms / 1000;
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        rem / 3_600,
        rem % 3_600 / 60,
        rem % 60,
        ms % 1000
    )
}
