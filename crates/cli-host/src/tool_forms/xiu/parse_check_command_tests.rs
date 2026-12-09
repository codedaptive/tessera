//! `parse-check`'s refusals through its command function, answered before any server contact: a missing operand
//! before stdin is read, and a failed stdin read. Its answers through the server are the integration
//! test `zit_xiu_parse_check_reports_stdin_content` in crates/tessera/tests/cli/xiu_commands.rs.

use super::parse_check_command::parse_check_command;
use cli_support::ASCII_GLYPHS;
use shared::test_support::TempDir;
use std::io::{self, Read};

/// A stdin whose every read fails with "stdin is closed".
struct FailingStdin;

impl Read for FailingStdin {
    fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::other("stdin is closed"))
    }
}

#[test]
fn zut_parse_check_command() {
    let cwd = TempDir::new("cli-xiu-parse-check-refusals");
    let rows: [(&[&str], (i32, &str, &str)); 2] = [
        (&[], (1, "", "error: missing required argument 'path'\n")),
        (&["a.rs"], (1, "", "✗ cannot read stdin: stdin is closed\n")),
    ];
    for (words, want) in rows {
        let args: Vec<String> = words.iter().map(|word| word.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = parse_check_command(&args, &cwd.path, &ASCII_GLYPHS, &mut FailingStdin, &mut out, &mut err);
        let got = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
        assert_eq!((got.0, got.1.as_str(), got.2.as_str()), want, "{words:?}");
    }
}
