//! `Tarjan::finish`: pops the top frame and emits its component when it is a root (the walk of find_file_cycles).

use super::frame::Frame;
use super::tarjan::Tarjan;

impl Tarjan<'_> {
    /// Pops the top frame; emits its component when it is a root, and passes its low link to its parent.
    pub(super) fn finish(&mut self) {
        let Some(Frame { id, .. }) = self.work.pop() else {
            return;
        };
        if Some(self.low[id]) == self.index[id] {
            let mut component = Vec::new();
            while let Some(popped) = self.stack.pop() {
                self.on_stack[popped] = false;
                component.push(popped);
                if popped == id {
                    break;
                }
            }
            self.components.push(component);
        }
        if let Some(parent) = self.work.last() {
            self.low[parent.id] = self.low[parent.id].min(self.low[id]);
        }
    }
}
