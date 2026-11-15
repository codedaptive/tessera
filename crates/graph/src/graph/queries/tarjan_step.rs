//! `Tarjan::step`: follows the top frame's next target (the walk of find_file_cycles).

use super::tarjan::Tarjan;

impl Tarjan<'_> {
    /// Follows the top frame's next target, or finishes the frame when it has none left.
    pub(super) fn step(&mut self) {
        let Some(frame) = self.work.last_mut() else {
            return;
        };
        let id = frame.id;
        let Some(&next) = self.adjacency[id].get(frame.at) else {
            self.finish();
            return;
        };
        frame.at += 1;
        match self.index[next] {
            None => self.enter(next),
            Some(next_index) if self.on_stack[next] => self.low[id] = self.low[id].min(next_index),
            Some(_) => {}
        }
    }
}
