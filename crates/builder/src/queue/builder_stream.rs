//! `builder_stream`: the QueueKit stream the builder's jobs are written under.

use queuekit::StreamId;

/// The one stream of the queue file. QueueKit names the drain lease after it (`ccting-builder.drain.lease`), which
/// sits in the state folder beside the queue file, so it carries Ting's name too.
pub(super) fn builder_stream() -> StreamId {
    StreamId("ccting-builder".to_string())
}
