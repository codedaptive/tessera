//! `incomplete_index_alone`: `incomplete-index` alone from an unfinished or unrecorded layer, nothing from finished
//! ones (SPEC-codegraph-server rule 56).

use super::incomplete_index_alone;
use ::store::{IndexCompletion, LayerId, LayerState};
use ::tool_support::completeness::{Completeness, CompletenessReason, ReasonKind};

fn layer(completion: IndexCompletion) -> LayerState {
    LayerState { layer: LayerId::new("/repo/.tessera/tessera.db"), recorded_revision: None, writes: 1, completion }
}

#[test]
fn zut_incomplete_index_alone() {
    let unfinished = Some(Completeness {
        reasons: vec![CompletenessReason {
            kind: ReasonKind::IncompleteIndex,
            detail: "the index's last build or sync did not finish".into(),
        }],
    });
    let rows = [
        ("every layer finished", vec![layer(IndexCompletion::Complete), layer(IndexCompletion::Complete)], None),
        ("an unfinished layer", vec![layer(IndexCompletion::Complete), layer(IndexCompletion::Incomplete)], unfinished.clone()),
        ("an unrecorded layer", vec![layer(IndexCompletion::Unrecorded)], unfinished),
    ];
    for (case, states, expected) in rows {
        assert_eq!(incomplete_index_alone(&states), expected, "{case}");
    }
}
