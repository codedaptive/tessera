//! `parse_staged_entries`: `git ls-files -z -s` output as (path, is gitlink) pairs.

/// Each `<mode> <object> <stage>\t<path>` entry of NUL-separated `ls-files -s` output as its path and whether it is
/// a gitlink (mode `160000`, a nested repository's commit pointer, not a file). Entries without a tab are skipped.
/// With `-z` paths are unquoted, so non-ASCII names survive verbatim.
pub(crate) fn parse_staged_entries(output: &str) -> Vec<(String, bool)> {
    output
        .split('\0')
        .filter_map(|entry| {
            let tab = entry.find('\t')?;
            Some((entry[tab + 1..].to_string(), entry.starts_with("160000")))
        })
        .collect()
}
