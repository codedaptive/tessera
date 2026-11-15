use super::sync_exchange::sync_exchange;
use super::SyncRouteOutcome;
use serde_json::{json, Value};
use std::io::{self, Cursor, Write};
use std::path::Path;

fn exchange(input: &str) -> SyncRouteOutcome {
    sync_exchange(Cursor::new(input.as_bytes()), Vec::new(), Path::new("/r"))
}

#[test]
fn zut_sends_control_client_hello_and_sync_request() {
    let mut output = Vec::new();
    let answer = sync_exchange(Cursor::new(b"{\"id\":\"sync\",\"result\":{\"routed\":true}}\n"), &mut output, Path::new("/r"));
    assert_eq!(answer, SyncRouteOutcome::Synced);
    let lines: Vec<Value> = std::str::from_utf8(&output).unwrap().lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(lines, vec![json!({"codegraph_client":1,"control":1,"pid":std::process::id(),"hostPid":null}),json!({"jsonrpc":"2.0","id":"sync","method":"codegraph/indexWrite","params":{"op":"sync","root":"/r"}})]);
}

#[test]
fn zut_routed_reply_is_synced() {
    assert_eq!(exchange("{\"id\":\"sync\",\"result\":{\"routed\":true}}\n"), SyncRouteOutcome::Synced);
}

#[test]
fn zut_not_routed_preserves_reason() {
    assert_eq!(exchange("{\"id\":\"sync\",\"result\":{\"routed\":false,\"reason\":\"stopped\"}}\n"), SyncRouteOutcome::NotRouted("stopped".into()));
}

#[test]
fn zut_not_routed_without_reason_has_default() {
    assert_eq!(exchange("{\"id\":\"sync\",\"result\":{\"routed\":false}}\n"), SyncRouteOutcome::NotRouted("the server did not route the sync".into()));
}

#[test]
fn zut_skips_notifications_and_other_ids() {
    assert_eq!(exchange("{\"method\":\"codegraph/indexWriteEvent\"}\n{\"id\":\"other\",\"result\":{\"routed\":false}}\n{\"id\":\"sync\",\"result\":{\"routed\":true}}\n"), SyncRouteOutcome::Synced);
}

#[test]
fn zut_lock_unavailable_error_is_contention() {
    assert_eq!(exchange("{\"id\":\"sync\",\"error\":{\"message\":\"held\",\"data\":{\"errorName\":\"LockUnavailableError\"}}}\n"), SyncRouteOutcome::LockContended("held".into()));
}

#[test]
fn zut_other_error_names_are_failures() {
    assert_eq!(exchange("{\"id\":\"sync\",\"error\":{\"message\":\"boom\",\"data\":{\"errorName\":\"Error\"}}}\n"), SyncRouteOutcome::Failed("boom".into()));
}

#[test]
fn zut_error_without_data_is_failure() {
    assert_eq!(exchange("{\"id\":\"sync\",\"error\":{\"message\":\"boom\"}}\n"), SyncRouteOutcome::Failed("boom".into()));
}

#[test]
fn zut_eof_before_reply_is_failure() {
    assert_eq!(exchange(""), SyncRouteOutcome::Failed("the CodeGraph server closed the connection before the sync finished".into()));
}

#[test]
fn zut_malformed_line_is_failure() {
    assert_eq!(exchange("not json\n"), SyncRouteOutcome::Failed("the CodeGraph server closed the connection before the sync finished".into()));
}

struct FailingWriter;
impl Write for FailingWriter {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> { Err(io::Error::other("write failed")) }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

#[test]
fn zut_write_failure_is_failure() {
    assert_eq!(sync_exchange(Cursor::new(b""), FailingWriter, Path::new("/r")), SyncRouteOutcome::Failed("the CodeGraph server closed the connection before the sync finished".into()));
}
