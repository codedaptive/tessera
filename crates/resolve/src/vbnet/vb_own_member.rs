//! `vb_own_member`: the member a VB.NET type's name reads.

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{Language, Node, NodeKind};

/// What a read through a type's name can reach: the fork's `VB_READ_KINDS` (vbnet-receivers.ts:1418).
const READ_KINDS: [NodeKind; 11] = [
    NodeKind::Field,
    NodeKind::Property,
    NodeKind::Constant,
    NodeKind::Variable,
    NodeKind::EnumMember,
    NodeKind::Method,
    NodeKind::Class,
    NodeKind::Struct,
    NodeKind::Interface,
    NodeKind::Enum,
    NodeKind::TypeAlias,
];

/// The member named `member` (case aside) that `owners`, the parts of one type, declare themselves (fork
/// `matchVbMemberRead` through a type, vbnet-receivers.ts:1782-1791, with `membersNamed` :472 at level 0 of `memberOn`
/// :1130; inherited members are not looked up, so a read of one gives `None`). The first VB.NET node in the owners'
/// files whose lowercased qualified name is `<owner>::<member>`, of a `VB_READ_KINDS` kind, that is not the reading
/// node; failing that, the same for the escaped `[member]` (:1785). A member that is not `Shared` gives way to a
/// `Shared` node of the same qualified name in its file that fits as well (:1788-1791). May be a method; `None` when
/// nothing fits.
pub(crate) fn vb_own_member(
    owners: &[Node],
    member: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Node> {
    let owner = owners.first()?;
    let fits = |n: &Node| {
        n.language == Language::Vbnet && READ_KINDS.contains(&n.kind) && n.id != r.from_node_id
    };
    let mut files: Vec<&str> = Vec::new();
    for o in owners {
        if !files.contains(&o.file_path.as_str()) {
            files.push(&o.file_path);
        }
    }
    let found = [member.to_string(), format!("[{member}]")]
        .iter()
        .find_map(|name| {
            let wanted = format!("{}::{}", owner.qualified_name, name).to_lowercase();
            files
                .iter()
                .flat_map(|file| ctx.get_nodes_in_file(file))
                .find(|n| fits(n) && n.qualified_name.to_lowercase() == wanted)
        })?;
    if found.is_static == Some(true) {
        return Some(found);
    }
    let shared = ctx
        .get_nodes_by_qualified_name(&found.qualified_name)
        .into_iter()
        .find(|n| n.is_static == Some(true) && n.file_path == found.file_path && fits(n));
    Some(shared.unwrap_or(found))
}
