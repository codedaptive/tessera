//! `run_install` hands its arguments to cli-host's install and uninstall commands, server's zone: repo integration
//! tests that stop at argument handling, so nothing is placed or removed on the machine running them.

mod integration {
    use super::super::run_install::run_install;

    fn args(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn rit_install_help_exits_0_before_anything_is_placed() {
        assert_eq!(run_install("install", &args(&["--help"])), 0);
    }

    #[test]
    fn rit_uninstall_help_exits_0_before_anything_is_removed() {
        assert_eq!(run_install("uninstall", &args(&["--help"])), 0);
    }

    #[test]
    fn rit_install_unknown_option_exits_1_before_anything_is_placed() {
        assert_eq!(run_install("install", &args(&["--bogus"])), 1);
    }
}
