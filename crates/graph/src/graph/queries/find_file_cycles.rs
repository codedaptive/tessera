//! `find_file_cycles`: the groups of files that all reach each other through imports (the fork's
//! src/graph/file-cycles.ts at 4fdda779).

use std::collections::{BTreeSet, HashMap};

/// The strongly connected components of the file import graph `pairs` (source file, target file), each with more
/// than one file. A group is not a path: two files that import each other are a group of two, and a knot of many
/// files is one group whatever the number of loops through it. Files are in byte order inside a group; groups are
/// ordered by size, then by their first file in the fork's `localeCompare` order, so the report does not depend on
/// the order of `pairs`.
pub fn find_file_cycles(pairs: &[(String, String)]) -> Vec<Vec<String>> {
    // Byte-sorted nodes, so a node's index order is its byte order and the walk is deterministic.
    let files: Vec<&str> = pairs
        .iter()
        .flat_map(|(source, target)| [source.as_str(), target.as_str()])
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let position: HashMap<&str, usize> = files.iter().enumerate().map(|(i, f)| (*f, i)).collect();
    let mut adjacency = vec![Vec::new(); files.len()];
    for (source, target) in pairs {
        adjacency[position[source.as_str()]].push(position[target.as_str()]);
    }
    adjacency
        .iter_mut()
        .for_each(|targets| targets.sort_unstable());

    let mut groups: Vec<Vec<String>> = strong_components(&adjacency)
        .into_iter()
        .filter(|component| component.len() > 1)
        .map(|mut component| {
            component.sort_unstable();
            component
                .into_iter()
                .map(|i| files[i].to_string())
                .collect()
        })
        .collect();
    groups.sort_by(|a, b| {
        a.len()
            .cmp(&b.len())
            .then_with(|| ::shared::locale_compare(&a[0], &b[0]))
    });
    groups
}

/// One node being walked: its id and the next of its targets to follow.
struct Frame {
    id: usize,
    at: usize,
}

/// The walk's state, shared by every start node.
struct Tarjan<'a> {
    adjacency: &'a [Vec<usize>],
    index: Vec<Option<usize>>,
    low: Vec<usize>,
    on_stack: Vec<bool>,
    stack: Vec<usize>,
    work: Vec<Frame>,
    counter: usize,
    components: Vec<Vec<usize>>,
}

impl Tarjan<'_> {
    /// Numbers `id` and puts it on both stacks.
    fn enter(&mut self, id: usize) {
        self.index[id] = Some(self.counter);
        self.low[id] = self.counter;
        self.counter += 1;
        self.stack.push(id);
        self.on_stack[id] = true;
        self.work.push(Frame { id, at: 0 });
    }

    /// Follows the top frame's next target, or finishes the frame when it has none left.
    fn step(&mut self) {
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

    /// Pops the top frame; emits its component when it is a root, and passes its low link to its parent.
    fn finish(&mut self) {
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

/// Tarjan's strongly connected components (the fork's `tarjan`) of the graph whose node `i` points at `adjacency[i]`,
/// every node in exactly one component, walked from the nodes in index order and each node's targets in list order.
/// Iterative, with an explicit work stack, so a deep graph cannot overflow the call stack.
fn strong_components(adjacency: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let count = adjacency.len();
    let mut walk = Tarjan {
        adjacency,
        index: vec![None; count],
        low: vec![0; count],
        on_stack: vec![false; count],
        stack: Vec::new(),
        work: Vec::new(),
        counter: 0,
        components: Vec::new(),
    };
    for start in 0..count {
        if walk.index[start].is_some() {
            continue;
        }
        walk.enter(start);
        while !walk.work.is_empty() {
            walk.step();
        }
    }
    walk.components
}
