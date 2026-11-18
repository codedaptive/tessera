use super::parse_uninstall_args::parse_uninstall_args;

fn args(values: &[&str]) -> Vec<String> { values.iter().map(|v| (*v).to_owned()).collect() }

#[test]
fn zut_flags_and_unknown_option() {
    let opts = parse_uninstall_args(&args(&[])).ok().unwrap();
    assert!(!opts.yes && !opts.help);
    for (input, yes, help) in [(vec!["-y"], true, false), (vec!["--yes", "-h"], true, true), (vec!["--help"], false, true)] {
        let opts = parse_uninstall_args(&args(&input)).ok().unwrap();
        assert_eq!((opts.yes, opts.help), (yes, help));
    }
    assert_eq!(parse_uninstall_args(&args(&["--force"])).err().unwrap(), "unknown option '--force'");
}
