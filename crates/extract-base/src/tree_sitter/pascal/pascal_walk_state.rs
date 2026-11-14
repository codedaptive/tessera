//! The Pascal walk's per-file state (tree-sitter.ts:895-921).

use super::{PascalRead, PascalScope, PascalTextRoutine};
use std::collections::{HashMap, HashSet};

/// Everything the Pascal paths of the walk keep between nodes of one file. Empty for every other language.
#[derive(Debug, Default)]
pub(crate) struct PascalWalkState {
    /// Lowercased routine name (bare, or dotted from the class on) to node ID, built at the first `defProc`.
    pub(crate) method_index: Option<HashMap<String, String>>,
    /// The routines and anonymous methods being walked, innermost last.
    pub(crate) scopes: Vec<PascalScope>,
    /// The routine headers of the source text, by line, read once for a broken tree's regions.
    pub(crate) text_routines: Option<Vec<PascalTextRoutine>>,
    /// The source split into lines as the fork's `split(/\r?\n/)` splits it, at the first use.
    pub(crate) source_lines: Option<Vec<String>>,
    /// Whether the file's tree has errors (the fork's `this.tree.rootNode.hasError`), read at the first use.
    pub(crate) tree_broken: Option<bool>,
    /// How many `with` bodies the walk is inside: a bare name there may be the `with` object's.
    pub(crate) with_depth: usize,
    /// Per class qualified name, the lowercased names its own data and the unit's data take.
    pub(crate) data_name_sets: HashMap<String, HashSet<String>>,
    /// Bare names read in an expression, kept until the file shows which are variables.
    pub(crate) reads: Vec<PascalRead>,
    /// Per routine class (`""`: none), the lowercased names the file assigns to or passes to `Inc`/`Dec`.
    pub(crate) assigned: HashMap<String, HashSet<String>>,
}
