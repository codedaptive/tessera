//! `cpp_angle_args_end`: the fork's `CPP_TYPE_ARGS` regex piece.

/// Past the `<…>` at `open`, nested at most three deep with none of `;{}` inside (the fork's
/// `<(?:[^<>;{}]|<(?:[^<>;{}]|<[^<>;{}]*>)*>)*>`), or None.
pub(crate) fn cpp_angle_args_end(code: &[u8], open: usize) -> Option<usize> {
    if code.get(open) != Some(&b'<') {
        return None;
    }
    let mut depth = 0;
    for (i, &b) in code.iter().enumerate().skip(open) {
        match b {
            b'<' => {
                depth += 1;
                if depth > 3 {
                    return None;
                }
            }
            b'>' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i + 1);
                }
            }
            b';' | b'{' | b'}' => return None,
            _ => {}
        }
    }
    None
}
