use super::commander_scan::commander_scan;

const DECLARATIONS: [&str; 2] = ["-v, --value <v>", "--flag"];

type Scanned = Result<(Vec<(&'static str, Option<String>)>, Vec<String>), String>;

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|s| s.to_string()).collect()
}

#[test]
fn zut_commander_scan_returns_options_and_positionals_in_order() {
    let rows: [(&str, &[&str], Scanned); 4] = [
        (
            "plain words interleaved with options",
            &["a", "--flag", "b", "-v", "x", "c"],
            Ok((vec![("--flag", None), ("-v, --value <v>", Some("x".into()))], strings(&["a", "b", "c"]))),
        ),
        (
            "lone dash and negative number",
            &["-", "-v", "1", "-5"],
            Ok((vec![("-v, --value <v>", Some("1".into()))], strings(&["-", "-5"]))),
        ),
        (
            "everything after -- including option-looking tokens",
            &["a", "--flag", "--", "--value", "-v", "b"],
            Ok((vec![("--flag", None)], strings(&["a", "--value", "-v", "b"]))),
        ),
        ("unknown option with positionals present", &["a", "--bad", "b"], Err("error: unknown option '--bad'".into())),
    ];
    for (name, args, expected) in rows {
        let got = commander_scan(&DECLARATIONS, &strings(args)).map(|scan| (scan.options, scan.positionals));
        assert_eq!(got, expected, "{name}");
    }
}
