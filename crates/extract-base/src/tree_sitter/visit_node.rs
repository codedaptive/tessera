//! The main declaration visitor: the custom hook first, then the declaration ladder
//! (f2b04c92 tree-sitter.ts:1498-1502, 1558-1577, 2036-2044).

use super::{DispatchOutcome, ExtractorContext, HookCaptureFrame};
use ::shared::Language;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Nothing is visited once the context's cancel token is set. An error-recovered C++ file with a successful
    /// brace scan is walked in brace scopes; others dispatch directly.
    pub(crate) fn visit_node(&mut self, node: Node) {
        if self.cancel.is_set() {
            return;
        }
        stack_guard!();
        self.visit_in_cpp_brace_scope(node, |ctx| ctx.dispatch_node(node));
    }

    /// A hook that handles `node` consumed its subtree, so the subtree gets one capture-only scan that skips
    /// the initializers the hook walked (they captured their own). A declining hook's frame is discarded. A Pascal
    /// node the Pascal dispatch handles is not scanned: its walk captures its own (tree-sitter.ts:1619-1622).
    fn dispatch_node(&mut self, node: Node) {
        let extractor = self.extractor;
        self.hook_frames.push(HookCaptureFrame::default());
        let handled = extractor.hooks().visit_node(node, self);
        let frame = self.hook_frames.pop().unwrap_or_default();
        if handled {
            self.scan_fn_refs_skipping(node, 0, Some(&frame.walked));
            return;
        }
        if self.extractor.language() == Language::Pascal && self.visit_pascal_node(node) {
            return;
        }
        // A hook that visits a child does not own what the child's default dispatch walks, so enclosing hook
        // frames are set aside until this node's dispatch returns.
        let enclosing = std::mem::take(&mut self.hook_frames);
        match self.dispatch_declaration(node) {
            DispatchOutcome::ContinueChildren => self.visit_named_children(node),
            DispatchOutcome::Stop => {}
            DispatchOutcome::StopAfterCapture { walked } => {
                self.scan_fn_refs_skipping(node, 0, Some(&walked));
            }
        }
        self.hook_frames = enclosing;
    }
}
