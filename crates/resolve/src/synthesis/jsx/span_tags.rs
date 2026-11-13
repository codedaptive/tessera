//! `SpanTags` and `span_tags`: what a parent's span holds (4fdda779 callback-synthesizer.ts:2299-2323).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use super::has_markup::has_markup;
use super::jsx_tags::jsx_tags;
use super::opens_tag::opens_tag;
use super::written_bare::written_bare;

/// Each tag's name with the line of its first tag (0 while only type argument or parameter lists name it,
/// `opens_tag`), in the order the span first names them; the names it also writes outside a tag (`written_bare`);
/// its code; and, filled as asked, whether that code destructures a name by a line (`destructured_by`).
pub(super) struct SpanTags {
    pub(super) tags: Vec<(String, u32)>,
    pub(super) bare: HashSet<String>,
    pub(super) src: String,
    pub(super) destructured: RefCell<HashMap<(usize, String), bool>>,
}

/// The tags `src`, a parent's lines from `start_line`, holds; none unless it holds `</` or `/>`.
pub(super) fn span_tags(src: String, start_line: u32) -> SpanTags {
    let mut tags: Vec<(String, u32)> = Vec::new();
    let mut bare = HashSet::new();
    if has_markup(&src) {
        let mut index: HashMap<&str, usize> = HashMap::new();
        let mut line = start_line;
        let mut counted = 0;
        for (at, name) in jsx_tags(&src) {
            line += u32::try_from(src[counted..at].matches('\n').count()).unwrap_or(u32::MAX);
            counted = at;
            let first = if opens_tag(&src, at, name) { line } else { 0 };
            match index.get(name) {
                Some(&i) if tags[i].1 == 0 => tags[i].1 = first,
                Some(_) => {}
                None => {
                    index.insert(name, tags.len());
                    tags.push((name.to_string(), first));
                }
            }
        }
        bare = tags
            .iter()
            .filter(|(name, first)| *first != 0 && written_bare(&src, name))
            .map(|(name, _)| name.clone())
            .collect();
    }
    SpanTags {
        tags,
        bare,
        src,
        destructured: RefCell::new(HashMap::new()),
    }
}
