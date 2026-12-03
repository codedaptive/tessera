// Python walker cases from the fork at 4fdda779 (languages/python.ts:4-87). They run the whole walker, so they
// are integration tests.
use super::PythonExtractor;
use crate::tree_sitter::extract_tree_sitter;

mod integration {
    use super::*;

    #[test]
    fn zit_definitions_are_python_functions_classes_and_methods() {
        let source = "class Worker:\n    def run(self, item):\n        return item\n\ndef combine(a, b) -> int:\n    return a\n";
        let result = extract_tree_sitter("w.py", source, &PythonExtractor);
        let symbols: Vec<_> = result.nodes.iter().filter(|n| n.kind != ::shared::NodeKind::File)
            .map(|n| (n.kind.as_str(), n.qualified_name.as_str(), n.language.as_str(), n.signature.as_deref())).collect();
        assert_eq!(symbols, [
            ("class", "Worker", "python", None),
            ("method", "Worker::run", "python", Some("(self, item)")),
            ("function", "combine", "python", Some("(a, b) -> int")),
        ]);
    }
}
