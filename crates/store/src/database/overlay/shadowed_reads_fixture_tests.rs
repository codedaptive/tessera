use std::collections::{BTreeSet, HashSet};

use shared::EdgeKind;

use super::shadowed_reads::ShadowedReads;
use crate::database::test_store::{edge, node, reference};
use crate::{EdgeKey, ReferenceKey};

/// A set hiding `gone.ts` (node `gone`), replacing base node `moved` (at `kept.ts`), overriding the edge
/// `x -> y` calls at line 3 and the reference `x -> name`.
pub(super) fn shadow() -> ShadowedReads {
    let overridden_edge = EdgeKey::from(&edge("x", "y", EdgeKind::Calls, Some(3)));
    let overridden_reference = ReferenceKey::from(&reference("x", "name", "x.ts"));
    ShadowedReads::new(
        BTreeSet::from(["gone.ts".to_string()]),
        vec![node("gone", "gone", "gone.ts", 1)],
        HashSet::from([overridden_edge]),
        HashSet::from([overridden_reference]),
    )
    .with_replaced(vec![node("moved", "moved", "kept.ts", 1)])
}
