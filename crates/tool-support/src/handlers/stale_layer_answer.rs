//! `stale_layer_answer`: the answer of a layer not yet caught up over its base's new revision.

use std::path::Path;

use ::store::{LayerState, StateRead};

use super::one_state_answer::OneStateAnswer;
use crate::completeness::{reason_details, Completeness, ReasonKind};

/// The shared answer for an index layer whose base has moved past the revision it was built over and which is not
/// caught up yet (SPEC-codegraph-server rule 11, No mixed revisions): guidance in place of entries (rule 53), read
/// from `states`, the stack's layer states, top first. Its `tail` is "The index layer for <folder> is being brought
/// up to date over its base's new revision <rev>, so it has no answer yet: call again shortly." When `judged` (the
/// answers rule 45 names), its completeness has the one `not-run` reason (rule 46) "query not run: the index layer
/// for <folder> is being brought up to date over its base's new revision <rev>"; otherwise it has none. `<rev>` is
/// the revision the base (`states[1]`, the layer directly below the top) records, the commit sync's catch-up reads
/// as the base's claim; it is the revision the top layer is brought up to date over when the top layer is the one
/// behind, and in a deeper stack whose middle layer is behind it is that layer's commit as it stands. With no base,
/// or a base that records none or an empty one, both texts
/// end at "new revision" with no `<rev>`. Used through `stale_layer_read` by tool-support's one-state reads, explore
/// and orphans. It is also the answer for the server's opener to give when a catch-up does not finish within the
/// call's time bound (the server does not call it yet); rendered with `one_state_text` or `one_state_json`, with no
/// stale files.
pub fn stale_layer_answer(folder: &Path, states: Vec<LayerState>, judged: bool) -> StateRead<OneStateAnswer> {
    let catching_up = catching_up(folder, &states);
    let tail = format!("The {catching_up}, so it has no answer yet: call again shortly.");
    let completeness = judged.then(|| {
        let mut not_run = Completeness::default();
        not_run.add(reason_details(ReasonKind::NotRun, 0, &[&format!("the {catching_up}")]));
        not_run
    });
    StateRead::Read {
        value: OneStateAnswer::Answer { body: String::new(), tail, completeness, used: Vec::new() },
        states,
    }
}

/// "index layer for <folder> is being brought up to date over its base's new revision", with " <rev>" when the base
/// records a non-empty revision.
fn catching_up(folder: &Path, states: &[LayerState]) -> String {
    let revision = match states.get(1).and_then(|base| base.recorded_revision.as_deref()) {
        Some(rev) if !rev.is_empty() => format!(" {rev}"),
        _ => String::new(),
    };
    format!(
        "index layer for {} is being brought up to date over its base's new revision{revision}",
        folder.display()
    )
}
