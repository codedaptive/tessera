//! `noting_files`: a one-state read that notes the files its answer used, as the tokens-saved baseline's starting set.
//! No sibling test: it wraps a read of a real store. The search and node cases of
//! crates/tessera/tests/tools/tool_tokens_saved_baseline.rs and tool_tokens_saved_record.rs prove it.

use std::cell::RefCell;

use crate::handlers::OneStateAnswer;
use crate::project::IndexedProject;

/// `read`, noting into `files` the paths of each try's `Answer` `used` records, in their order; each try replaces
/// what an earlier one noted, so the settled try's paths remain. A `Failed` try leaves `files` as it is. A try over
/// an overlay layer not caught up over its base (`IndexedProject::stale_layer_states`), which is answered with the
/// catch-up guidance, notes no files.
pub fn noting_files<'a>(
    files: &'a RefCell<Vec<String>>,
    mut read: impl FnMut(&IndexedProject) -> OneStateAnswer + 'a,
) -> impl FnMut(&IndexedProject) -> OneStateAnswer + 'a {
    move |project| {
        let answer = read(project);
        if let OneStateAnswer::Answer { used, .. } = &answer {
            let noted = match project.stale_layer_states() {
                Some(_) => Vec::new(),
                None => used.iter().map(|record| record.path.clone()).collect(),
            };
            files.replace(noted);
        }
        answer
    }
}
