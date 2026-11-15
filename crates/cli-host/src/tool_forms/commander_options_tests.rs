use super::commander_options::commander_options;

const DECLARATIONS: [&str; 2] = ["-v, --value <v>", "--flag"];

fn scan(args: &[&str]) -> Result<Vec<(&'static str, Option<String>)>, String> {
    commander_options(&DECLARATIONS, "cmd", &args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

#[test]
fn zut_options_come_back_in_order_with_their_declarations() {
    assert_eq!(
        scan(&["--flag", "-v", "a", "--value=b"]),
        Ok(vec![("--flag", None), ("-v, --value <v>", Some("a".into())), ("-v, --value <v>", Some("b".into()))])
    );
}

#[test]
fn zut_negative_number_is_positional() {
    assert_eq!(scan(&["-1.5e3"]), Err("error: too many arguments for 'cmd'. Expected 0 arguments but got 1.".into()));
}

#[test]
fn zut_lone_dash_is_positional() {
    assert_eq!(scan(&["-"]), Err("error: too many arguments for 'cmd'. Expected 0 arguments but got 1.".into()));
}

#[test]
fn zut_first_unknown_wins_over_positionals() {
    assert_eq!(scan(&["a", "--bad", "--worse"]), Err("error: unknown option '--bad'".into()));
}

#[test]
fn zut_missing_value_fails_before_an_earlier_unknown() {
    assert_eq!(scan(&["--bad", "-v"]), Err("error: option '-v, --value <v>' argument missing".into()));
}

#[test]
fn zut_value_flag_takes_the_next_token_whatever_it_is() {
    assert_eq!(scan(&["-v", "--flag"]), Ok(vec![("-v, --value <v>", Some("--flag".into()))]));
}
