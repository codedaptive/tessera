//! `covered_lines`: the `coveredRanges` the fork's Svelte, Vue and Astro template scans skip.

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::js_regex;
use ::source_files::js::line_number;
use ::source_files::js::line_starts;

/// `/<(script|style)(\s[^>]*)?>[\s\S]*?<\/\1>/g` without the backreference: one alternative per tag name, which
/// matches the same text at the same places, since the two names differ at their first letter.
static BLOCK: LazyLock<Option<Regex>> =
    LazyLock::new(|| js_regex(r"<script(\s[^>]*)?>[\s\S]*?</script>|<style(\s[^>]*)?>[\s\S]*?</style>", ""));

/// The 0-based `(first, last)` lines, both inclusive, of every `<script>` and `<style>` element of the file whose
/// `js_view` is `view`, each running to the first closing tag of its name.
pub(crate) fn covered_lines(view: &[u8]) -> Vec<(u32, u32)> {
    let Some(re) = BLOCK.as_ref() else { return Vec::new() };
    let starts = line_starts(view);
    re.find_iter(view).map(|m| (line_number(&starts, m.start()) - 1, line_number(&starts, m.end()) - 1)).collect()
}
