//! `BUILDER_QUEUE_FILENAME`: the queue file's name in the machine's state dir.

/// The builder queue's file in the machine's state dir (`$XDG_STATE_HOME/ccting` when absolute, else
/// `~/.local/state/ccting`; `CCTING_STATE_DIR` overrides), beside the server's socket and log. The builder is
/// one process per machine, so its queue is one file per machine. The name carries Ting's, as `ccting.db` does;
/// QueueKit's drain lease sits beside it as `ccting-builder.drain.lease`, named after the queue's stream id
/// (`builder_stream`).
pub const BUILDER_QUEUE_FILENAME: &str = "ccting-builder-queue.db";
