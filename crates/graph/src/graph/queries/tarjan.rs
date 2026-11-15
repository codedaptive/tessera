//! `Tarjan`: the state of find_file_cycles's iterative strongly-connected-components walk.

use super::frame::Frame;

/// The walk's state, shared by every start node.
pub(super) struct Tarjan<'a> {
    pub(super) adjacency: &'a [Vec<usize>],
    pub(super) index: Vec<Option<usize>>,
    pub(super) low: Vec<usize>,
    pub(super) on_stack: Vec<bool>,
    pub(super) stack: Vec<usize>,
    pub(super) work: Vec<Frame>,
    pub(super) counter: usize,
    pub(super) components: Vec<Vec<usize>>,
}
