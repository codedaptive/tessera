//! `posix_normalize`: a `/` path with its `.` and `..` segments worked out.

/// Node's `path.posix.normalize`, which the fork's `path.posix.join` and `normalize` calls rest on
/// (`dart-libraries.ts:506`, `537`, `540`): repeated `/` and `.` segments drop, `..` takes back the segment before it
/// (kept when there is none, dropped at an absolute root), a leading and a trailing `/` stay, and an empty result is
/// `.` (`./` with a trailing `/`). The fork joins `a` and `b` as the normalized `a/b`.
pub(crate) fn posix_normalize(path: &str) -> String {
    let absolute = path.starts_with('/');
    let trailing = path.ends_with('/');
    let mut kept: Vec<&str> = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." if kept.last().is_some_and(|last| *last != "..") => {
                kept.pop();
            }
            ".." if absolute => {}
            _ => kept.push(segment),
        }
    }
    let body = kept.join("/");
    match (body.is_empty(), absolute, trailing) {
        (true, true, _) => "/".to_owned(),
        (true, false, true) => "./".to_owned(),
        (true, false, false) => ".".to_owned(),
        (false, absolute, trailing) => {
            format!("{}{body}{}", if absolute { "/" } else { "" }, if trailing { "/" } else { "" })
        }
    }
}
