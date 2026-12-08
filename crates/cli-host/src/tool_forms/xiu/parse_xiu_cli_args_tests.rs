use super::parse_xiu_cli_args::parse_xiu_cli_args;
use super::xiu_cli_args::XiuCliArgs;
use super::xiu_form::XiuForm;
use serde_json::Map;

const SINGLE: XiuForm = XiuForm {
    command: "symbol",
    tool: "codegraph_symbol",
    operands: &["symbol"],
    variadic: false,
    tool_args: |_| Map::new(),
    render: |_| String::new(),
};
const VARIADIC: XiuForm = XiuForm {
    command: "changed",
    tool: "codegraph_changed",
    operands: &["paths"],
    variadic: true,
    tool_args: |_| Map::new(),
    render: |_| String::new(),
};
const TWO: XiuForm = XiuForm {
    command: "module-path",
    tool: "codegraph_module_path",
    operands: &["file", "language"],
    variadic: false,
    tool_args: |_| Map::new(),
    render: |_| String::new(),
};

fn parsed(operands: &[&str], path: Option<&str>, json: bool) -> Result<XiuCliArgs, String> {
    Ok(XiuCliArgs { operands: operands.iter().map(|s| s.to_string()).collect(), path: path.map(Into::into), json })
}

#[test]
fn zut_parse_xiu_cli_args() {
    let rows: [(&XiuForm, &[&str], Result<XiuCliArgs, String>); 17] = [
        (&SINGLE, &["alpha"], parsed(&["alpha"], None, false)),
        (&SINGLE, &["alpha", "-p", "repo", "--json"], parsed(&["alpha"], Some("repo"), true)),
        (&SINGLE, &["--path", "repo", "alpha"], parsed(&["alpha"], Some("repo"), false)),
        (&SINGLE, &["--path=repo", "alpha"], parsed(&["alpha"], Some("repo"), false)),
        (&SINGLE, &["-p", "old", "alpha", "--path", "new"], parsed(&["alpha"], Some("new"), false)),
        (&SINGLE, &["--", "--json"], parsed(&["--json"], None, false)),
        (&VARIADIC, &["b.ts", "a.ts", "--json", "--", "-p", "c.ts"], parsed(&["b.ts", "a.ts", "-p", "c.ts"], None, true)),
        (&VARIADIC, &["one.ts"], parsed(&["one.ts"], None, false)),
        (&SINGLE, &[], Err("error: missing required argument 'symbol'".into())),
        (&VARIADIC, &["--json"], Err("error: missing required argument 'paths'".into())),
        (&SINGLE, &["a", "b"], Err("error: too many arguments for 'symbol'. Expected 1 argument but got 2.".into())),
        (&SINGLE, &["a", "--bogus"], Err("error: unknown option '--bogus'".into())),
        (&SINGLE, &["a", "-p"], Err("error: option '-p, --path <path>' argument missing".into())),
        (&TWO, &["src/a.rs", "rust"], parsed(&["src/a.rs", "rust"], None, false)),
        (&TWO, &["src/a.rs"], Err("error: missing required argument 'language'".into())),
        (&TWO, &[], Err("error: missing required argument 'file'".into())),
        (
            &TWO,
            &["a", "b", "c"],
            Err("error: too many arguments for 'module-path'. Expected 2 arguments but got 3.".into()),
        ),
    ];
    for (form, args, want) in rows {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        assert_eq!(parse_xiu_cli_args(form, &argv), want, "{} {args:?}", form.command);
    }
}
