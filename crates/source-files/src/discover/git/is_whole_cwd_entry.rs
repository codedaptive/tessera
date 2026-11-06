//! `is_whole_cwd_entry`: git's "this entire directory" entry in `ls-files --directory` output.

/// The fork's `isWholeCwdEntry`. When git's working directory is itself wholly untracked or ignored (the indexed root
/// is an ignored folder of an enclosing repo), `--directory` lists it as `./`. That is not a nested path: matching
/// it, or joining it onto the root, would point at the root itself. The empty entry after the last NUL counts too.
pub(in crate::extract::discover) fn is_whole_cwd_entry(entry: &str) -> bool {
    matches!(entry, "./" | "." | "")
}
