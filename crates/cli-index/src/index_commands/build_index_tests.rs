use super::build_index;
use ::cli_support::ASCII_GLYPHS;
use ::cli_support::ServeEnv;
use ::shared::test_support::TempDir;
use ::store::location::create_directory;
use ::store::location::database_path;
use ::store::location::is_initialized;

#[test]
fn rit_owner_build_is_supervised_and_verbose_reports_its_progress() {
    let tmp = TempDir::new("cli-build-index");
    std::fs::write(tmp.join("a.py"), "def alpha():\n    return 1\n").unwrap();
    create_directory(&tmp.path).unwrap();
    let env = ServeEnv { no_watchdog: Some("1".into()), ppid_poll: Some("0".into()), ..ServeEnv::default() };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let result = build_index("init", &tmp.path, &database_path(&tmp.path), true, false, &env, &ASCII_GLYPHS, &mut out, &mut err).unwrap();
    assert!(result.success); assert_eq!(result.files_indexed, 1);
    assert!(is_initialized(&tmp.path));
    assert!(String::from_utf8(out).unwrap().contains("Phase: scanning"));
    assert!(err.is_empty());
}
