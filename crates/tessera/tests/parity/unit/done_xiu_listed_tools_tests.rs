use crate::done::xiu::listed_tools;

#[test]
fn zut_listed_tools() {
    for (case, stdout, want) in [
        (
            "two tools",
            r#"{"tools":[{"name":"explore","description":"d"},{"name":"symbol"}]}"#,
            Some(vec!["explore", "symbol"]),
        ),
        (
            "prefixed names, as a Ting before 0.2.0 lists them",
            r#"{"tools":[{"name":"codegraph_symbol"}]}"#,
            Some(vec!["codegraph_symbol"]),
        ),
        ("empty", r#"{"tools":[]}"#, Some(vec![])),
        ("no tools array", r#"{"result":1}"#, None),
        ("not JSON", "tools: none", None),
    ] {
        let got = listed_tools(stdout).ok();
        let want: Option<Vec<String>> = want.map(|names| names.into_iter().map(String::from).collect());
        assert_eq!(got, want, "{case}");
    }
}
