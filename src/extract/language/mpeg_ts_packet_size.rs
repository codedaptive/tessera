//! `MPEG_TS_PACKET_SIZE`: the size of one MPEG transport-stream packet.

/// An MPEG transport stream is fixed 188-byte packets, each opening with the sync byte.
pub(super) const MPEG_TS_PACKET_SIZE: usize = 188;
