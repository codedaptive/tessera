//! `Tarjan::enter`: numbers a node and puts it on both stacks (the walk of find_file_cycles).

use super::frame::Frame;
use super::tarjan::Tarjan;

impl Tarjan<'_> {
    /// Numbers `id` and puts it on both stacks.
    pub(super) fn enter(&mut self, id: usize) {
        self.index[id] = Some(self.counter);
        self.low[id] = self.counter;
        self.counter += 1;
        self.stack.push(id);
        self.on_stack[id] = true;
        self.work.push(Frame { id, at: 0 });
    }
}
