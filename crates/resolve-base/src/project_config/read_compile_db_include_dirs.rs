//! `read_compile_db_include_dirs`: the include directories a Clang compilation database names (fork
//! `readCompileDbIncludeDirs`, import-resolver.ts:1739-1786).

use std::path::Path;

use serde_json::Value;

use super::relative_to_root::relative_to_root;
use super::shlex_split::shlex_split;

/// An entry's compiler words: its `arguments` when it has them, else its `command` split as a shell would.
fn entry_args(entry: &Value) -> Vec<String> {
    if let Some(arguments) = entry.get("arguments").and_then(Value::as_array) {
        return arguments.iter().filter_map(Value::as_str).map(String::from).collect();
    }
    entry.get("command").and_then(Value::as_str).map(shlex_split).unwrap_or_default()
}

/// The directories an entry's `-I<dir>`, `-I <dir>` and `-isystem <dir>` flags name, as written.
fn include_flags(args: &[String]) -> Vec<&str> {
    let mut dirs = Vec::new();
    let mut words = args.iter();
    while let Some(arg) = words.next() {
        let dir = match arg.strip_prefix("-I") {
            Some(attached) if !attached.is_empty() => Some(attached),
            _ if arg == "-I" || arg == "-isystem" => words.next().map(String::as_str),
            _ => None,
        };
        dirs.extend(dir.filter(|d| !d.is_empty()));
    }
    dirs
}

/// The include directories the compilation database `content` names, each project-relative to `project_root` (an
/// absolute path) and listed once, in the order first named. A flag's directory is read from its entry's `directory`
/// (the root when there is none; a relative one is read from the root). A directory outside the root, a system one
/// (`/usr/include`) or the root itself is left out. `None` when `content` is not a JSON array.
pub(super) fn read_compile_db_include_dirs(content: &str, project_root: &Path) -> Option<Vec<String>> {
    let parsed: Value = serde_json::from_str(content).ok()?;
    let mut dirs: Vec<String> = Vec::new();
    for entry in parsed.as_array()? {
        let directory = entry.get("directory").and_then(Value::as_str).filter(|d| !d.is_empty());
        let base = directory.map_or_else(|| project_root.to_path_buf(), |d| project_root.join(d));
        for include in include_flags(&entry_args(entry)) {
            let rel = relative_to_root(project_root, &base.join(include));
            if !rel.is_empty() && !rel.starts_with("..") && !dirs.contains(&rel) {
                dirs.push(rel);
            }
        }
    }
    Some(dirs)
}
