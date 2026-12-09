//! `module-path`'s operand refusals through its command function, answered before any server contact; the other
//! refusal wordings are `parse_xiu_cli_args_tests.rs`'s. Its answers through the server
//! are the integration tests in crates/tessera/tests/server/xiu_part_c.rs.

use super::module_path_command::module_path_command;
use cli_support::ASCII_GLYPHS;
use shared::test_support::TempDir;

#[test]
fn zut_module_path_command_refuses_missing_and_extra_operands() {
    let cwd = TempDir::new("cli-xiu-module-path-refusals");
    let rows: [(&[&str], &str); 3] = [
        (&[], "error: missing required argument 'file'\n"),
        (&["src/a.rs"], "error: missing required argument 'language'\n"),
        (
            &["src/a.rs", "rust", "extra"],
            "error: too many arguments for 'module-path'. Expected 2 arguments but got 3.\n",
        ),
    ];
    for (words, want) in rows {
        let args: Vec<String> = words.iter().map(|word| word.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = module_path_command(&args, &cwd.path, &ASCII_GLYPHS, &mut out, &mut err);
        let got = (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap());
        assert_eq!(got, (1, String::new(), want.to_string()), "{words:?}");
    }
}
