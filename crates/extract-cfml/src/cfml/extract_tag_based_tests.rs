//! A tag-based file end to end (a zone integration test: its blocks and expressions run the walker).

mod integration {
    use super::super::test_support::{nodes, refs};
    use super::super::CfmlExtractor;
    use ::shared::{EdgeKind, Language, NodeKind};

    #[test]
    fn zit_a_tag_based_file_gets_its_file_node_tag_symbols_and_expression_calls() {
        let source = "<cfcomponent>\n<cffunction name=\"a\">\n<cfset b()>\n</cffunction>\n</cfcomponent>\n";
        let mut extractor = CfmlExtractor::new("m/Svc.cfc", source, Language::Cfml, 0);
        extractor.extract_tag_based();
        assert_eq!(
            nodes(&extractor),
            [(NodeKind::File, "m/Svc.cfc", 1, 6), (NodeKind::Class, "m/Svc.cfc::Svc", 1, 5), (NodeKind::Method, "Svc::a", 2, 4)]
        );
        assert_eq!(refs(&extractor, EdgeKind::Calls), [("b", "Svc::a", 3)]);
        assert!(extractor.result.errors.is_empty());
    }
}
