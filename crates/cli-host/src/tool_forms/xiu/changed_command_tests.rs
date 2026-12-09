//! `changed`'s missing-operand refusal through its command function, answered before any server contact; the other
//! refusal wordings are `parse_xiu_cli_args_tests.rs`'s. Its answers through the server
//! are the integration tests in crates/tessera/tests/cli/xiu_commands.rs.

use super::changed_command::changed_command;
use cli_support::ASCII_GLYPHS;
use shared::test_support::TempDir;

#[test]
fn zut_changed_command_refuses_missing_paths() {
    let cwd = TempDir::new("cli-xiu-changed-refusals");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = changed_command(&[], &cwd.path, &ASCII_GLYPHS, &mut out, &mut err);
    let got = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
    assert_eq!(got, (1, String::new(), "error: missing required argument 'paths'\n".to_string()));
}
