//! `macro_method_id`: the id the fork mints a macro-defined method under.

use std::collections::HashSet;

use ::kernel::ids::node_id;

/// The id of a method named `name` at `line` and `column` of `file_path`: the plain node id, or with `:column`
/// when that is taken, or with `:column:k` (k from 1) until one is free. The id is added to `taken`.
pub(crate) fn macro_method_id(file_path: &str, name: &str, line: u32, column: u32, taken: &mut HashSet<String>) -> String {
    let base = node_id(file_path, "method", name, line);
    let mut id = base.clone();
    if taken.contains(&id) {
        id = format!("{base}:{column}");
    }
    let mut k = 1;
    while taken.contains(&id) {
        id = format!("{base}:{column}:{k}");
        k += 1;
    }
    taken.insert(id.clone());
    id
}
