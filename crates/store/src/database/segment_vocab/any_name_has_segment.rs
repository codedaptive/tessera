//! `any_name_has_segment`: whether a page of names gives the segment vocabulary any row.

/// True when some name gives a segment (`split_identifier_segments` is non-empty). A heal opens a page's write
/// transaction, and calls its `before_write`, only when this holds for the page: `insert_name_segments` writes nothing
/// for a name with no segment, so such a page would write nothing and still move the revision.
pub(in crate::database) fn any_name_has_segment<'a>(names: impl IntoIterator<Item = &'a str>) -> bool {
    names.into_iter().any(|name| !name_segments::split_identifier_segments(name).is_empty())
}
