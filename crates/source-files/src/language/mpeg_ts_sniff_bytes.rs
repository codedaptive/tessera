//! `MPEG_TS_SNIFF_BYTES`: how much of a file's head the transport-stream check reads.

use super::mpeg_ts_min_packets::MPEG_TS_MIN_PACKETS;
use super::mpeg_ts_packet_size::MPEG_TS_PACKET_SIZE;

/// Bytes of head `is_mpeg_transport_stream` needs: sixteen packets.
pub const MPEG_TS_SNIFF_BYTES: usize = MPEG_TS_PACKET_SIZE * MPEG_TS_MIN_PACKETS;
