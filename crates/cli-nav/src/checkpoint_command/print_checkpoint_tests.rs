use super::{checkpoint_args::CheckpointArgs, print_checkpoint::print_checkpoint};
use tool_support::checkpoint::{AnswerCheckpoint, Dirty};

fn timed_out() -> AnswerCheckpoint {
    AnswerCheckpoint { head: Some("abc123".into()), dirty: Dirty::None, pending: Some(2), fresh: false, waited_ms: 5, timed_out: true, sync_error: None }
}

fn print(cp: &AnswerCheckpoint, fresh: bool, json: bool) -> (Result<i32, String>, String, String) {
    let args = CheckpointArgs { path: None, fresh, json, help: false };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let result = print_checkpoint(cp, &args, &mut out, &mut err);
    (result, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn rit_text_not_fresh_prints_both_lines_on_stdout() {
    assert_eq!(
        print(&timed_out(), true, false),
        (Ok(3), "Checkpoint: head=abc123 dirty=none pending=2 fresh=no\nNote: the index did not catch up within the time bound; 2 files are pending, and this answer may not reflect them.\n".into(), String::new())
    );
}

#[test]
fn rit_json_fresh_not_fresh_puts_note_alone_on_stderr() {
    assert_eq!(
        print(&timed_out(), true, true),
        (Ok(3), "{\"head\":\"abc123\",\"dirtyHash\":null,\"pending\":2,\"fresh\":false,\"waitedMs\":5,\"timedOut\":true}\n".into(), "Note: the index did not catch up within the time bound; 2 files are pending, and this answer may not reflect them.\n".into())
    );
}

#[test]
fn json_without_fresh_writes_no_note() {
    assert_eq!(
        print(&timed_out(), false, true),
        (Ok(3), "{\"head\":\"abc123\",\"dirtyHash\":null,\"pending\":2,\"fresh\":false,\"waitedMs\":5,\"timedOut\":true}\n".into(), String::new())
    );
}

#[test]
fn json_without_fresh_writes_dirty_hash_and_no_note() {
    let mut cp = timed_out();
    cp.dirty = Dirty::Hash("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string());
    assert_eq!(
        print(&cp, false, true),
        (Ok(3), "{\"head\":\"abc123\",\"dirtyHash\":\"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\",\"pending\":2,\"fresh\":false,\"waitedMs\":5,\"timedOut\":true}\n".into(), String::new())
    );
}

#[test]
fn rit_fresh_text_is_the_golden_line_and_exit_zero() {
    let cp = AnswerCheckpoint { head: Some("4e076e80da2779acfb84086b17f6173b0df5568e".into()), dirty: Dirty::None, pending: Some(0), fresh: true, waited_ms: 0, timed_out: false, sync_error: None };
    assert_eq!(
        print(&cp, false, false),
        (Ok(0), "Checkpoint: head=4e076e80da2779acfb84086b17f6173b0df5568e dirty=none pending=0 fresh=yes\n".into(), String::new())
    );
}
