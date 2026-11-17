//! `load_segment_vocab`: the store's whole segment vocabulary, read page by page.

use std::collections::BTreeMap;

use ::store::SegmentVocabReads;

/// Pairs read per `name_segment_vocab_after` page, the same size as the node catalog's pages.
const PAGE: usize = 5_000;

/// Every `(segment, name)` pair of the vocabulary, as segment to its names in read order (name ascending). Each page
/// starts after the last pair of the one before; an empty page ends the read. The vocabulary keeps a name until it is
/// pruned, so names whose nodes are gone are included, as the fork's `name_segment_vocab` reads return them.
pub(super) fn load_segment_vocab(
    reads: &dyn SegmentVocabReads,
) -> Result<BTreeMap<String, Vec<String>>, String> {
    let mut vocab: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut last: Option<(String, String)> = None;
    loop {
        let page = reads
            .name_segment_vocab_after(last.as_ref().map(|(s, n)| (s.as_str(), n.as_str())), PAGE)
            .map_err(|err| format!("segment vocabulary: reading a page: {err}"))?;
        let Some(next) = page.last().cloned() else {
            return Ok(vocab);
        };
        for (segment, name) in page {
            vocab.entry(segment).or_default().push(name);
        }
        last = Some(next);
    }
}
