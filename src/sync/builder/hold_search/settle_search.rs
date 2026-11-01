//! `settle_search`: keep a search sidecar writer after a build or a sync, or discard the sidecar it fell behind on.

use std::path::Path;

use crate::sync::{sink_warning, SearchSink};
use crate::tools::search::corpus::SearchWriter;

/// After a build or a sync: when the sidecar beside the index at `db_path` may no longer hold what the store holds
/// (`behind`: a sidecar call failed, `is_sink_warning`, or the build or sync stopped on an error after some of its
/// store commits), `writer` discards the sidecar and is dropped, so the next writer opened for the root finds none
/// and rebuilds it from the store (`open_hold_search`). Otherwise `writer` is returned to be kept. The warning is a
/// discard that failed: the sidecar is then left as it is.
pub(in crate::sync::builder) fn settle_search(
    writer: Option<SearchWriter>,
    db_path: &Path,
    behind: bool,
) -> (Option<SearchWriter>, Option<String>) {
    let Some(mut writer) = writer else {
        return (None, None);
    };
    if !behind {
        return (Some(writer), None);
    }
    (None, SearchSink::discard(&mut writer, db_path).err().map(|err| sink_warning("discard", &err)))
}
