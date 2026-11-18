//! `parse_vb_type_member_read`: the receiver and member of a VB.NET `Head.Member` read.

use std::sync::LazyLock;

use regex::Regex;

/// `Head.Member` with no middle links, each part an identifier optionally escaped as `[name]`: the fork's
/// `VB_MEMBER_PATH` (vbnet-receivers.ts:1445) without its `{T}` receiver or its middle links. Brackets must pair.
static TYPE_MEMBER_READ: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^(?:\[([A-Za-z_][A-Za-z0-9_]*)\]|([A-Za-z_][A-Za-z0-9_]*))\.(?:\[([A-Za-z_][A-Za-z0-9_]*)\]|([A-Za-z_][A-Za-z0-9_]*))$").ok()
});

/// The unescaped `(head, member)` of a reference name read as `Head.Member` (fork vbnet-receivers.ts:1445, the
/// unescaping at :1482, the receiver checks of `receiverAt` :1504-1514, the `{` head at :1505 and `Me`, `MyClass`,
/// `MyBase` at :1509). `None` for a braced receiver (`{Node}.Value`, the extractor's form for a cast or `New`), a path
/// with middle links (`a.b.c`), a head of `Me`, `MyClass` or `MyBase` in any case (those read the type the code is
/// in, not a type by name), and anything else that is not two identifiers joined by one dot.
pub(crate) fn parse_vb_type_member_read(reference_name: &str) -> Option<(String, String)> {
    let caps = TYPE_MEMBER_READ.as_ref()?.captures(reference_name)?;
    let head = caps.get(1).or_else(|| caps.get(2))?.as_str();
    let member = caps.get(3).or_else(|| caps.get(4))?.as_str();
    let special = caps.get(2).is_some()
        && ["me", "myclass", "mybase"].contains(&head.to_ascii_lowercase().as_str());
    (!special).then(|| (head.to_string(), member.to_string()))
}
