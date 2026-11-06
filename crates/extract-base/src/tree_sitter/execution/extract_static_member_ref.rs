//! Static-member and value reads, `Enum.value`, `Type.CONST`, `Foo::BAR` (f2b04c92 tree-sitter.ts:6737-6845).

use super::super::ExtractorContext;
use super::{dart_misparsed_generic_call, peel_swift_call_wrappers};
use ::shared::EdgeKind;
use ::shared::Language;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Member-value reads need their own references because the body walker also links calls. Emits a `references`
    /// ref to the capitalized receiver where it is written, in the languages whose types are capitalized by
    /// convention. An access that is a call's callee is skipped: the call is already linked. `parent` is the walk's
    /// parent, absent at a body's root.
    pub(crate) fn extract_static_member_ref(&mut self, node: Node, parent: Option<Node>) {
        use ::shared::language::Language::*;
        let language = self.extractor.language();
        if !matches!(
            language,
            Java | Csharp | Kotlin | Swift | Scala | Dart | Php | Cpp | Rust
        ) || self.node_stack.last().is_none_or(|id| id.is_empty())
        {
            return;
        }
        let receiver = match language {
            Dart => self.dart_static_receiver(node, parent),
            Rust => self.rust_static_receiver(node, parent),
            _ => self.member_access_receiver(node, language),
        };
        if let Some((name, at)) = receiver.filter(|(name, _)| is_capitalized_name(name)) {
            self.add_ref(name, EdgeKind::References, at);
        }
    }

    /// Dart splits a member access into an identifier and a sibling `selector`: a value-read selector (no
    /// `argument_part`) reads its receiver's member, unless the receiver is a type argument of a misparsed generic call.
    fn dart_static_receiver<'tree>(
        &self,
        node: Node<'tree>,
        parent: Option<Node>,
    ) -> Option<(String, Node<'tree>)> {
        let mut cursor = node.walk();
        if node.kind() != "selector"
            || node
                .named_children(&mut cursor)
                .any(|c| c.kind() == "argument_part")
        {
            return None;
        }
        let receiver = dart_receiver_of(node).filter(|r| r.kind() == "identifier")?;
        let before = parent
            .filter(|p| p.kind() == "relational_expression")
            .and_then(|_| receiver.prev_named_sibling())
            .filter(|b| b.kind() == "relational_operator");
        if before.is_some_and(|b| dart_misparsed_generic_call(b, self.source).is_some()) {
            return None;
        }
        Some((self.source[receiver.byte_range()].to_string(), receiver))
    }

    /// A Rust variant or associated const read (`Mode::A`), matched (`Mode::D { .. } =>`) or written `Self::A` in an
    /// impl (#2328): the segment before the member, where it is written. A lowercase member is a function, a call's
    /// callee is linked by the call, and a path prefix or `use` tree names no member.
    fn rust_static_receiver<'tree>(
        &self,
        node: Node<'tree>,
        parent: Option<Node>,
    ) -> Option<(String, Node<'tree>)> {
        if !matches!(node.kind(), "scoped_identifier" | "scoped_type_identifier") {
            return None;
        }
        let parent = parent.or_else(|| node.parent())?;
        let not_member = match node.kind() {
            "scoped_type_identifier" => parent.kind() != "struct_pattern",
            _ => matches!(
                parent.kind(),
                "scoped_identifier"
                    | "scoped_type_identifier"
                    | "use_declaration"
                    | "use_list"
                    | "scoped_use_list"
                    | "use_as_clause"
                    | "use_wildcard"
            ),
        };
        let callee = parent.kind() == "call_expression"
            && parent
                .child_by_field_name("function")
                .is_some_and(|f| f.start_byte() == node.start_byte());
        if not_member || callee {
            return None;
        }
        let member = node.child_by_field_name("name")?;
        let receiver = node
            .child_by_field_name("path")
            .map(|p| match p.kind() {
                "scoped_identifier" => p.child_by_field_name("name"),
                _ => Some(p),
            })?
            .filter(|r| r.kind() == "identifier")?;
        if !self.source[member.byte_range()].starts_with(|c: char| c.is_ascii_uppercase()) {
            return None;
        }
        let text = match &self.source[receiver.byte_range()] {
            "Self" => self
                .extractor
                .hooks()
                .receiver_type(node, self.source)
                .unwrap_or_default(),
            written => written.to_string(),
        };
        Some((text, receiver))
    }

    /// The simple receiver of a member access node (`Type.X`), skipping the callee of a call. Swift binds a prefix
    /// operator to the head (`!Config.shared.isOn` is `(!Config).shared.isOn`).
    fn member_access_receiver<'tree>(
        &self,
        node: Node<'tree>,
        language: Language,
    ) -> Option<(String, Node<'tree>)> {
        let member_access = matches!(
            node.kind(),
            "field_access"
                | "member_access_expression"
                | "navigation_expression"
                | "field_expression"
                | "class_constant_access_expression"
                | "scoped_property_access_expression"
                | "qualified_identifier"
        );
        if !member_access {
            return None;
        }
        if let Some(parent) = node
            .parent()
            .filter(|p| self.extractor.call_types().contains(&p.kind()))
        {
            let callee = parent
                .child_by_field_name("function")
                .or_else(|| parent.child_by_field_name("method"))
                .or_else(|| parent.named_child(0));
            if callee.is_some_and(|c| c.start_byte() == node.start_byte()) {
                return None;
            }
        }
        let raw = node
            .child_by_field_name("object")
            .or_else(|| node.child_by_field_name("expression"))
            .or_else(|| node.child_by_field_name("scope"))
            .or_else(|| node.named_child(0))?;
        let receiver = match language {
            Language::Swift => peel_swift_call_wrappers(raw, self.source),
            _ => raw,
        };
        matches!(
            receiver.kind(),
            "identifier"
                | "type_identifier"
                | "simple_identifier"
                | "name"
                | "scoped_type_identifier"
        )
        .then(|| (self.source[receiver.byte_range()].to_string(), receiver))
    }
}

/// `/^[A-Z][A-Za-z0-9_]*$/`.
fn is_capitalized_name(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_uppercase())
        && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The receiver of a Dart member access `selector`: the node in front of it past comments, or the end of an arrow
/// body when the grammar ended the arrow in front of a generic call (languages/dart.ts:150-178).
fn dart_receiver_of(selector: Node) -> Option<Node> {
    let mut prev = selector.prev_named_sibling();
    while let Some(p) = prev.filter(|p| matches!(p.kind(), "comment" | "documentation_comment")) {
        prev = p.prev_named_sibling();
    }
    let body = prev
        .filter(|p| p.kind() == "function_expression")
        .and_then(|p| p.named_child(p.named_child_count().checked_sub(1)?))
        .filter(|b| b.kind() == "function_expression_body");
    match body {
        Some(body) => body.named_child(body.named_child_count().checked_sub(1)?),
        None => prev,
    }
}
