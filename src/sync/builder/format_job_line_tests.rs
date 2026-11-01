use super::{format_job_line, JobEvent};
use crate::sync::JobKind;

fn end(error: Option<&str>) -> JobEvent {
    JobEvent::End { kind: JobKind::WatchSync, root: "/p".into(), error: error.map(str::to_string) }
}

#[test]
fn start_and_end_lines_are_the_forks() {
    let start = JobEvent::Start { kind: JobKind::ColdBuild, root: "/repo".into() };
    assert_eq!(format_job_line(&start, 1_793_491_200_123), "2026-11-01T00:00:00.123Z job start cold-build /repo");
    assert_eq!(format_job_line(&end(None), 0), "1970-01-01T00:00:00.000Z job end watch-sync /p ok");
    assert_eq!(
        format_job_line(&end(Some("database is locked")), 951_782_400_000),
        "2000-02-29T00:00:00.000Z job end watch-sync /p failed: database is locked"
    );
    assert!(format_job_line(&end(None), 4_102_444_799_999).starts_with("2099-12-31T23:59:59.999Z "));
}

#[test]
fn a_failure_is_one_bounded_line() {
    let line = format_job_line(&end(Some("first\n\n  second\tthird ")), 0);
    assert!(line.ends_with("failed: first second third"), "{line}");
    let long = "x".repeat(400);
    let line = format_job_line(&end(Some(&long)), 0);
    assert!(line.ends_with(&format!("failed: {}...", "x".repeat(300))), "{line}");
    assert!(format_job_line(&end(Some(" \n")), 0).ends_with(" /p failed: "), "an empty message stays empty");
}
