//! A Java or Kotlin identifier at a byte offset (fork 4fdda779 src/resolution/frameworks/java.ts:579-584).

/// The identifier starting exactly at `i` in `s` (`[A-Za-z_$][\w$]*`, ASCII as the fork's non-Unicode regex reads
/// it), or `None` when none starts there.
pub(super) fn read_identifier(s: &str, i: usize) -> Option<&str> {
    let bytes = s.as_bytes();
    let first = *bytes.get(i)?;
    if !(first.is_ascii_alphabetic() || first == b'_' || first == b'$') {
        return None;
    }
    let len = bytes[i..]
        .iter()
        .take_while(|b| b.is_ascii_alphanumeric() || **b == b'_' || **b == b'$')
        .count();
    s.get(i..i + len)
}
