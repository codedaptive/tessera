use crate::file_at_revision_reply::file_at_revision_reply;
use crate::git_reply::GitReply;
use crate::VcsError;

#[test]
fn file_at_revision_reply_preserves_text_and_whitespace() {
    assert_eq!(file_at_revision_reply(GitReply::Ok(b"  first\nsecond\n".to_vec())), Ok(Some("  first\nsecond\n".into())));
    assert_eq!(file_at_revision_reply(GitReply::Ok(vec![])), Ok(Some(String::new())));
}

#[test]
fn file_at_revision_reply_decodes_invalid_utf8_lossily() {
    assert_eq!(file_at_revision_reply(GitReply::Ok(vec![0xff, 0xfe, b'b', b'\n'])), Ok(Some("\u{fffd}\u{fffd}b\n".into())));
}

#[test]
fn file_at_revision_reply_rejects_output_over_64_mib() {
    assert!(matches!(file_at_revision_reply(GitReply::Ok(vec![b'x'; 64 * 1024 * 1024 + 1])), Err(VcsError::Failed(_))));
}

#[test]
fn file_at_revision_reply_keeps_output_of_exactly_64_mib() {
    let answer = file_at_revision_reply(GitReply::Ok(vec![b'x'; 64 * 1024 * 1024])).unwrap().unwrap();
    assert_eq!(answer.len(), 67_108_864);
}

#[test]
fn file_at_revision_reply_reports_missing_path() {
    assert_eq!(file_at_revision_reply(GitReply::Exit {
        status: Some(128), stderr: "fatal: path 'nope.txt' does not exist in '587f'\n".into(),
    }), Ok(None));
}

#[test]
fn file_at_revision_reply_reports_file_only_on_disk() {
    assert_eq!(file_at_revision_reply(GitReply::Exit {
        status: Some(128), stderr: "fatal: path 'c.txt' exists on disk, but not in '587f'\n".into(),
    }), Ok(None));
}

#[test]
fn file_at_revision_reply_reports_path_present_one_folder_deeper() {
    assert_eq!(file_at_revision_reply(GitReply::Exit {
        status: Some(128),
        stderr: "fatal: path 'sub/sub/a.txt' exists, but not 'sub/a.txt'\n\
                 hint: Did you mean '29f3:sub/sub/a.txt' aka '29f3:./sub/a.txt'?\n".into(),
    }), Ok(None));
}

#[test]
fn file_at_revision_reply_missing_messages_require_status_128() {
    for stderr in [
        "path 'x' does not exist in 'abcd'",
        "path 'x' exists on disk, but not in 'abcd'",
        "path 'x' exists, but not 'y'",
    ] {
        for status in [Some(1), None] {
            assert_eq!(file_at_revision_reply(GitReply::Exit { status, stderr: stderr.into() }), Err(VcsError::Failed(stderr.into())));
        }
    }
}

#[test]
fn file_at_revision_reply_reports_not_a_working_copy() {
    assert_eq!(file_at_revision_reply(GitReply::Exit {
        status: Some(128), stderr: "fatal: not a git repository\n".into(),
    }), Err(VcsError::NotAWorkingCopy));
}

#[test]
fn file_at_revision_reply_reports_other_errors_with_trimmed_stderr() {
    assert_eq!(file_at_revision_reply(GitReply::Exit {
        status: Some(128), stderr: "fatal: invalid object name 'deadbeef'.\n".into(),
    }), Err(VcsError::Failed("fatal: invalid object name 'deadbeef'.".into())));
}

#[test]
fn file_at_revision_reply_preserves_unavailable() {
    assert_eq!(file_at_revision_reply(GitReply::Unavailable), Err(VcsError::Unavailable));
}
