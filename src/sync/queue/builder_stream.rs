//! `builder_stream`: the QueueKit stream the builder's jobs are written under.

use queuekit::StreamId;

/// The one stream of the queue file. QueueKit names the drain lease after it (`tessera-builder.drain.lease`), so
/// it carries Tessera's name for the same reason the file does.
pub(super) fn builder_stream() -> StreamId {
    StreamId("tessera-builder".to_string())
}
