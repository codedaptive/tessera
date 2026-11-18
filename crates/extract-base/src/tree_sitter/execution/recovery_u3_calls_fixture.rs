//! Test-only readers and native configs shared by the recovery U3 call, construction and member-read tests. Each
//! config binds the language's own grammar; the hooks here only name and find bodies the way the pinned language
//! configs do (f2b04c92 src/extraction/tree-sitter.ts extractName 120-160), so a call test never fails on naming.

use super::native_fixture::Native;
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

fn owner_ids<'a>(result: &'a ExtractionResult, owner: &str) -> Vec<&'a str> {
    let ids: Vec<&str> = result
        .nodes
        .iter()
        .filter(|n| n.name == owner)
        .map(|n| n.id.as_str())
        .collect();
    assert_eq!(ids.len(), 1, "{owner} must be extracted exactly once before its references are read");
    ids
}

/// The references of `kind` emitted from the single node named `owner`, in emission order.
pub fn edges_in<'a>(result: &'a ExtractionResult, owner: &str, kind: EdgeKind) -> Vec<&'a str> {
    located_in(result, owner, kind).into_iter().map(|(name, _, _)| name).collect()
}

/// The references of `kind` emitted from the single node named `owner`, with line and column, in emission order.
pub fn located_in<'a>(result: &'a ExtractionResult, owner: &str, kind: EdgeKind) -> Vec<(&'a str, u32, u32)> {
    let ids = owner_ids(result, owner);
    result
        .unresolved_references
        .iter()
        .filter(|r| ids.contains(&r.from_node_id.as_str()) && r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| (r.reference_name.as_str(), r.line, r.column))
        .collect()
}

/// The pinned C/C++ name: a function_definition's `declarator`, unwrapped through pointer and reference
/// declarators to the function_declarator, then its own `declarator` (extractName 128-151).
struct CFamilyName;
impl LanguageHooks for CFamilyName {
    fn resolve_name(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        if node.kind() != "function_definition" {
            return None;
        }
        let mut declarator = node.child_by_field_name("declarator")?;
        while matches!(declarator.kind(), "pointer_declarator" | "reference_declarator") {
            declarator = declarator.child_by_field_name("declarator").or_else(|| declarator.named_child(0))?;
        }
        let name = declarator.child_by_field_name("declarator")?;
        Some(source[name.byte_range()].to_string())
    }
}

/// A C or C++ config whose functions are `function_definition`s named as the pin names them.
pub fn c_family(grammar_id: &'static str, language: Language) -> Native {
    Native {
        functions: &["function_definition"],
        hooks: Box::new(CFamilyName),
        ..Native::bound(grammar_id, language)
    }
}

/// Kotlin's grammar gives a function body no field name, so the body is its `function_body` child.
struct KotlinBody;
impl LanguageHooks for KotlinBody {
    fn resolve_body<'a>(&self, node: Node<'a>, _field: &str) -> Option<Node<'a>> {
        (0..node.named_child_count())
            .filter_map(|i| node.named_child(i))
            .find(|n| n.kind() == "function_body")
    }
}

/// A Kotlin config whose `function_declaration`s find their body.
pub fn kotlin() -> Native {
    Native {
        functions: &["function_declaration"],
        hooks: Box::new(KotlinBody),
        ..Native::bound("kotlin", Language::Kotlin)
    }
}

/// A Swift config whose `function_declaration`s are functions.
pub fn swift() -> Native {
    Native {
        functions: &["function_declaration"],
        ..Native::bound("swift", Language::Swift)
    }
}
