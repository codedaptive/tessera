//! `CppBraceScopes::new`: the tail of the fork's `scanCppBraceScopes`, from the braces read to the answers.

use std::collections::{HashMap, HashSet};

use super::{CppBraceScopes, NestedIntervals};

impl CppBraceScopes {
    /// The scopes of `view` (the text scanned), from each `{` offset's first `}` (`closes`), the named namespaces'
    /// `{` offsets with their names as written (`named`), and the `{` offsets of every namespace, named or not. The
    /// intervals are added by opening offset; one that crosses another is left out, as in the fork.
    pub(crate) fn new(view: &[u8], closes: HashMap<usize, usize>, mut named: Vec<(usize, String)>, namespace_braces: &HashSet<usize>) -> Self {
        named.sort_by_key(|n| n.0);
        let mut namespaces = NestedIntervals::new();
        for (brace, name) in named {
            if let Some(&close) = closes.get(&brace) {
                namespaces.add(brace, close, name);
            }
        }
        let mut braces: Vec<(usize, usize)> = closes.iter().map(|(&o, &c)| (o, c)).collect();
        braces.sort_unstable();
        let mut scopes = NestedIntervals::new();
        for (brace, close) in braces {
            scopes.add(brace, close, namespace_braces.contains(&brace));
        }
        let mut line_starts = vec![0];
        line_starts.extend(view.iter().enumerate().filter(|(_, &b)| b == b'\n').map(|(k, _)| k + 1));
        Self { closes, namespaces, scopes, line_starts }
    }
}
