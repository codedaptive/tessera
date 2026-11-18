//! Native fixture mappings for the focused production-file sibling tests.

use super::super::{extract_tree_sitter, LanguageHooks};
use super::native_fixture::{ExportAncestor, Native};
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

struct GoAliases;
impl LanguageHooks for GoAliases {
    fn type_alias_kind(&self, node: Node, _: &WalkSource<'_>) -> Option<NodeKind> {
        match node.child_by_field_name("type")?.kind() {
            "struct_type" => Some(NodeKind::Struct),
            "interface_type" => Some(NodeKind::Interface),
            _ => None,
        }
    }
}

pub fn run(grammar: &'static str, language: Language, source: &str) -> ExtractionResult {
    let mut native = Native::new(grammar, language);
    match language {
        Language::Typescript | Language::Javascript => {
            native.functions = &["function_declaration"];
            native.variables = &["lexical_declaration", "variable_declaration"];
            native.aliases = &["type_alias_declaration"];
            native.classes = &["class_declaration"];
            native.properties = &["public_field_definition", "field_definition"];
            native.metadata = Box::new(ExportAncestor);
        }
        Language::Csharp => {
            native.classes = &["class_declaration"];
            native.methods = &["method_declaration"];
            native.fields = &["field_declaration"];
            native.properties = &["property_declaration"];
            native.calls = &["invocation_expression"];
        }
        Language::Php => { native.functions = &["function_definition"]; }
        Language::Dart => { native.functions = &["function_signature"]; native.aliases = &["type_alias"]; }
        Language::Go => { native.variables = &["var_declaration", "const_declaration"]; native.aliases = &["type_spec", "type_alias"]; native.hooks = Box::new(GoAliases); }
        Language::Lua => { native.variables = &["variable_declaration", "assignment_statement"]; native.calls = &["function_call"]; }
        Language::Python => { native.variables = &["assignment"]; native.calls = &["call"]; }
        Language::Swift => { native.variables = &["property_declaration"]; }
        Language::C => { native.variables = &["declaration"]; }
        Language::Rust => { native.functions = &["function_item"]; native.variables = &["const_item"]; native.aliases = &["type_item"]; }
        _ => {}
    }
    extract_tree_sitter("src/u1_sibling.fixture", source, &native)
}

pub fn with_syntax(grammar: &str, source: &str, f: impl FnOnce(Node)) {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for(grammar).unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    f(tree.root_node());
}

pub fn find<'t>(node: Node<'t>, kind: &str) -> Option<Node<'t>> {
    if node.kind() == kind { return Some(node); }
    node.named_children(&mut node.walk()).find_map(|n| find(n, kind))
}
