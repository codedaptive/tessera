//! `mask_sfc`: the masking step of the fork's `vueTemplateCalls` (`src/extraction/vue-template-calls.ts`).

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::js_regex;
use ::source_files::js::js_view;

/// `/<(script|style)(\s[^>]*)?>[\s\S]*?<\/\1\s*>/g` with the backreference written as one alternative per name.
static BLOCK: LazyLock<Option<Regex>> = LazyLock::new(|| {
    js_regex(r"<script(\s[^>]*)?>[\s\S]*?</script\s*>|<style(\s[^>]*)?>[\s\S]*?</style\s*>", "")
});
static COMMENT: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"<!--[\s\S]*?-->", ""));

/// `units` (a component file, UTF-16) with every `<script>` and `<style>` element, and then every HTML comment
/// left, turned to spaces unit by unit, newlines kept: every offset and line stays where it was.
pub(crate) fn mask_sfc(units: &[u16]) -> Vec<u16> {
    let mut out = units.to_vec();
    for re in [&BLOCK, &COMMENT] {
        let Some(re) = re.as_ref() else { continue };
        let view = js_view(&out);
        for m in re.find_iter(&view) {
            out[m.range()].iter_mut().filter(|u| **u != u16::from(b'\n')).for_each(|u| *u = u16::from(b' '));
        }
    }
    out
}
