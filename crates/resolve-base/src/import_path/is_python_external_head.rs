//! `is_python_external_head`: whether a Python module specifier is headed by a standard-library name.

/// The standard-library heads the fork's `isExternalImport` treats as external for Python (import-resolver.ts:1322-1328).
const PYTHON_EXTERNAL_HEADS: &[&str] = &[
    "os",
    "sys",
    "json",
    "re",
    "math",
    "datetime",
    "collections",
    "typing",
    "pathlib",
    "logging",
];

/// Whether the Python specifier `specifier` is external by its head, the text before its first `.` (fork
/// `isExternalImport`'s Python arm, import-resolver.ts:1322-1328): `os`, `os.path` and `re` are; `pkg.os` is not, and
/// neither is a relative specifier (`.os`), whose head is empty. Cheap: a caller asks it before building a
/// `PythonModuleIndex`, as the fork's `resolveImportPath` asks it before `resolvePythonModule` (:451-461).
pub fn is_python_external_head(specifier: &str) -> bool {
    PYTHON_EXTERNAL_HEADS.contains(&specifier.split('.').next().unwrap_or(specifier))
}
