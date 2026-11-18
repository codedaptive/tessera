//! `JsxFile::own_value_of`: the value the file declares under a name (4fdda779 callback-synthesizer.ts:2617-2622).

use crate::synthesis::react_component::{declared_component, DeclaredComponent};

use super::jsx_file::JsxFile;

impl JsxFile<'_> {
    /// `declared_component` for `name` in this file, read once per name, through the pass's one project config.
    pub(super) fn own_value_of(&self, name: &str) -> Option<DeclaredComponent> {
        if let Some(own) = self.own_values.borrow().get(name) {
            return own.clone();
        }
        let own = declared_component(name, self.file, self.ctx, self.cfg);
        self.own_values
            .borrow_mut()
            .insert(name.to_string(), own.clone());
        own
    }
}
