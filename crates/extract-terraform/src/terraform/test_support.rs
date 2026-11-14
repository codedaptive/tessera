//! Test-only Terraform extraction and syntax access through the real grammar and the shared walker.

use super::TerraformExtractor;
use ::extract_base::tree_sitter::extract_tree_sitter;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::shared::ExtractionResult;
use ::shared::Node;
use ::shared::UnresolvedReference;

pub fn run(path: &str, source: &str) -> ExtractionResult {
    extract_tree_sitter(path, source, &TerraformExtractor)
}
pub fn ref_names(result: &ExtractionResult) -> Vec<&str> {
    result
        .unresolved_references
        .iter()
        .map(|r| r.reference_name.as_str())
        .collect()
}
pub fn reference<'a>(result: &'a ExtractionResult, name: &str) -> &'a UnresolvedReference {
    result
        .unresolved_references
        .iter()
        .find(|r| r.reference_name == name)
        .unwrap_or_else(|| panic!("missing ref {name}: {:?}", ref_names(result)))
}
pub fn qualified<'a>(result: &'a ExtractionResult, qualified_name: &str) -> &'a Node {
    result
        .nodes
        .iter()
        .find(|n| n.qualified_name == qualified_name)
        .unwrap_or_else(|| panic!("missing {qualified_name}: {:?}", result.nodes))
}
/// Parses `source` and hands `f` the first named node of `kind` in pre-order.
pub fn with_first<T>(source: &str, kind: &str, f: impl FnOnce(::tree_sitter::Node) -> T) -> T {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&TerraformExtractor.grammar()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        if node.kind() == kind {
            return f(node);
        }
        let mut cursor = node.walk();
        let children: Vec<_> = node.named_children(&mut cursor).collect();
        stack.extend(children.into_iter().rev());
    }
    panic!("no {kind} in {source}")
}
