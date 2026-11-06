//! `BUILDER_QUEUE_FILENAME`: the queue file's name in the machine's state dir.

/// The builder queue's file in the machine's state dir (`~/.codegraph` or `CODEGRAPH_STATE_DIR`), beside the
/// server's socket and log. The builder is one process per machine, so its queue is one file per machine. The name
/// carries Tessera's, as `tessera.db` does, since CodeGraph shares the state dir; QueueKit's drain lease sits
/// beside it as `tessera-builder.drain.lease`.
pub const BUILDER_QUEUE_FILENAME: &str = "tessera-builder-queue.db";
