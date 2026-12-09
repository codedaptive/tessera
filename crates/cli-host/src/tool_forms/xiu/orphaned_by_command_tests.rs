//! `orphaned-by`'s missing-operand refusal through its command function, answered before any server contact; the
//! other refusal wordings are `parse_xiu_cli_args_tests.rs`'s. Its answers through the server
//! are the integration tests in crates/tessera/tests/server/xiu_part_b.rs.

use super::orphaned_by_command::orphaned_by_command;
use cli_support::ASCII_GLYPHS;
use shared::test_support::TempDir;

#[test]
fn zut_orphaned_by_command_refuses_missing_symbols() {
    let cwd = TempDir::new("cli-xiu-orphaned-by-refusals");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = orphaned_by_command(&[], &cwd.path, &ASCII_GLYPHS, &mut out, &mut err);
    let got = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
    assert_eq!(got, (1, String::new(), "error: missing required argument 'symbols'\n".to_string()));
}
