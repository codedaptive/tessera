//! `ScalaImports`: what a Scala file's imports bring into scope.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

/// `import a.b.Obj._` / `.*`, `import a.b.Obj.{x, y => z}`, or `import a.b.Obj.x`, one per line.
static IMPORT: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?m)^\s*import\s+([0-9A-Za-z_.]+?)\.(?:(_|\*)|\{([^}]*)\}|([0-9A-Za-z_$]+))\s*$").ok()
});

/// What a Scala file imports (fork `scalaImportsOf`, `name-matcher.ts:7900-7924`).
#[derive(Debug, Default, PartialEq)]
pub(crate) struct ScalaImports {
    /// The objects imported wholesale (`import a.b.Obj._`, `.*`, `{_}`), by simple name, in the order written.
    pub(crate) owners: Vec<String>,
    /// The members imported one by one, as `Obj.x` (`import a.b.Obj.{x, y => z}` gives `Obj.x` and `Obj.y`).
    pub(crate) members: HashSet<String>,
    /// The imports rooted at a value the file declares (`import builder._`, whose type the file does not say), by
    /// the simple name imported through.
    pub(crate) values: HashSet<String>,
}

/// Whether `root`, the first segment of an import's path, is a value: lower case, and either the whole path or
/// declared in `source` as a `val` / `var` / `lazy val` or a parameter.
fn is_value_root(root: &str, path: &str, source: &str) -> bool {
    if !root.starts_with(|c: char| c.is_ascii_lowercase()) {
        return false;
    }
    let r = regex::escape(root);
    root == path
        || Regex::new(&format!(r"\b(?:val|var|lazy\s+val)\s+{r}\b|[(,]\s*{r}\s*:"))
            .is_ok_and(|declared| declared.is_match(source))
}

impl ScalaImports {
    /// Reads the imports of a Scala file's `source`.
    pub(crate) fn read(source: &str) -> ScalaImports {
        let mut found = ScalaImports::default();
        let Some(import) = IMPORT.as_ref() else {
            return found;
        };
        for m in import.captures_iter(source) {
            let path = &m[1];
            let owner = path.rsplit('.').next().unwrap_or(path);
            let root = path.split('.').next().unwrap_or(path);
            if is_value_root(root, path, source) {
                found.values.insert(owner.to_owned());
            }
            let listed = m.get(3).or(m.get(4)).map_or("", |l| l.as_str());
            let mut wholesale = m.get(2).is_some();
            for member in listed.split(',') {
                let id = member.trim().split("=>").next().unwrap_or_default().trim_end();
                if id == "_" || id == "*" {
                    wholesale = true;
                } else if !id.is_empty() {
                    found.members.insert(format!("{owner}.{id}"));
                }
            }
            if wholesale && !found.owners.iter().any(|o| o == owner) {
                found.owners.push(owner.to_owned());
            }
        }
        found
    }
}
