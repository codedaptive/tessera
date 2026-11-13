//! `nonce_hex`: random bytes as the text a seed nonce or staging tag is written in.

/// Each byte as two lowercase hex digits, in order (the fork's `randomBytes(..).toString('hex')`).
pub fn nonce_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
