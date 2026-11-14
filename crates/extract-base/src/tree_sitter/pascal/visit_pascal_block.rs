//! The Pascal statement walk: a block's calls and names (tree-sitter.ts:9723-9787).

use super::super::ExtractorContext;
use super::{pascal_named_child, PascalScope};
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Each named child of `node`, recursively, for its calls, the names it declares and the bare names it reads.
    /// With `declarations`, a child that is a declaration (`decl…`, `defProc`, `interface`, `implementation`) is
    /// visited as one; a `begin … end` block inside holds statements only. Function values are captured here, since
    /// Pascal bodies are not walked by the generic dispatch (`OnFire := Handler`, `RegisterHandler(TargetCb)`).
    pub(crate) fn visit_pascal_block(&mut self, node: Node, declarations: bool) {
        stack_guard!();
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            let kind = child.kind();
            if declarations
                && (kind.starts_with("decl") || matches!(kind, "defProc" | "interface" | "implementation"))
            {
                self.visit_node(child);
                continue;
            }
            self.capture_fn_refs(child);
            self.declare_pascal_inline(child);
            self.learn_pascal_variable(child);
            match kind {
                "exprCall" => {
                    self.extract_pascal_call(child, false);
                    if let Some(args) = pascal_named_child(child, "exprArgs") {
                        self.capture_fn_refs(args);
                    }
                }
                "exprDot" => self.visit_pascal_dot(child, node),
                "identifier" => self.extract_pascal_parenless_name(child, Some(node)),
                "with" => {
                    self.pascal.with_depth += 1;
                    self.visit_pascal_block(child, declarations);
                    self.pascal.with_depth -= 1;
                }
                "lambda" => self.visit_pascal_lambda(child, declarations),
                _ => self.visit_pascal_block(child, declarations && kind != "block"),
            }
        }
    }

    /// A statement that is a bare `exprDot` is a paren-less call (`Obj.Free;`, `TFoo.GetInstance.DoIt;`) unless it is
    /// a routine header a tree with errors parsed as one. Anywhere else a bare `exprDot` may be a field or property
    /// read: only the paren'd calls of its receiver chain are calls (`X := A(1).B.C` reads `A(1)`), and the chain is
    /// a paren-less name.
    fn visit_pascal_dot(&mut self, dot: Node, parent: Node) {
        if parent.kind() == "statement" {
            if !self.is_pascal_header_name(dot) {
                self.extract_pascal_parenless_call(dot);
            }
            return;
        }
        match dot.named_child(0) {
            Some(receiver) if receiver.kind() == "exprCall" => self.extract_pascal_receiver_call(receiver, false),
            receiver => self.extract_pascal_receiver_calls(receiver, true),
        }
        self.extract_pascal_parenless_name(dot, Some(parent));
    }

    /// An anonymous method's body, walked in a scope of its own names that keeps the enclosing routine's class and
    /// header line.
    fn visit_pascal_lambda(&mut self, lambda: Node, declarations: bool) {
        let outer = self.pascal.scopes.last();
        let class_qn = outer.and_then(|scope| scope.class_qn.clone());
        let start_line = outer.map_or(0, |scope| scope.start_line);
        let locals = self.pascal_routine_locals(lambda, false);
        self.pascal.scopes.push(PascalScope { locals, class_qn, routine: None, start_line });
        self.visit_pascal_block(lambda, declarations);
        self.pascal.scopes.pop();
    }
}
