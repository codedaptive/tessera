// Fork 4fdda779 languages/python.ts:29-52 and 76-86: the hooks read the module's docstring and hand plain
// `import` statements to the core fallback.
use super::parse_python_tests::parse;
use super::PythonExtractor;
use crate::tree_sitter::{LanguageHooks, WalkSource};

#[test]
fn zut_the_docstring_hook_reads_the_module_root() {
    let source = "\"\"\"Module guide.\"\"\"\n";
    let tree = parse(source);
    assert_eq!(PythonExtractor.body_docstring(tree.root_node(), &WalkSource::utf8(source)).as_deref(), Some("Module guide."));
}

// This one runs the whole walker, so it is an integration test.
mod integration {
    use super::PythonExtractor;
    use crate::tree_sitter::extract_tree_sitter;
    use ::shared::NodeKind;

    #[test]
    fn zit_plain_imports_fall_back_to_the_core_and_from_imports_name_their_module() {
        let result = extract_tree_sitter("m.py", "import os\nfrom pkg.mod import x\n", &PythonExtractor);
        let imports: Vec<_> = result.nodes.iter().filter(|n| n.kind == NodeKind::Import)
            .map(|n| (n.name.as_str(), n.signature.as_deref())).collect();
        assert_eq!(imports, [("os", Some("import os")), ("pkg.mod", Some("from pkg.mod import x"))]);
    }
}
