//! `without_comments`: the fork's `withoutComments`.

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_files::js::js_regex;
use ::source_files::js::js_replace_all;

/// `units` with each `/* … */` and then each `//` comment (to the line's end) turned to one space.
pub(crate) fn without_comments(units: &[u16]) -> Vec<u16> {
    static BLOCK: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"/\*[\s\S]*?\*/", ""));
    static LINE: LazyLock<Option<Regex>> = LazyLock::new(|| js_regex(r"//[^\n]*", ""));
    let space = |_: &[u16]| vec![u16::from(b' ')];
    let mut out = units.to_vec();
    for re in [&*BLOCK, &*LINE].into_iter().flatten() {
        out = js_replace_all(&out, re, space);
    }
    out
}
