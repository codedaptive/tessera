use super::fake_tool::echo;
use super::ToolRegistry;

fn registry(names: &[&str]) -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    for name in names {
        registry.register(echo(name));
    }
    registry
}

#[test]
fn resolve_prefers_the_bare_name_and_falls_back_to_the_old_prefix() {
    // (case, registered names, asked name, tool found)
    let cases: [(&str, &[&str], &str, Option<&str>); 5] = [
        ("bare registered", &["parse_check"], "parse_check", Some("parse_check")),
        ("only the old name registered", &["codegraph_parse_check"], "parse_check", Some("codegraph_parse_check")),
        ("both registered: bare wins", &["codegraph_explore", "explore"], "explore", Some("explore")),
        ("neither registered", &["codegraph_node"], "parse_check", None),
        ("old name asked, only bare registered", &["explore"], "codegraph_explore", None),
    ];
    for (case, names, asked, expected) in cases {
        assert_eq!(registry(names).resolve(asked).map(|t| t.name()), expected, "{case}");
    }
}
