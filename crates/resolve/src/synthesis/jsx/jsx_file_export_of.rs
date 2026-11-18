//! `JsxFile::export_of`: the component a module exports under a name (4fdda779 callback-synthesizer.ts:2590-2602).

use std::collections::BTreeSet;

use ::shared::Node;

use crate::synthesis::react_component::exported_component;

use super::jsx_file::JsxFile;

impl JsxFile<'_> {
    /// The node `exported_component` names for `module`'s `exported` export, read once per module and export for
    /// the whole pass, through the pass's one project config.
    pub(super) fn export_of(&self, module: &str, exported: &str) -> Option<Node> {
        let key = (module.to_string(), exported.to_string());
        if let Some(node) = self.exports.borrow().get(&key) {
            return node.clone();
        }
        let node = exported_component(module, exported, self.ctx, self.cfg, &BTreeSet::new(), None)
            .and_then(|id| self.ctx.get_node_by_id(&id));
        self.exports.borrow_mut().insert(key, node.clone());
        node
    }
}
