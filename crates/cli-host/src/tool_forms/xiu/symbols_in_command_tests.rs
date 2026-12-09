//! `symbols-in`'s missing-operand refusal through its command function, answered before any server contact; the
//! other refusal wordings are `parse_xiu_cli_args_tests.rs`'s. Its answers through the server
//! are the integration tests in crates/tessera/tests/cli/xiu_commands.rs.

use super::symbols_in_command::symbols_in_command;
use cli_support::ASCII_GLYPHS;
use shared::test_support::TempDir;

#[test]
fn zut_symbols_in_command_refuses_a_missing_file() {
    let cwd = TempDir::new("cli-xiu-symbols-in-refusals");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = symbols_in_command(&[], &cwd.path, &ASCII_GLYPHS, &mut out, &mut err);
    let got = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
    assert_eq!(got, (1, String::new(), "error: missing required argument 'file'\n".to_string()));
}
