use serde_json::Value;

/// Port of grep-core.ts `rgData`'s byte source, shared with `matchColumn` before UTF-8 decoding.
pub(super) fn rg_bytes(data: &Value) -> Option<Vec<u8>> {
    if let Some(text) = data["text"].as_str() {
        return Some(text.as_bytes().to_vec());
    }
    data["bytes"].as_str().map(decode_base64)
}

fn decode_base64(encoded: &str) -> Vec<u8> {
    let mut decoded = Vec::new();
    let mut bits = 0;
    let mut buffer = 0u32;
    // Node's Buffer decoder accepts URL-safe symbols, ignores junk, and stops at padding.
    for byte in encoded.bytes().take_while(|&byte| byte != b'=') {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => continue,
        };
        buffer = (buffer << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            decoded.push((buffer >> bits).to_le_bytes()[0]);
            buffer &= (1 << bits) - 1;
        }
    }
    decoded
}
