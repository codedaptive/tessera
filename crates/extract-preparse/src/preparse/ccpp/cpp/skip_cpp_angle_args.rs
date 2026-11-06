//! `skip_cpp_angle_args`: the fork's `skipCppAngleArgs`.

/// Past the template argument list opening at `code[open]` (`<`), or None when it does not close before a `;`, `{`
/// or `}` within 4000 units (then it was a comparison). Angle brackets inside parentheses do not count
/// (`Foo<sizeof(a) < 4>`), and the `>` of a `->` closes nothing.
pub(crate) fn skip_cpp_angle_args(code: &[u8], open: usize) -> Option<usize> {
    let (mut angles, mut parens) = (0i32, 0i32);
    let limit = code.len().min(open + 4000);
    for i in open..limit {
        match code[i] {
            b'(' => parens += 1,
            b')' => {
                parens -= 1;
                if parens < 0 {
                    return None;
                }
            }
            b';' | b'{' | b'}' => return None,
            b'<' if parens == 0 => angles += 1,
            b'>' if parens == 0 && (i == 0 || code[i - 1] != b'-') => {
                angles -= 1;
                if angles == 0 {
                    return Some(i + 1);
                }
            }
            _ => {}
        }
    }
    None
}
