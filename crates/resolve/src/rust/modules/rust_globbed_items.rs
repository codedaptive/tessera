//! `rust_globbed_items`: the items of a name that globs bring in.

use std::collections::HashSet;

use super::rust_module::RustModule;
use super::rust_module_items::rust_module_items;
use super::rust_module_within::rust_module_within;
use super::rust_walk_modules::rust_walk_modules;
use super::walked::Walked;
use crate::resolve::rust::uses::RustUsePath;
use crate::resolve::rust::RustCx;
use crate::shared::Node;

/// The items named `name` that `globs` bring in, each walked from the module `from_of` gives for it (the fork's
/// `rustGlobbedItems`): what the module a glob names lets the importer see, all of it from inside (`use super::*`),
/// its public part from anywhere else. A glob that brings the name in settles it (two globs bringing in two items of
/// one name don't compile), so one the walk cannot follow (dioxus's `elements::prelude::*`, a macro's module) matters
/// only when none does: then the answer is `None`.
pub(crate) fn rust_globbed_items(
    globs: &[RustUsePath],
    from_of: &dyn Fn(&RustUsePath) -> RustModule,
    name: &str,
    cx: RustCx,
    seen: &mut HashSet<String>,
) -> Option<Vec<Node>> {
    let mut found = Vec::new();
    let mut unknown = false;
    for g in globs {
        let from = from_of(g);
        let items = match rust_walk_modules(&g.segs, &from, cx, 0) {
            Some(Walked::Outside) => continue,
            Some(Walked::Module(module)) => {
                let outside = !rust_module_within(&from, &module, cx);
                rust_module_items(&module, name, cx, seen, outside)
            }
            None => None,
        };
        match items {
            Some(items) => found.extend(items),
            None => unknown = true,
        }
    }
    (!found.is_empty() || !unknown).then_some(found)
}
