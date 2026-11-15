use super::checkpoint_command::checkpoint_command;
use cli_support::UNICODE_GLYPHS;
use shared::test_support::TempDir;
use std::path::Path;

fn invoke(args: &[&str], cwd: &Path) -> (i32, String, String) {
    let args: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = checkpoint_command(&args, cwd, &UNICODE_GLYPHS, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn parse_error_goes_to_stderr() {
    assert_eq!(invoke(&["--bogus"], Path::new("/")), (1, String::new(), "error: unknown option '--bogus'\n".into()));
}

#[test]
fn help_goes_to_stdout_without_index() {
    let (code, out, err) = invoke(&["-h"], Path::new("/"));
    assert_eq!(code, 0);
    assert!(out.starts_with(&format!("Usage: {} checkpoint [options] [path]\n\n", shared::PROGRAM_NAME)));
    assert!(out.ends_with("  -h, --help  display help for command\n"));
    assert_eq!(err, "");
}

#[test]
fn rit_uninitialized_path_reports_error_and_no_stdout() {
    let tmp = TempDir::new("checkpoint-uninit");
    assert_eq!(invoke(&[], &tmp.path), (1, String::new(), format!("{} CodeGraph not initialized in {}\n", UNICODE_GLYPHS.err, tmp.path.display())));
}
