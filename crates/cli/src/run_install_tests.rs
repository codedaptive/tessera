//! `run_install` hands its arguments to cli-host's install and uninstall commands, server's zone: repo integration
//! tests that stop at argument handling, so nothing is placed or removed on the machine running them.

mod integration {
    use super::super::run_install::run_install;

    fn run(command: &str, words: &[&str]) -> (i32, String, String) {
        let args: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run_install(command, &args, &mut out, &mut err);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    #[test]
    fn rit_install_help_prints_the_install_usage() {
        let (code, out, err) = run("install", &["--help"]);
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(out.starts_with("Usage: tessera install [options]\n"), "{out}");
    }

    #[test]
    fn rit_uninstall_help_prints_the_uninstall_usage() {
        let (code, out, err) = run("uninstall", &["--help"]);
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(out.starts_with("Usage: tessera uninstall [options]\n"), "{out}");
    }

    #[test]
    fn rit_install_unknown_option_is_refused_by_the_argument_parser() {
        let (code, out, err) = run("install", &["--bogus"]);
        assert_eq!((code, out.as_str(), err.as_str()), (1, "", "error: unknown option '--bogus'\n"));
    }
}
