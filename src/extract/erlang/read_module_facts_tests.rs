use super::{read_module_facts, test_support::with_root};

#[test]
fn a_shallow_scan_reads_quoted_exports_and_both_static_server_macro_shapes() {
    let source =
        "-module(m). -export(['quoted'/2]). -define(SELF, ?MODULE). -define(OTHER, remote).";
    with_root(source, |root| {
        let facts = read_module_facts(root, source, "src/m.erl");
        assert!(facts.exports.contains("quoted/2"));
        assert_eq!(
            facts.server_macros.get("SELF").map(String::as_str),
            Some("m")
        );
        assert_eq!(
            facts.server_macros.get("OTHER").map(String::as_str),
            Some("remote")
        );
        assert!(!facts.export_all);
    });
}
