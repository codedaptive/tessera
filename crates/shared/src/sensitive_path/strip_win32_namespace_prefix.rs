//! The plain spelling of a Win32 namespace path.

/// Fork src/utils.ts:263-270 (stripWin32NamespacePrefix): `\\?\C:\x` and `\\.\C:\x` are `C:\x`, and
/// `\\?\UNC\host\share` is `\\host\share`. Other namespace paths (a `\\?\Volume{...}\` name, a device)
/// come back unchanged. The rule is applied whatever the platform; its callers (`native_real_path`,
/// `sensitive_directory_refusal_with_home` and `git::canonical_path`) apply it on Windows only, as the fork does.
pub(crate) fn strip_win32_namespace_prefix(path: &str) -> String {
    let bytes = path.as_bytes();
    let is_sep = |b: u8| b == b'\\' || b == b'/';
    let [a, b, mark, c, ..] = bytes else {
        return path.to_owned();
    };
    if !(is_sep(*a) && is_sep(*b) && matches!(mark, b'?' | b'.') && is_sep(*c)) {
        return path.to_owned();
    }
    let rest = &path[4..];
    let rest_bytes = rest.as_bytes();
    if rest_bytes.len() >= 4 && rest_bytes[..3].eq_ignore_ascii_case(b"UNC") && is_sep(rest_bytes[3]) {
        return format!("\\\\{}", &rest[4..]);
    }
    match rest_bytes {
        [drive, b':', sep, ..] if drive.is_ascii_alphabetic() && is_sep(*sep) => rest.to_owned(),
        _ => path.to_owned(),
    }
}
