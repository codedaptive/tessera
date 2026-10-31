//! `PackageEntries`: what a package.json declares its importers reach.

/// What a package.json declares a package's importers reach, as project-relative targets, best candidate first. A
/// target may name build output the index does not hold; the resolver then reads the source it is built from.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PackageEntries {
    /// The `exports` map in file order: `.`, `./utils`, `./schema/*` to targets. A string, an array or a
    /// conditions-only `exports` is the `.` entry; a key mapped to `null` holds no target.
    pub exports: Option<Vec<(String, Vec<String>)>>,
    /// The package root's `source`, `module`, `main`, `types` and `typings` fields, read after `exports`.
    pub main: Option<Vec<String>>,
}
