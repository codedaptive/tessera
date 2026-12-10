//! `extension_key`: the key a path is counted under in the by-extension maps.
//!
//! It lives in store because store sits below source-files and cannot ask it to classify an extension: store groups
//! by the raw lowercase extension and the caller classifies the keys. Spec rule 46 leaves names with no extension out
//! of the not-indexed counts, so such a name has no key.

/// The text after the last `.` of `path`'s final component, ASCII-lowercased, with no leading dot (`rs`). `None`
/// when the name has no `.`, when its only `.` is the leading one (`.env`), or when it ends in a `.` (`foo.`).
pub(in crate::database) fn extension_key(path: &str) -> Option<String> {
    let name = path.rsplit('/').next().unwrap_or(path);
    match name.rfind('.') {
        Some(0) | None => None,
        Some(dot) if dot + 1 == name.len() => None,
        Some(dot) => Some(name[dot + 1..].to_ascii_lowercase()),
    }
}
