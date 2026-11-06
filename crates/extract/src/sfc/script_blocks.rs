//! `script_blocks`: the scan the fork's Svelte, Vue and Astro `extractScriptBlocks` share.

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::js_regex;
use ::source_files::js::line_number;
use ::source_files::js::line_starts;
use super::ScriptBlock;

static SCRIPT: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"<script(\s[^>]*)?>([\s\S]*?)</script>", ""));

/// Every `<script>` element of the component file whose `js_view` is `view`, in order, as the fork's global
/// `/<script(\s[^>]*)?>(?<content>[\s\S]*?)<\/script>/g` finds them: the content runs to the first `</script>`
/// (exactly that: no spaces, no other case), and an element without one is not a block.
pub(crate) fn script_blocks(view: &[u8]) -> Vec<ScriptBlock> {
    let Some(re) = SCRIPT.as_ref() else { return Vec::new() };
    let starts = line_starts(view);
    re.captures_iter(view)
        .filter_map(|caps| {
            let content = caps.get(2)?;
            let attrs = caps.get(1).map_or(content.start() - 1..content.start() - 1, |m| m.range());
            // The line of the opening tag's `>`: the newlines before the content.
            let start_line = line_number(&starts, content.start()) - 1;
            Some(ScriptBlock { attrs, content: content.range(), start_line })
        })
        .collect()
}
