use super::has_toml_codegraph_entry::has_toml_codegraph_entry;

#[test]
fn zut_detects_only_trimmed_codegraph_table_header() {
    assert!(has_toml_codegraph_entry("  [mcp_servers.codegraph]  \ncommand = \"x\"\n"));
    assert!(!has_toml_codegraph_entry("# [mcp_servers.codegraph]\n[mcp_servers.other]\n"));
}

macro_rules! detects {
    ($name:ident, $text:expr) => {
        #[test]
        fn $name() { assert!(has_toml_codegraph_entry($text), "{}", $text); }
    };
}

detects!(zut_header_comment, "[mcp_servers.codegraph] # mine\n");
detects!(zut_header_whitespace_quoted, "[ mcp_servers . \"codegraph\" ]\n");
detects!(zut_header_quoted_keys, "[\"mcp_servers\".'codegraph']\n");
detects!(zut_subtable, "[mcp_servers.codegraph.env]\n");
detects!(zut_root_dotted_key, "mcp_servers.codegraph.command = \"x\"\n");
detects!(zut_table_inline_entry, "[mcp_servers]\ncodegraph = { command = \"x\" }\n");
detects!(zut_table_dotted_key, "[mcp_servers]\ncodegraph.command = \"x\"\n");
detects!(zut_root_inline_table, "mcp_servers = { other = {} }\n");
detects!(zut_after_multiline_array, "[mcp_servers]\nx = [\n  [\"a\"],\n]\ncodegraph = { command = \"foreign\" }\n");
detects!(zut_after_multiline_literal_string, "[mcp_servers]\ns = '''\n[x]\n'''\ncodegraph = {command = \"f\"}\n");
detects!(zut_header_unicode_escapes, "[mcp_servers.\"\\U00000063odegraph\"]\n");
detects!(zut_header_short_unicode_escape, "[\"mcp_servers\".\"\\u0063odegraph\"]\n");

#[test]
fn zut_unrelated_toml_is_not_an_entry() {
    for text in [
        "# [mcp_servers.codegraph]\n", "[mcp_servers.codegraph_other]\n", "[mcp_servers.other]\n",
        "[other.codegraph]\n", "[[mcp_servers.codegraph]]\n", "[other]\ncodegraph = \"x\"\n",
        "note = \"[mcp_servers.codegraph]\"\n", "[other]\nnote = \"\"\"\n[mcp_servers.codegraph]\n\"\"\"\n",
    ] {
        assert!(!has_toml_codegraph_entry(text), "{text}");
    }
}
