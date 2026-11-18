//! The component node of a wrapper-declared React component and the code it owns
//! (f2b04c92 tree-sitter.ts:2549-2680).

use super::{is_styled_tag, REACT_COMPONENT_HOCS};
use crate::tree_sitter::ExtractedNodeIndex;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::NodeExtra;
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Named by and spanning the declarator. An inline render function's body is walked under the component;
    /// without one the wrapper itself is walked, its library chain and wrapped component excluded.
    pub(crate) fn extract_react_component_node(
        &mut self,
        name: &str,
        declarator: Node,
        inner: Option<Node>,
        extra: NodeExtra,
    ) -> Option<ExtractedNodeIndex> {
        let index = self.create_node(NodeKind::Component, name, declarator, extra)?;
        self.push_scope(self.result.nodes[index].id.clone());
        match inner {
            Some(inner) => self.walk_render_function(inner),
            None => {
                if let Some(value) = declarator.child_by_field_name("value") {
                    self.walk_component_wrapper(value);
                }
            }
        }
        self.pop_scope();
        Some(index)
    }

    fn walk_render_function(&mut self, function: Node) {
        let body = self
            .extractor
            .hooks()
            .resolve_body(function, self.extractor.body_field())
            .or_else(|| function.child_by_field_name(self.extractor.body_field()));
        self.visit_parameter_defaults(function, body);
        if let Some(body) = body {
            self.visit_function_body(body, "");
        }
    }

    /// Templates, `.attrs()` arguments, style functions and a `memo` comparator are the component's code; the
    /// `styled`/`memo` chain names no project code, a type argument read as comparisons is a type, and the
    /// wrapped component is rendered, not passed as a value.
    fn walk_component_wrapper(&mut self, link: Node) {
        match link.kind() {
            "binary_expression" => {
                let end = |field: &str| {
                    let mut operand = Some(link);
                    while let Some(next) = operand.filter(|n| n.kind() == "binary_expression") {
                        operand = next.child_by_field_name(field);
                    }
                    operand
                };
                if let Some(tag) = end("left") {
                    self.walk_component_wrapper(tag);
                }
                if let Some(template) = end("right") {
                    self.visit_function_body(template, "");
                }
            }
            "call_expression" => self.walk_wrapper_call(link),
            "member_expression" | "subscript_expression" => {
                if let Some(object) = link.child_by_field_name("object") {
                    self.walk_component_wrapper(object);
                }
            }
            "non_null_expression" | "parenthesized_expression" | "instantiation_expression" => {
                if let Some(inner) = link.child_by_field_name("function").or_else(|| link.named_child(0)) {
                    self.walk_component_wrapper(inner);
                }
            }
            _ => {}
        }
    }

    fn walk_wrapper_call(&mut self, call: Node) {
        let callee = call.child_by_field_name("function");
        if let Some(callee) = callee {
            self.walk_component_wrapper(callee);
        }
        let Some(args) = call.child_by_field_name("arguments") else {
            return;
        };
        // A tagged template's argument is its template: the styles.
        if args.kind() != "arguments" {
            self.visit_function_body(args, "");
            return;
        }
        let callee_text = callee.map_or("", |c| self.walk_source().node_text(c));
        let root = callee_text == "styled" || REACT_COMPONENT_HOCS.contains(&callee_text);
        let base = args
            .named_child(0)
            .filter(|first| root && matches!(first.kind(), "identifier" | "member_expression"));
        let mut cursor = args.walk();
        let arguments: Vec<Node> = args.named_children(&mut cursor).collect();
        for (i, arg) in arguments.into_iter().enumerate() {
            if base.is_some_and(|b| self.layer.start_byte(b) == self.layer.start_byte(arg)) {
                continue;
            }
            if root && i == 0 && arg.kind() == "call_expression" && self.is_component_wrapper_call(arg) {
                self.walk_component_wrapper(arg);
            } else if matches!(arg.kind(), "arrow_function" | "function_expression") {
                self.walk_render_function(arg);
            } else {
                self.visit_function_body(arg, "");
            }
        }
        self.capture_wrapper_argument_refs(args, base);
    }

    fn is_component_wrapper_call(&self, call: Node) -> bool {
        call.child_by_field_name("function").is_some_and(|callee| {
            let text = self.walk_source().node_text(callee);
            is_styled_tag(text) || REACT_COMPONENT_HOCS.contains(&text)
        })
    }

    /// Function-as-value candidates among the wrapper's arguments, from the component; the wrapped component
    /// (`base`) is what the component renders, so its candidate is dropped.
    fn capture_wrapper_argument_refs(&mut self, args: Node, base: Option<Node>) {
        let before = self.dependencies.candidates.len();
        self.capture_fn_refs(args);
        let Some(base) = base else {
            return;
        };
        let at = self.position(self.layer.start_position(base).row, self.layer.start_byte(base));
        let mut index = 0;
        self.dependencies.candidates.retain(|candidate| {
            index += 1;
            index <= before || (candidate.reference.line, candidate.reference.column) != at
        });
    }
}
