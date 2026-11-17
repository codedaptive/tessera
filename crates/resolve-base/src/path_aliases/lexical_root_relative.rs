//! `lexical_root_relative`: an absolute path as a project-relative one, worked out without the file system.

use std::ffi::OsString;
use std::path::{Component, Path};

/// The path's components after `.` and `..` are collapsed by text alone: `..` drops the last name and stays put at
/// the file-system root, as `path.resolve` does. The root and any prefix count as one leading component.
fn lexical_components(path: &Path) -> Option<Vec<OsString>> {
    let mut parts: Vec<OsString> = Vec::new();
    let mut anchors = 0;
    for component in std::path::absolute(path).ok()?.components() {
        match component {
            Component::Prefix(_) | Component::RootDir => {
                parts.push(component.as_os_str().to_os_string());
                anchors += 1;
            }
            Component::CurDir => {}
            Component::ParentDir if parts.len() > anchors => {
                parts.pop();
            }
            Component::ParentDir => {}
            Component::Normal(name) => parts.push(name.to_os_string()),
        }
    }
    Some(parts)
}

/// `target` relative to `root`, `/`-separated, as the fork's `path.relative(root, path.resolve(target))` gives it:
/// both made absolute (a relative `root` against the working directory), `.` and `..` collapsed lexically (no
/// symlinks followed, no file-system access), then one `..` per root component left after the shared ones, and `""`
/// when the two are equal. Components compare whole, so `/a/bc` is not under `/a/b`. None only when a path cannot
/// be made absolute.
pub(super) fn lexical_root_relative(root: &Path, target: &Path) -> Option<String> {
    let root = lexical_components(root)?;
    let target = lexical_components(target)?;
    let shared = root.iter().zip(&target).take_while(|(r, t)| r == t).count();
    let ups = std::iter::repeat_n("..".to_string(), root.len() - shared);
    let downs = target[shared..].iter().map(|name| name.to_string_lossy().into_owned());
    Some(ups.chain(downs).collect::<Vec<_>>().join("/"))
}
