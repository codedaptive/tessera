//! `relative_to_root`: an absolute directory as a `/`-separated path from the project root (Node's `path.relative`).

use std::path::{Component, Path};

/// The segments of an absolute path with `.` and `..` worked out on the text alone, as `path.resolve` does: no link is
/// followed and `..` at the filesystem root stays there.
fn segments(path: &Path) -> Vec<String> {
    let mut parts = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(name) => parts.push(name.to_string_lossy().into_owned()),
            Component::ParentDir => {
                parts.pop();
            }
            Component::CurDir | Component::RootDir | Component::Prefix(_) => {}
        }
    }
    parts
}

/// `dir` relative to `root`, both absolute: `""` for the root itself, leading `..` segments for a directory outside it
/// (`/usr/include` from `/project` is `../usr/include`).
pub(super) fn relative_to_root(root: &Path, dir: &Path) -> String {
    let root = segments(root);
    let dir = segments(dir);
    let shared = root.iter().zip(&dir).take_while(|(a, b)| a == b).count();
    let ups = std::iter::repeat_n("..", root.len() - shared);
    ups.chain(dir[shared..].iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join("/")
}
