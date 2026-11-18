use super::key_line::key_line;

fn line(keys: &[&str], value: &'static str) -> Option<(Vec<String>, &'static str)> {
    Some((keys.iter().map(|k| (*k).to_owned()).collect(), value))
}

#[test]
fn zut_key_and_trimmed_value() {
    assert_eq!(key_line("  codegraph = { command = \"x\" }  "), line(&["codegraph"], "{ command = \"x\" }"));
    assert_eq!(key_line("mcp_servers . \"codegraph\".command=\"x\""), line(&["mcp_servers", "codegraph", "command"], "\"x\""));
}

#[test]
fn zut_not_a_key_line() {
    for text in ["", "   ", "# codegraph = 1", "[mcp_servers]", "\"a\",", "codegraph", "]"] {
        assert_eq!(key_line(text), None, "{text:?}");
    }
}
