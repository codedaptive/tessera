use super::key_path::key_path;

fn path(keys: &[&str], rest: &'static str) -> Option<(Vec<String>, &'static str)> {
    Some((keys.iter().map(|k| (*k).to_owned()).collect(), rest))
}

#[test]
fn zut_bare_dotted_key_and_its_rest() {
    assert_eq!(key_path("mcp_servers.codegraph]"), path(&["mcp_servers", "codegraph"], "]"));
    assert_eq!(key_path("a-b_9 = 1"), path(&["a-b_9"], "= 1"));
}

#[test]
fn zut_whitespace_around_keys_and_dots_is_skipped() {
    assert_eq!(key_path("  mcp_servers . codegraph  ] # x"), path(&["mcp_servers", "codegraph"], "] # x"));
}

#[test]
fn zut_basic_and_literal_string_keys() {
    assert_eq!(key_path("\"mcp_servers\".'codegraph'.\"a.b\"]"), path(&["mcp_servers", "codegraph", "a.b"], "]"));
    assert_eq!(key_path("'a\\b' ="), path(&["a\\b"], "="));
}

#[test]
fn zut_basic_string_escapes() {
    assert_eq!(key_path(r#""a\"b\\c" ="#), path(&["a\"b\\c"], "="));
    assert_eq!(key_path(r#""a\nb" ="#), path(&["a\\nb"], "="));
}

#[test]
fn zut_no_key_at_the_start() {
    for text in ["", "  ", "= 1", "# c", "\"open", "'open", "a.", "a. = 1", "[a]"] {
        assert_eq!(key_path(text), None, "{text:?}");
    }
}
