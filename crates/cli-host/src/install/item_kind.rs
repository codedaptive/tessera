//! `ItemKind`: what a manifest item is, which decides how uninstall checks and removes it.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ItemKind {
    Binary,
    Link,
    Dir,
    Skill,
    Mcp,
}

impl ItemKind {
    pub(super) const ALL: [ItemKind; 5] = [ItemKind::Binary, ItemKind::Link, ItemKind::Dir, ItemKind::Skill, ItemKind::Mcp];
}
